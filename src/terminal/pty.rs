use egui::Color32;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, TryRecvError};
use std::thread;

use super::*;

impl PtyTerminal {
    pub fn start(&mut self, cwd: Option<&std::path::Path>) {
        self.start_with_shell(cwd, None);
    }

    fn shell_candidates(shell_override: Option<&str>) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(ov) = shell_override.filter(|s| !s.trim().is_empty()) {
            v.push(ov.to_string());
        }
        if cfg!(target_os = "windows") {
            for fb in ["powershell.exe", "cmd.exe"] {
                if !v.iter().any(|s| s.eq_ignore_ascii_case(fb)) {
                    v.push(fb.to_string());
                }
            }
        } else {
            if let Ok(env_sh) = std::env::var("SHELL") {
                if !env_sh.trim().is_empty() && !v.contains(&env_sh) {
                    v.push(env_sh);
                }
            }
            for fb in ["/bin/bash", "/usr/bin/bash", "/bin/sh"] {
                if !v.iter().any(|s| s == fb) {
                    v.push(fb.to_string());
                }
            }
        }
        v
    }

    pub(crate) fn start_pipe_fallback(
        &mut self,
        cwd: Option<&std::path::Path>,
        candidates: &[String],
        reason: &str,
    ) -> bool {
        let mut last_err: Option<String> = None;
        for shell in candidates {
            let mut cmd = Command::new(shell);
            let lower = shell.to_ascii_lowercase();
            if shell.ends_with("python3") || shell == "python3" {
                cmd.arg("-i");
            } else if lower.ends_with("powershell.exe")
                || lower == "powershell"
                || lower.ends_with("pwsh.exe")
                || lower == "pwsh"
            {
                cmd.args(["-NoLogo", "-NoProfile", "-Command", "-"]);
            }
            cmd.stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            if let Some(dir) = cwd.filter(|d| d.is_dir()) {
                cmd.current_dir(dir);
            }
            match cmd.spawn() {
                Ok(mut child) => {
                    let Some(stdin) = child.stdin.take() else { continue; };
                    let (tx, rx) = channel();
                    if let Some(mut out) = child.stdout.take() {
                        let tx_out = tx.clone();
                        thread::spawn(move || {
                            let mut buf = [0u8; 4096];
                            while let Ok(n) = out.read(&mut buf) {
                                if n == 0 { break; }
                                let text = String::from_utf8_lossy(&buf[..n]).replace('\n', "\r\n");
                                let _ = tx_out.send(text);
                            }
                        });
                    }
                    if let Some(mut err) = child.stderr.take() {
                        thread::spawn(move || {
                            let mut buf = [0u8; 4096];
                            while let Ok(n) = err.read(&mut buf) {
                                if n == 0 { break; }
                                let text = String::from_utf8_lossy(&buf[..n]).replace('\n', "\r\n");
                                let _ = tx.send(text);
                            }
                        });
                    }
                    self.master = None;
                    self.writer = Some(Box::new(stdin));
                    self.rx = Some(rx);
                    self.running = true;
                    self.exited = false;
                    self.pipe_mode = true;
                    self.pipe_child = Some(child);
                    self.feed_str(&format!(
                        "[Pipe-Shell Fallback aktiv / active: {} ({})]\r\n",
                        shell, reason
                    ));
                    return true;
                }
                Err(e) => last_err = Some(format!("{} ({})", shell, e)),
            }
        }
        self.feed_str(&format!(
            "Shell start failed / Shell-Start fehlgeschlagen: {}\r\n",
            last_err.unwrap_or_else(|| reason.to_string())
        ));
        self.exited = true;
        if let Some(mut child) = self.pipe_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.pipe_mode = false;
        false
    }

    pub fn start_with_shell(&mut self, cwd: Option<&std::path::Path>, shell_override: Option<&str>) {
        if self.running {
            return;
        }
        let candidates = Self::shell_candidates(shell_override);
        let pty_system = native_pty_system();
        let pair = match pty_system.openpty(PtySize {
            rows: self.last_rows.max(4),
            cols: self.last_cols.max(20),
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(p) => p,
            Err(e) => {
                self.start_pipe_fallback(cwd, &candidates, &format!("PTY: {}", e));
                return;
            }
        };

        let mut last_err: Option<String> = None;
        let mut spawned_child: Option<Box<dyn portable_pty::Child + Send>> = None;
        for shell in &candidates {
            let mut cmd = CommandBuilder::new(shell);
            if shell.ends_with("python3") || shell == "python3" {
                cmd.arg("-i");
            }
            cmd.env("TERM", "xterm-256color");
            cmd.env("COLORTERM", "truecolor");
            if let Some(dir) = cwd.filter(|d| d.is_dir()) {
                cmd.cwd(dir);
            }
            match pair.slave.spawn_command(cmd) {
                Ok(child) => {
                    spawned_child = Some(child);
                    break;
                }
                Err(e) => last_err = Some(format!("{} ({})", shell, e)),
            }
        }

        if spawned_child.is_none() {
            let reason = last_err.unwrap_or_else(|| "PTY spawn failed".into());
            self.start_pipe_fallback(cwd, &candidates, &reason);
            return;
        }

        let mut reader = match pair.master.try_clone_reader() {
            Ok(r) => r,
            Err(e) => {
                self.feed_str(&format!("Reader error / Reader-Fehler: {}\r\n", e));
                self.exited = true;
                return;
            }
        };
        let writer = match pair.master.take_writer() {
            Ok(w) => Some(w),
            Err(e) => {
                if let Some(mut c) = spawned_child.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
                self.start_pipe_fallback(cwd, &candidates, &format!("PTY writer: {}", e));
                return;
            }
        };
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
        self.pty_child = spawned_child;
        self.running = true;
        self.exited = false;
        self.pipe_mode = false;
        self.pipe_line_buf.clear();
    }

    pub fn send_bytes(&mut self, bytes: &[u8]) {
        if !self.running {
            return;
        }
        if let Some(w) = &mut self.writer {
            if w.write_all(bytes).is_err() || w.flush().is_err() {
                self.running = false;
                self.exited = true;
                self.writer = None;
                self.feed_str("\r\n[Terminal-Eingabe getrennt — Enter zum Neustarten]\r\n");
            }
        }
    }

    pub fn send_text_input(&mut self, text: &str) {
        if self.pipe_mode {
            self.pipe_line_buf.push_str(text);
            self.feed_str(text);
        } else {
            self.send_bytes(text.as_bytes());
        }
    }

    pub fn send_enter(&mut self) {
        if self.pipe_mode {
            let line = std::mem::take(&mut self.pipe_line_buf);
            self.feed_str("\r\n");
            let eol = if cfg!(target_os = "windows") { "\r\n" } else { "\n" };
            self.send_bytes(format!("{}{}", line, eol).as_bytes());
        } else {
            self.send_bytes(b"\r");
        }
    }

    pub fn send_backspace(&mut self) {
        if self.pipe_mode {
            if self.pipe_line_buf.pop().is_some() {
                self.feed_str("\x08 \x08");
            }
        } else {
            self.send_bytes(b"\x7f");
        }
    }

    pub fn send_line(&mut self, line: &str) {
        let eol = if self.pipe_mode {
            if cfg!(target_os = "windows") { "\r\n" } else { "\n" }
        } else {
            "\r"
        };
        if self.pipe_mode {
            self.feed_str(&format!("{}\r\n", line));
        }
        self.send_bytes(format!("{}{}", line, eol).as_bytes());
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
        if let Some(mut child) = self.pipe_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(mut child) = self.pty_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.master = None;
        self.writer = None;
        self.rx = None;
        self.pending_responses.clear();
        self.pipe_line_buf.clear();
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
        if !self.pending_responses.is_empty() {
            let replies = std::mem::take(&mut self.pending_responses);
            for r in replies {
                self.send_bytes(&r);
            }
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

#[cfg(test)]
#[path = "pty_tests.rs"]
mod pty_tests;
