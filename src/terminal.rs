use egui::{Color32, FontId, TextFormat};
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

const DEFAULT_FG: Color32 = Color32::from_rgb(204, 204, 204);
const MAX_SCROLLBACK: usize = 2000;

#[derive(Clone, Copy)]
struct TermCell {
    ch: char,
    fg: Color32,
}

impl Default for TermCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: DEFAULT_FG,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EscState {
    Normal,
    Esc,
    Csi,
    Osc,
    OscEsc,
}

fn ansi_standard_color(idx: u8, bright: bool) -> Color32 {
    match (idx, bright) {
        (0, false) => Color32::from_rgb(30, 30, 30),
        (1, false) => Color32::from_rgb(205, 49, 49),
        (2, false) => Color32::from_rgb(13, 188, 121),
        (3, false) => Color32::from_rgb(229, 229, 16),
        (4, false) => Color32::from_rgb(36, 114, 200),
        (5, false) => Color32::from_rgb(188, 63, 188),
        (6, false) => Color32::from_rgb(17, 168, 205),
        (7, false) => Color32::from_rgb(229, 229, 229),
        (0, true) => Color32::from_rgb(102, 102, 102),
        (1, true) => Color32::from_rgb(241, 76, 76),
        (2, true) => Color32::from_rgb(35, 209, 139),
        (3, true) => Color32::from_rgb(245, 245, 67),
        (4, true) => Color32::from_rgb(59, 142, 234),
        (5, true) => Color32::from_rgb(214, 112, 214),
        (6, true) => Color32::from_rgb(41, 184, 219),
        (7, true) => Color32::from_rgb(255, 255, 255),
        _ => DEFAULT_FG,
    }
}

fn ansi_256_color(n: u8) -> Color32 {
    if n < 8 {
        ansi_standard_color(n, false)
    } else if n < 16 {
        ansi_standard_color(n - 8, true)
    } else if n < 232 {
        let v = n - 16;
        let r = (v / 36) * 51;
        let g = ((v % 36) / 6) * 51;
        let b = (v % 6) * 51;
        Color32::from_rgb(r, g, b)
    } else {
        let gray = 8 + (n - 232) * 10;
        Color32::from_rgb(gray, gray, gray)
    }
}

pub struct PtyTerminal {
    writer: Option<Box<dyn Write + Send>>,
    rx: Option<Receiver<String>>,
    pub running: bool,
    lines: Vec<Vec<TermCell>>,
    cur_row: usize,
    cur_col: usize,
    cur_fg: Color32,
    cur_bold: bool,
    esc_state: EscState,
    csi_buf: String,
    pub sel_start: Option<(usize, usize)>,
    pub sel_end: Option<(usize, usize)>,
}

impl Default for PtyTerminal {
    fn default() -> Self {
        Self {
            writer: None,
            rx: None,
            running: false,
            lines: vec![Vec::new()],
            cur_row: 0,
            cur_col: 0,
            cur_fg: DEFAULT_FG,
            cur_bold: false,
            esc_state: EscState::Normal,
            csi_buf: String::new(),
            sel_start: None,
            sel_end: None,
        }
    }
}

impl PtyTerminal {
    pub fn start(&mut self, cwd: Option<&std::path::Path>) {
        if self.running {
            return;
        }
        let pty_system = native_pty_system();
        let pair = match pty_system.openpty(PtySize {
            rows: 30,
            cols: 120,
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(p) => p,
            Err(e) => {
                self.feed_str(&format!("PTY-Fehler: {}\r\n", e));
                return;
            }
        };

        let mut cmd = if cfg!(target_os = "windows") {
            CommandBuilder::new("powershell.exe")
        } else {
            let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into());
            CommandBuilder::new(shell)
        };
        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        if let Some(dir) = cwd {
            cmd.cwd(dir);
        }

        if let Err(e) = pair.slave.spawn_command(cmd) {
            self.feed_str(&format!("Shell konnte nicht gestartet werden: {}\r\n", e));
            return;
        }

        let mut reader = match pair.master.try_clone_reader() {
            Ok(r) => r,
            Err(e) => {
                self.feed_str(&format!("Reader-Fehler: {}\r\n", e));
                return;
            }
        };
        let writer = pair.master.take_writer().ok();
        let (tx, rx) = channel();

        thread::spawn(move || {
            let mut buf = [0u8; 4096];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let text = String::from_utf8_lossy(&buf[..n]).to_string();
                let _ = tx.send(text);
            }
        });

