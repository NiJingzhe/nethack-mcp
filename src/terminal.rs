//! A minimal virtual terminal screen. It is NOT a full xterm, but it handles
//! the VT100/ANSI control sequences NetHack's tty interface actually emits:
//! cursor positioning, clear screen / line, scrolling, alternate screen
//! switching and SGR colors.

use vte::{Params, Perform};

#[derive(Clone, Copy, Debug, Default)]
pub struct Cell {
    pub ch: char,
    pub fg: u8,
    pub bg: u8,
    pub bold: bool,
}

impl Cell {
    pub fn blank() -> Self {
        Self {
            ch: ' ',
            ..Default::default()
        }
    }
}

/// A fixed-size terminal screen fed by a VT parser.
pub struct Screen {
    pub cols: usize,
    pub rows: usize,
    pub grid: Vec<Cell>,
    cur_col: usize,
    cur_row: usize,
    pub visible: bool,
    alt: Vec<Cell>,
    alt_cur: (usize, usize),
    saved: (usize, usize),
    // Current SGR attribute state applied to newly printed cells.
    cur_fg: u8,
    cur_bg: u8,
    cur_bold: bool,
}

impl Screen {
    pub fn new(cols: usize, rows: usize) -> Self {
        let blank = Cell::blank();
        Self {
            cols,
            rows,
            grid: vec![blank; cols * rows],
            cur_col: 0,
            cur_row: 0,
            visible: true,
            alt: Vec::new(),
            alt_cur: (0, 0),
            saved: (0, 0),
            cur_fg: 0,
            cur_bg: 0,
            cur_bold: false,
        }
    }

    /// Reset SGR attributes to defaults (SGR 0).
    fn reset_attrs(&mut self) {
        self.cur_fg = 0;
        self.cur_bg = 0;
        self.cur_bold = false;
    }

    pub fn cell(&self, col: usize, row: usize) -> Option<&Cell> {
        self.grid.get(row * self.cols + col)
    }

    pub fn cell_mut(&mut self, col: usize, row: usize) -> Option<&mut Cell> {
        self.grid.get_mut(row * self.cols + col)
    }

    /// A whole row as a String (trailing blanks trimmed by caller).
    pub fn row_string(&self, row: usize) -> String {
        let mut s = String::with_capacity(self.cols);
        for col in 0..self.cols {
            s.push(self.grid[row * self.cols + col].ch);
        }
        s
    }

    /// Whole screen as a single String, rows joined by '\n'.
    pub fn dump(&self) -> String {
        (0..self.rows)
            .map(|r| self.row_string(r))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn put(&mut self, c: char) {
        if self.cur_col >= self.cols {
            self.wrap();
        }
        let idx = self.cur_row * self.cols + self.cur_col;
        if idx < self.grid.len() {
            self.grid[idx] = Cell {
                ch: c,
                fg: self.cur_fg,
                bg: self.cur_bg,
                bold: self.cur_bold,
            };
        }
        self.cur_col += 1;
    }

    fn wrap(&mut self) {
        self.cur_col = 0;
        self.cur_row += 1;
        if self.cur_row >= self.rows {
            self.scroll_up(1);
            self.cur_row = self.rows - 1;
        }
    }

    fn scroll_up(&mut self, n: usize) {
        for _ in 0..n {
            self.grid.drain(0..self.cols);
            self.grid.extend(vec![Cell::blank(); self.cols]);
        }
    }

    fn clamp_cursor(&mut self) {
        if self.cur_col >= self.cols {
            self.cur_col = self.cols - 1;
        }
        if self.cur_row >= self.rows {
            self.cur_row = self.rows - 1;
        }
    }

    fn erase_in_display(&mut self, mode: u16) {
        match mode {
            0 => {
                // cursor to end of screen
                let idx = self.cur_row * self.cols + self.cur_col;
                for c in &mut self.grid[idx..] {
                    *c = Cell::blank();
                }
            }
            1 => {
                // start of screen to cursor
                let idx = self.cur_row * self.cols + self.cur_col;
                for c in &mut self.grid[..=idx] {
                    *c = Cell::blank();
                }
            }
            2 | 3 => {
                for c in &mut self.grid {
                    *c = Cell::blank();
                }
            }
            _ => {}
        }
    }

    fn erase_in_line(&mut self, mode: u16) {
        let start = self.cur_row * self.cols;
        let end = start + self.cols;
        match mode {
            0 => {
                let from = start + self.cur_col;
                for c in &mut self.grid[from..end] {
                    *c = Cell::blank();
                }
            }
            1 => {
                let to = start + self.cur_col + 1;
                for c in &mut self.grid[start..to] {
                    *c = Cell::blank();
                }
            }
            2 => {
                for c in &mut self.grid[start..end] {
                    *c = Cell::blank();
                }
            }
            _ => {}
        }
    }

    fn switch_alt(&mut self, enter: bool) {
        if enter {
            if self.alt.is_empty() {
                self.alt = self.grid.clone();
                self.alt_cur = (self.cur_col, self.cur_row);
                for c in &mut self.grid {
                    *c = Cell::blank();
                }
                self.cur_col = 0;
                self.cur_row = 0;
                self.reset_attrs();
            }
        } else if !self.alt.is_empty() {
            self.grid = self.alt.clone();
            self.alt.clear();
            (self.cur_col, self.cur_row) = self.alt_cur;
            self.clamp_cursor();
            self.reset_attrs();
        }
    }
}

impl Perform for Screen {
    fn print(&mut self, c: char) {
        self.put(c);
    }

