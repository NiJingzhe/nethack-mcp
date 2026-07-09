//! Translates parsed [`Action`]s into NetHack keystroke bytes.
//!
//! NetHack command reference (tty). Where a command prompts for an item we send
//! the slot letter immediately; where it prompts for a direction we send the
//! vi-direction key. Counts are sent as decimal prefixes (e.g. `5.` to rest 5).
//!
//! A few commands' prompt ordering is ambiguous across NetHack versions; the
//! agent can always fall back to `raw "..."` for anything that behaves oddly.

use crate::dsl::Action;

const ESC: u8 = 0x1b;
const ENTER: u8 = 0x0d;
const SPACE: u8 = 0x20;

/// Encode a single action into a byte stream to write to the NetHack pty.
pub fn encode(action: &Action) -> Vec<u8> {
    use Action::*;
    let mut out = Vec::new();
    match action {
        Move(d, n) => {
            if *n > 1 {
                out.extend_from_slice(n.to_string().as_bytes());
            }
            out.push(d.key() as u8);
        }
        Run(d) => {
            out.push(b'g');
            out.push(d.key() as u8);
        }
        Wait(n) => {
            if *n > 1 {
                out.extend_from_slice(n.to_string().as_bytes());
            }
            out.push(b'.');
        }
        Fight(d) => {
            out.push(b'F');
            out.push(d.key() as u8);
        }
        Fire(d) => {
            out.push(b'f');
            out.push(d.key() as u8);
        }
        Throw { item, dir } => {
            out.push(b't');
            push_slot(&mut out, item);
            out.push(dir.key() as u8);
        }
        Wield(slot) => {
            out.push(b'w');
            if let Some(s) = slot {
                push_slot(&mut out, s);
            }
        }
        Wear(slot) => {
            out.push(b'W');
            push_slot(&mut out, slot);
        }
        TakeOff(slot) => {
            out.push(b'T');
            if let Some(s) = slot {
                push_slot(&mut out, s);
            }
        }
        Remove(slot) => {
            out.push(b'A');
            push_slot(&mut out, slot);
        }
        PutOn(slot) => {
            out.push(b'P');
            push_slot(&mut out, slot);
        }
        Drop(slots) => {
            for s in slots {
                out.push(b'd');
                push_slot(&mut out, s);
            }
        }
        DropGold(amount) => {
            out.push(b'd');
            out.push(b'$');
            out.extend_from_slice(amount.to_string().as_bytes());
            out.push(ENTER);
        }
        Pickup => out.push(b','),
        Quaff(slot) => {
            out.push(b'q');
            push_slot(&mut out, slot);
        }
        Read(slot) => {
            out.push(b'r');
            push_slot(&mut out, slot);
        }
        Zap { item, dir } => {
            out.push(b'z');
            push_slot(&mut out, item);
            if let Some(d) = dir {
                out.push(d.key() as u8);
            }
        }
        Cast { spell, dir } => {
            out.push(b'Z');
            push_slot(&mut out, spell);
            if let Some(d) = dir {
                out.push(d.key() as u8);
            }
        }
        Apply { item, dir } => {
            out.push(b'a');
            push_slot(&mut out, item);
            if let Some(d) = dir {
                out.push(d.key() as u8);
            }
        }
        Eat(slot) => {
            out.push(b'e');
            push_slot(&mut out, slot);
        }
        Open(d) => {
            out.push(b'o');
            out.push(d.key() as u8);
        }
        Close(d) => {
            out.push(b'c');
            out.push(d.key() as u8);
        }
        Force(d) => {
            ext(&mut out, "force");
            out.push(d.key() as u8);
        }
        Kick(d) => {
            ext(&mut out, "kick");
            out.push(d.key() as u8);
        }
        Search(n) => {
            if *n > 1 {
                out.extend_from_slice(n.to_string().as_bytes());
            }
            out.push(b's');
        }
        Descend => out.push(b'>'),
        Ascend => out.push(b'<'),
        Pray => ext(&mut out, "pray"),
        Offer => ext(&mut out, "offer"),
        Chat(d) => {
            ext(&mut out, "chat");
            if let Some(d) = d {
                out.push(d.key() as u8);
            }
        }
        Pay => ext(&mut out, "pay"),
        Name { what, name } => {
            ext(&mut out, "name");
            push_slot(&mut out, what);
            out.push(ENTER);
            out.extend_from_slice(name.as_bytes());
            out.push(ENTER);
        }
        Dip { item } => {
            ext(&mut out, "dip");
            push_slot(&mut out, item);
            out.push(ENTER);
        }
        Wipe => ext(&mut out, "wipe"),
        Turn(d) => {
            ext(&mut out, "turn");
            if let Some(d) = d {
                out.push(d.key() as u8);
            }
        }
        Inventory => out.push(b'i'),
        Discoveries => out.push(b'\\'),
        Conduct => ext(&mut out, "conduct"),
        Attributes => out.push(0x18), // Ctrl-X
        Save => {
            out.push(b'S');
            out.push(b'y');
        }
        Quit => {
            ext(&mut out, "quit");
            out.push(b'y');
        }
        Confirm => out.push(b'y'),
        Cancel => out.push(ESC),
        More => out.push(SPACE),
        Look => out.push(b':'),
        FarLook(target) => encode_farlook_target(&mut out, target),
        WhatIs(ch) => {
            out.push(b'/');
            out.push(*ch as u8);
            out.push(SPACE);
            out.push(ESC);
        }
        Raw(s) => out.extend_from_slice(s.as_bytes()),
    }
    out
}

fn encode_farlook_target(out: &mut Vec<u8>, target: &crate::dsl::LookTarget) {
    use crate::dsl::LookTarget;

    out.push(b';');
    match target {
        LookTarget::Here => {}
        LookTarget::Dir(d, n) => {
            for _ in 0..*n {
                out.push(d.key() as u8);
            }
        }
        LookTarget::Offset { dx, dy } => push_cursor_path(out, *dx, *dy),
        // Absolute targets need the current hero position and are handled by
        // the interactive executor in server.rs. If this generic encoder is
        // used directly, fall back to inspecting the current cursor cell.
        LookTarget::At { .. } => {}
    }
    out.push(b'.');
}

pub fn push_cursor_path(out: &mut Vec<u8>, mut dx: i32, mut dy: i32) {
    while dx != 0 || dy != 0 {
        let sx = dx.signum();
        let sy = dy.signum();
        let key = match (sx, sy) {
            (0, -1) => 'k',
            (0, 1) => 'j',
            (1, 0) => 'l',
            (-1, 0) => 'h',
            (1, -1) => 'u',
            (-1, -1) => 'y',
            (1, 1) => 'n',
            (-1, 1) => 'b',
            _ => '.',
        };
        out.push(key as u8);
        dx -= sx;
        dy -= sy;
    }
}

/// Encode a whole chunk in order, returning one byte stream to flush at once.
pub fn encode_chunk(actions: &[Action]) -> Vec<u8> {
    let mut out = Vec::new();
    for a in actions {
        out.extend(encode(a));
    }
    out
}

fn push_slot(out: &mut Vec<u8>, slot: &str) {
    // Use the first character of the slot token (e.g. "a", "B", "$").
    if let Some(c) = slot.chars().next() {
        out.push(c as u8);
    }
}

fn ext(out: &mut Vec<u8>, name: &str) {
    out.push(b'#');
    out.extend_from_slice(name.as_bytes());
    out.push(ENTER);
}