        self.writer = writer;
        self.rx = Some(rx);
        self.running = true;
    }

    pub fn send_bytes(&mut self, bytes: &[u8]) {
        if !self.running {
            self.start(None);
        }
        if let Some(w) = &mut self.writer {
            let _ = w.write_all(bytes);
            let _ = w.flush();
        }
    }

    pub fn send_line(&mut self, line: &str) {
        self.send_bytes(format!("{}\r", line).as_bytes());
    }

    pub fn poll(&mut self) -> bool {
        let mut got_data = false;
        let mut chunks = Vec::new();
        if let Some(rx) = &self.rx {
            while let Ok(chunk) = rx.try_recv() {
                chunks.push(chunk);
                got_data = true;
            }
        }
        for chunk in chunks {
            self.feed_str(&chunk);
        }
        got_data
    }

    fn ensure_row(&mut self) {
        while self.lines.len() <= self.cur_row {
            self.lines.push(Vec::new());
        }
    }

    fn feed_str(&mut self, s: &str) {
        for c in s.chars() {
            match self.esc_state {
                EscState::Normal => match c {
                    '\x1b' => {
                        self.esc_state = EscState::Esc;
                    }
                    '\r' => {
                        self.cur_col = 0;
                    }
                    '\n' => {
                        self.cur_row += 1;
                        self.cur_col = 0;
                        self.ensure_row();
                        if self.lines.len() > MAX_SCROLLBACK {
                            let drop_n = self.lines.len() - MAX_SCROLLBACK;
                            self.lines.drain(..drop_n);
                            self.cur_row = self.cur_row.saturating_sub(drop_n);
                            self.clear_selection();
                        }
                    }
                    '\x08' => {
                        self.cur_col = self.cur_col.saturating_sub(1);
                    }
                    '\t' => {
                        let next_tab = ((self.cur_col / 8) + 1) * 8;
                        while self.cur_col < next_tab {
                            self.put_char(' ');
                        }
                    }
                    '\x07' => {}
                    ch if !ch.is_control() => {
                        self.put_char(ch);
                    }
                    _ => {}
                },
                EscState::Esc => match c {
                    '[' => {
                        self.csi_buf.clear();
                        self.esc_state = EscState::Csi;
                    }
                    ']' => {
                        self.esc_state = EscState::Osc;
                    }
                    _ => {
                        self.esc_state = EscState::Normal;
                    }
                },
                EscState::Csi => {
                    if ('@'..='~').contains(&c) {
                        let seq = std::mem::take(&mut self.csi_buf);
                        self.handle_csi(&seq, c);
                        self.esc_state = EscState::Normal;
                    } else {
                        self.csi_buf.push(c);
                    }
                }
                EscState::Osc => {
                    if c == '\x07' {
                        self.esc_state = EscState::Normal;
                    } else if c == '\x1b' {
                        self.esc_state = EscState::OscEsc;
                    }
                }
                EscState::OscEsc => {
                    self.esc_state = EscState::Normal;
                }
            }
        }
    }

    fn put_char(&mut self, ch: char) {
        self.ensure_row();
        let line = &mut self.lines[self.cur_row];
        while line.len() < self.cur_col {
            line.push(TermCell::default());
        }
        let cell = TermCell {
            ch,
            fg: self.cur_fg,
        };
        if self.cur_col < line.len() {
            line[self.cur_col] = cell;
        } else {
            line.push(cell);
        }
        self.cur_col += 1;
    }

    fn handle_csi(&mut self, params: &str, cmd: char) {
        let clean = params.trim_start_matches('?');
        let nums: Vec<u16> = if clean.is_empty() {
            Vec::new()
        } else {
            clean.split(';').map(|p| p.parse::<u16>().unwrap_or(0)).collect()
        };

        match cmd {
            'm' => self.handle_sgr(&nums),
            'K' => {
                self.ensure_row();
                let mode = nums.first().copied().unwrap_or(0);
                let line = &mut self.lines[self.cur_row];
                match mode {
                    0 => {
                        if self.cur_col < line.len() {
                            line.truncate(self.cur_col);
                        }
                    }
                    1 => {
                        let end = self.cur_col.min(line.len());
                        for c in &mut line[..end] {
                            *c = TermCell::default();
                        }
                    }
                    2 => {
                        line.clear();
                    }
                    _ => {}
                }
            }
            'J' => {
                let mode = nums.first().copied().unwrap_or(0);
                if mode == 2 || mode == 3 {
                    self.lines.clear();
                    self.lines.push(Vec::new());
                    self.cur_row = 0;
                    self.cur_col = 0;
                } else if mode == 0 {
                    self.ensure_row();
                    if self.cur_col < self.lines[self.cur_row].len() {
                        self.lines[self.cur_row].truncate(self.cur_col);
                    }
                    self.lines.truncate(self.cur_row + 1);
                }
            }
            'H' | 'f' => {
                if nums.is_empty() || (nums.first().copied().unwrap_or(1) <= 1 && nums.get(1).copied().unwrap_or(1) <= 1) {
                    if self.lines.len() <= 1 {
                        self.cur_row = 0;
                        self.cur_col = 0;
                    }
                }
            }
            'C' => {
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                self.cur_col += n;
            }
            'D' => {
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                self.cur_col = self.cur_col.saturating_sub(n);
            }
            'G' => {
                let col = nums.first().copied().unwrap_or(1).saturating_sub(1) as usize;
                self.cur_col = col;
            }
            'P' => {
                self.ensure_row();
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                let line = &mut self.lines[self.cur_row];
                if self.cur_col < line.len() {
                    let end = (self.cur_col + n).min(line.len());
                    line.drain(self.cur_col..end);
                }
            }
            _ => {}
        }
    }

    fn handle_sgr(&mut self, nums: &[u16]) {
        if nums.is_empty() {
            self.cur_fg = DEFAULT_FG;
            self.cur_bold = false;
            return;
        }
        let mut i = 0;
        while i < nums.len() {
            match nums[i] {
                0 => {
                    self.cur_fg = DEFAULT_FG;
                    self.cur_bold = false;
                }
                1 => {
                    self.cur_bold = true;
                }
                22 => {
                    self.cur_bold = false;
                }
                30..=37 => {
                    self.cur_fg = ansi_standard_color((nums[i] - 30) as u8, self.cur_bold);
                }
                39 => {
                    self.cur_fg = DEFAULT_FG;
                }
                90..=97 => {
                    self.cur_fg = ansi_standard_color((nums[i] - 90) as u8, true);
                }
                38 => {
                    if i + 2 < nums.len() && nums[i + 1] == 5 {
                        self.cur_fg = ansi_256_color(nums[i + 2] as u8);
                        i += 2;
                    } else if i + 4 < nums.len() && nums[i + 1] == 2 {
                        self.cur_fg = Color32::from_rgb(
                            nums[i + 2] as u8,
                            nums[i + 3] as u8,
                            nums[i + 4] as u8,
                        );
                        i += 4;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    pub fn line_count(&self) -> usize {
        self.lines.len().max(1)
    }

    pub fn clear_selection(&mut self) {
        self.sel_start = None;
        self.sel_end = None;
    }

    pub fn normalized_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        let (a, b) = (self.sel_start?, self.sel_end?);
        if a == b {
            return None;
        }
        if a < b { Some((a, b)) } else { Some((b, a)) }
    }

    pub fn has_selection(&self) -> bool {
        self.normalized_selection().is_some()
    }

    pub fn select_all(&mut self) {
        if self.lines.is_empty() {
            return;
        }
        let last_r = self.lines.len() - 1;
        let last_c = self.lines[last_r].len();
        self.sel_start = Some((0, 0));
        self.sel_end = Some((last_r, last_c));
    }

    pub fn select_word_at(&mut self, row: usize, col: usize) {
        let Some(line) = self.lines.get(row) else { return };
        if line.is_empty() {
            return;
        }
        let c = col.min(line.len().saturating_sub(1));
        let is_word = |ch: char| !ch.is_whitespace();
        if !is_word(line[c].ch) {
            return;
        }
        let mut s = c;
        while s > 0 && is_word(line[s - 1].ch) {
            s -= 1;
        }
        let mut e = c + 1;
        while e < line.len() && is_word(line[e].ch) {
            e += 1;
        }
        self.sel_start = Some((row, s));
        self.sel_end = Some((row, e));
    }

    pub fn selected_text(&self) -> Option<String> {
        let ((r0, c0), (r1, c1)) = self.normalized_selection()?;
        let mut out = String::new();
        let max_r = r1.min(self.lines.len().saturating_sub(1));
        for r in r0..=max_r {
            let line = &self.lines[r];
            let start_c = if r == r0 { c0.min(line.len()) } else { 0 };
            let end_c = if r == r1 { c1.min(line.len()) } else { line.len() };
            if start_c < end_c {
                for cell in &line[start_c..end_c] {
                    out.push(cell.ch);
                }
            }
            if r < max_r {
                out.push('\n');
            }
        }
        if out.is_empty() { None } else { Some(out) }
    }

    fn is_cell_selected(sel: Option<((usize, usize), (usize, usize))>, r: usize, c: usize) -> bool {
        let Some(((r0, c0), (r1, c1))) = sel else { return false };
        if r < r0 || r > r1 {
            false
        } else if r == r0 && r == r1 {
            c >= c0 && c < c1
        } else if r == r0 {
            c >= c0
        } else if r == r1 {
            c < c1
        } else {
            true
        }
    }

    pub fn build_layout_job(&self, font_size: f32, focused: bool) -> egui::text::LayoutJob {
        let mut job = egui::text::LayoutJob::default();
        let font = FontId::monospace(font_size);
        let sel = self.normalized_selection();
        let sel_bg = Color32::from_rgb(38, 79, 120);

        for (r_idx, line) in self.lines.iter().enumerate() {
            let is_cur_row = r_idx == self.cur_row;
            let mut run = String::new();
            let mut run_fg = DEFAULT_FG;
            let mut run_bg = Color32::TRANSPARENT;

            let flush_run = |job: &mut egui::text::LayoutJob, run: &mut String, fg: Color32, bg: Color32| {
                if !run.is_empty() {
                    job.append(
                        run,
                        0.0,
                        TextFormat {
                            font_id: font.clone(),
                            color: fg,
                            background: bg,
                            ..Default::default()
                        },
                    );
                    run.clear();
                }
            };

            for (c_idx, cell) in line.iter().enumerate() {
                let is_cursor = is_cur_row && focused && c_idx == self.cur_col;
                let (fg, bg) = if is_cursor {
                    (Color32::from_rgb(24, 24, 24), Color32::from_rgb(220, 220, 220))
                } else if Self::is_cell_selected(sel, r_idx, c_idx) {
                    (cell.fg, sel_bg)
                } else {
                    (cell.fg, Color32::TRANSPARENT)
                };

                if !run.is_empty() && (fg != run_fg || bg != run_bg) {
                    flush_run(&mut job, &mut run, run_fg, run_bg);
                }
                run_fg = fg;
                run_bg = bg;
                run.push(cell.ch);
            }
            flush_run(&mut job, &mut run, run_fg, run_bg);

            if is_cur_row && focused && self.cur_col >= line.len() {
                if self.cur_col > line.len() {
                    let pad = " ".repeat(self.cur_col - line.len());
                    job.append(
                        &pad,
                        0.0,
                        TextFormat {
                            font_id: font.clone(),
                            color: DEFAULT_FG,
                            ..Default::default()
                        },
                    );
                }
                job.append(
                    " ",
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: Color32::from_rgb(24, 24, 24),
                        background: Color32::from_rgb(220, 220, 220),
                        ..Default::default()
                    },
                );
            }

            if r_idx + 1 < self.lines.len() {
                job.append(
                    "\n",
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: DEFAULT_FG,
                        ..Default::default()
                    },
                );
            }
        }

        job
    }
}
