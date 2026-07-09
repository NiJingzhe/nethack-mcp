//! Owns a NetHack process running under a pseudo-terminal via `portable-pty`.
//!
//! A background OS thread reads the master end continuously and feeds a VT
//! parser that maintains a virtual [`Screen`]. Writes (keystrokes) go through
//! the pty master writer. The raw byte stream is optionally tee'd to a mirror
//! file so a human can `tail -f` it and watch the game.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use portable_pty::{CommandBuilder, NativePtySystem, PtySize, PtySystem};
use vte::Parser;

use crate::config::Config;
use crate::state::{self, GameState};
use crate::terminal::Screen;

pub struct Session {
    screen: Arc<Mutex<Screen>>,
    pair_writer: Arc<Mutex<Box<dyn Write + Send>>>,
    mirror: Arc<Mutex<Option<File>>>,
    pub settle: Duration,
    pub cols: usize,
    pub rows: usize,
    _master: Mutex<Box<dyn std::any::Any + Send>>,
    child: Mutex<Option<Box<dyn portable_pty::Child + Send + Sync>>>,
}

impl Session {
    pub fn spawn(cfg: &Config) -> anyhow::Result<Self> {
        let argv = cfg.nethack_argv();
        if argv.is_empty() {
            anyhow::bail!("empty nethack command");
        }
        let cols = cfg.cols as usize;
        let rows = cfg.rows as usize;

        let pty_system = NativePtySystem::default();
        let pty_pair = pty_system.openpty(PtySize {
            rows: rows as u16,
            cols: cols as u16,
            pixel_width: 0,
            pixel_height: 0,
        })?;

        let mut cmd = CommandBuilder::new(&argv[0]);
        for a in &argv[1..] {
            cmd.arg(a);
        }
        cmd.env("TERM", "xterm-256color");
        cmd.cwd(".");

        let child = pty_pair.slave.spawn_command(cmd)?;
        let writer = pty_pair.master.take_writer()?;

        // We keep the master alive (held in `_master`) so the pty stays open.
        let screen = Arc::new(Mutex::new(Screen::new(cols, rows)));
        let mirror = if let Some(path) = &cfg.mirror {
            Some(OpenOptions::new().create(true).append(true).open(path)?)
        } else {
            None
        };
        let mirror = Arc::new(Mutex::new(mirror));

        let mut reader = pty_pair.master.try_clone_reader()?;
        let screen_r = screen.clone();
        let mirror_r = mirror.clone();
        thread::Builder::new()
            .name("nethack-pty-reader".into())
            .spawn(move || reader_loop(&mut reader, screen_r, mirror_r))?;

        let pair_writer = Arc::new(Mutex::new(writer));

        Ok(Self {
            screen,
            pair_writer,
            mirror,
            settle: Duration::from_millis(cfg.settle_ms),
            cols,
            rows,
            _master: Mutex::new(Box::new(pty_pair.master)),
            child: Mutex::new(Some(child)),
        })
    }

    /// Send a raw byte stream (already-encoded keystrokes) to NetHack.
    pub fn write_bytes(&self, bytes: &[u8]) -> io::Result<usize> {
        let mut w = self.pair_writer.lock().expect("writer mutex");
        w.write_all(bytes)?;
        w.flush()?;
        Ok(bytes.len())
    }

    /// Snapshot the current screen into a structured game state.
    pub fn snapshot(&self) -> GameState {
        let screen = self.screen.lock().expect("screen mutex poisoned");
        state::parse(&screen)
    }

    /// Full screen as plain text (rows joined by `\n`).
    pub fn screen_text(&self) -> String {
        let screen = self.screen.lock().expect("screen mutex poisoned");
        screen.dump()
    }

    /// Look at the current screen for a menu line mentioning `target` and
    /// return the single-letter selector at the start of that line. NetHack
    /// tty menus render as `  a - Archeologist`, so the first non-space char
    /// is the selector.
    pub fn find_menu_letter(&self, target: &str) -> Option<char> {
        let text = self.screen_text();
        let target_lower = target.to_ascii_lowercase();
        for raw in text.lines() {
            let line = raw.trim_start();
            if line.to_ascii_lowercase().contains(&target_lower) {
                if let Some(c) = line.chars().next() {
                    if c.is_ascii_alphanumeric() {
                        return Some(c);
                    }
                }
            }
        }
        None
    }

    /// Send a key, wait, then read the screen text (helper for menus).
    #[allow(dead_code)]
    pub fn tap_and_snapshot(&self, key: &[u8], settle: Duration) -> String {
        let _ = self.write_bytes(key);
        thread::sleep(settle);
        self.screen_text()
    }

    /// Send a chunk of encoded bytes and return the settled game state.
    pub fn execute(&self, bytes: &[u8]) -> anyhow::Result<GameState> {
        if bytes.is_empty() {
            return Ok(self.snapshot());
        }
        self.write_bytes(bytes)?;
        thread::sleep(self.settle);
        Ok(self.snapshot())
    }

    pub fn cols(&self) -> usize {
        self.cols
    }
    pub fn rows(&self) -> usize {
        self.rows
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.lock().ok().and_then(|mut g| g.take()) {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

fn reader_loop(
    reader: &mut Box<dyn Read + Send>,
    screen: Arc<Mutex<Screen>>,
    mirror: Arc<Mutex<Option<File>>>,
) {
    let mut parser = Parser::new();
    let mut buf = [0u8; 4096];
    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if let Ok(mut guard) = mirror.lock() {
                    if let Some(m) = guard.as_mut() {
                        let _ = m.write_all(&buf[..n]);
                    }
                }
                let mut s = screen.lock().expect("screen mutex poisoned");
                for b in &buf[..n] {
                    parser.advance(&mut *s, &[*b]);
                }
            }
            Err(ref e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
}
