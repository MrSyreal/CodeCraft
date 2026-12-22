use egui::Color32;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, TryRecvError};
use std::thread;

use super::*;

impl PtyTerminal {
    pub fn start(&mut self, cwd: Option<&std::path::Path>) {
        self.start_with_shell(cwd, None);
    }

    pub fn start_with_shell(&mut self, cwd: Option<&std::path::Path>, shell_override: Option<&str>) {
        if self.running {
            return;
        }
        let pty_system = native_pty_system();
        let pair = match pty_system.openpty(PtySize {
            rows: self.last_rows.max(4),
            cols: self.last_cols.max(20),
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
            let shell = shell_override
                .map(|s| s.to_string())
                .unwrap_or_else(|| std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into()));
            let mut b = CommandBuilder::new(&shell);
            if shell.ends_with("python3") || shell == "python3" {
                b.arg("-i");
            }
            b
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

        self.master = Some(pair.master);
        self.writer = writer;
        self.rx = Some(rx);
        self.running = true;
        self.exited = false;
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

    pub fn resize(&mut self, rows: u16, cols: u16) {
        let r = rows.max(4);
        let c = cols.max(20);
        if r == self.last_rows && c == self.last_cols {
            return;
        }
        self.last_rows = r;
        self.last_cols = c;
        if let Some(master) = &self.master {
            let _ = master.resize(PtySize {
                rows: r,
                cols: c,
                pixel_width: 0,
                pixel_height: 0,
            });
        }
    }

    pub fn restart_with_shell(&mut self, cwd: Option<&std::path::Path>, shell_override: Option<&str>) {
        self.master = None;
        self.writer = None;
        self.rx = None;
        self.running = false;
        self.exited = false;
        self.clear_selection();
        self.search_matches.clear();
        self.search_idx = 0;
        self.pending_scroll_row = None;
        self.lines.clear();
        self.lines.push(Vec::new());
        self.cur_row = 0;
        self.cur_col = 0;
        self.cur_fg = DEFAULT_FG;
        self.cur_bg = Color32::TRANSPARENT;
        self.cur_bold = false;
        self.cur_underline = false;
        self.cur_inverse = false;
        self.esc_state = EscState::Normal;
        self.csi_buf.clear();
        self.alt_screen = false;
        self.saved_normal = None;
        self.start_with_shell(cwd, shell_override);
    }

    pub fn restart(&mut self, cwd: Option<&std::path::Path>) {
        self.restart_with_shell(cwd, None);
    }

    pub fn poll(&mut self) -> bool {
        let mut got_data = false;
        let mut disconnected = false;
        let mut chunks = Vec::new();
        if let Some(rx) = &self.rx {
            loop {
                match rx.try_recv() {
                    Ok(chunk) => {
                        chunks.push(chunk);
                        got_data = true;
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        disconnected = true;
                        break;
                    }
                }
            }
        }
        let had_chunks = !chunks.is_empty();
        for chunk in chunks {
            self.feed_str(&chunk);
        }
        if had_chunks && self.search_open && !self.search_query.is_empty() {
            self.update_search(false);
        }
        if disconnected && self.running {
            self.running = false;
            self.exited = true;
            self.master = None;
            self.writer = None;
            self.rx = None;
            self.feed_str("
[90m[Shell beendet — Enter drücken zum Neustarten][0m
");
            got_data = true;
        }
        got_data
    }

}