    fn execute(&mut self, byte: u8) {
        match byte {
            0x08 => {
                // BS
                if self.cur_col > 0 {
                    self.cur_col -= 1;
                }
            }
            0x09 => {
                // HT -> next multiple of 8
                self.cur_col = (self.cur_col / 8 + 1) * 8;
                self.clamp_cursor();
            }
            0x0A | 0x0B | 0x0C => {
                // LF/VT/FF
                self.cur_row += 1;
                if self.cur_row >= self.rows {
                    self.scroll_up(1);
                    self.cur_row = self.rows - 1;
                }
            }
            0x0D => self.cur_col = 0, // CR
            _ => {}
        }
    }

    fn csi_dispatch(&mut self, params: &Params, _intermediates: &[u8], _ignore: bool, byte: char) {
        let mut it = params.iter();
        let first = it.next().and_then(|p| p.first()).copied().unwrap_or(0);
        match byte {
            'H' | 'f' => {
                // CSI H / f : row;col  (1-based). `first` is the row.
                let row = first.saturating_sub(1) as usize;
                let col = it
                    .next()
                    .and_then(|p| p.first())
                    .copied()
                    .unwrap_or(1)
                    .saturating_sub(1) as usize;
                self.cur_row = row.min(self.rows.saturating_sub(1));
                self.cur_col = col.min(self.cols.saturating_sub(1));
            }
            'A' => {
                self.cur_row = self.cur_row.saturating_sub(first.max(1) as usize);
            }
            'B' => {
                self.cur_row = (self.cur_row + first.max(1) as usize).min(self.rows - 1);
            }
            'C' => {
                self.cur_col = (self.cur_col + first.max(1) as usize).min(self.cols - 1);
            }
            'D' => {
                self.cur_col = self.cur_col.saturating_sub(first.max(1) as usize);
            }
            'G' => {
                self.cur_col = (first.saturating_sub(1) as usize).min(self.cols - 1);
            }
            'd' => {
                self.cur_row = (first.saturating_sub(1) as usize).min(self.rows - 1);
            }
            'J' => self.erase_in_display(first),
            'K' => self.erase_in_line(first),
            'S' => self.scroll_up(first.max(1) as usize),
            'm' => self.apply_sgr(params),
            'h' | 'l' => {
                // Mode set/reset. We intentionally IGNORE alternate-screen
                // switching (DEC 1049/1047/47) so that menus rendered on the
                // alt screen remain visible in our single grid — the agent
                // needs to read them. Cursor visibility (25) is likewise
                // ignored for state purposes.
                let _ = byte;
            }
            _ => {}
        }
    }
}

impl Screen {
    /// SGR — Set Graphic Rendition. We track fg/bg/bold so that NetHack's
    /// color-coded glyphs can be disambiguated later. NetHack emits both
    /// classic ANSI colors (`31m`, `33m`, etc.) and 256-color indexed forms
    /// (`38;5;15m`, `38;5;11m`).
    fn apply_sgr(&mut self, params: &Params) {
        let codes: Vec<u16> = params.iter().flat_map(|sub| sub.iter().copied()).collect();
        if codes.is_empty() {
            // `ESC[m` with no params is equivalent to `ESC[0m`.
            self.reset_attrs();
            return;
        }

        let mut i = 0usize;
        while i < codes.len() {
            match codes[i] {
                0 => self.reset_attrs(),
                1 => self.cur_bold = true,
                4 => {} // underline: ignored
                22 => self.cur_bold = false,
                24 | 25 | 27 => {} // clear underline/blink/reverse
                30..=37 => self.cur_fg = (codes[i] - 30) as u8,
                39 => self.cur_fg = 0,
                40..=47 => self.cur_bg = (codes[i] - 40) as u8,
                49 => self.cur_bg = 0,
                90..=97 => self.cur_fg = (codes[i] - 90 + 8) as u8,
                100..=107 => self.cur_bg = (codes[i] - 100 + 8) as u8,
                38 | 48 => {
                    let is_fg = codes[i] == 38;
                    if i + 2 < codes.len() && codes[i + 1] == 5 {
                        let color = codes[i + 2].min(255) as u8;
                        if is_fg {
                            self.cur_fg = color;
                        } else {
                            self.cur_bg = color;
                        }
                        i += 2;
                    } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                        // Truecolor RGB form (`38;2;r;g;b`) is uncommon for
                        // tty NetHack. We cannot represent RGB in `u8`, so
                        // skip the whole sequence without changing color.
                        i += 4;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed(screen: &mut Screen, bytes: &[u8]) {
        let mut parser = vte::Parser::new();
        parser.advance(screen, bytes);
    }

    #[test]
    fn parses_256_color_foreground() {
        let mut screen = Screen::new(4, 1);
        feed(&mut screen, b"\x1b[38;5;15m@\x1b[0m\x1b[38;5;11m<");

        assert_eq!(screen.cell(0, 0).unwrap().fg, 15);
        assert_eq!(screen.cell(1, 0).unwrap().fg, 11);
    }

    #[test]
    fn resets_foreground_with_sgr_39() {
        let mut screen = Screen::new(4, 1);
        feed(&mut screen, b"\x1b[31ma\x1b[39mb");

        assert_eq!(screen.cell(0, 0).unwrap().fg, 1);
        assert_eq!(screen.cell(1, 0).unwrap().fg, 0);
    }
}
