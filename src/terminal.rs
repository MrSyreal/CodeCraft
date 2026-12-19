use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use std::io::{Read, Write};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            match chars.peek().copied() {
                // CSI-Sequenzen: ESC [ ... (endet mit einem Buchstaben/Zeichen '@'..='~')
                Some('[') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if ('@'..='~').contains(&nc) {
                            break;
                        }
                    }
                }
                // OSC-Sequenzen (z. B. Fenstertitel): ESC ] ... BEL (\x07) oder ESC \
                Some(']') => {
                    chars.next();
                    while let Some(nc) = chars.next() {
                        if nc == '\x07' {
                            break;
                        }
                        if nc == '\x1b' && chars.peek() == Some(&'\\') {
                            chars.next();
                            break;
                        }
                    }
                }
                _ => {
                    chars.next();
                }
            }
        } else if c != '\r' {
            out.push(c);
        }
    }
    out
}

pub struct PtyTerminal {
    writer: Option<Box<dyn Write + Send>>,
    rx: Option<Receiver<String>>,
    pub buffer: String,
    pub running: bool,
}

impl Default for PtyTerminal {
    fn default() -> Self {
        Self {
            writer: None,
            rx: None,
            buffer: String::from("CodeCraft PTY-Terminal bereit.\n"),
            running: false,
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
            rows: 24,
            cols: 100,
            pixel_width: 0,
            pixel_height: 0,
        }) {
            Ok(p) => p,
            Err(e) => {
                self.buffer.push_str(&format!("PTY-Fehler: {}\n", e));
                return;
            }
        };

        let mut cmd = if cfg!(target_os = "windows") {
            CommandBuilder::new("powershell.exe")
        } else {
            let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".into());
            CommandBuilder::new(shell)
        };
        if let Some(dir) = cwd {
            cmd.cwd(dir);
        }

        if let Err(e) = pair.slave.spawn_command(cmd) {
            self.buffer
                .push_str(&format!("Shell konnte nicht gestartet werden: {}\n", e));
            return;
        }

        let mut reader = match pair.master.try_clone_reader() {
            Ok(r) => r,
            Err(e) => {
                self.buffer.push_str(&format!("Reader-Fehler: {}\n", e));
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

    pub fn send_line(&mut self, line: &str) {
        if !self.running {
            self.start(None);
        }
        if let Some(w) = &mut self.writer {
            let _ = w.write_all(format!("{}\n", line).as_bytes());
            let _ = w.flush();
        }
    }

    pub fn poll(&mut self) -> bool {
        let mut got_data = false;
        if let Some(rx) = &self.rx {
            while let Ok(chunk) = rx.try_recv() {
                self.buffer.push_str(&strip_ansi(&chunk));
                got_data = true;
            }
        }
        if self.buffer.len() > 40_000 {
            let keep = self.buffer.len() - 25_000;
            self.buffer.drain(..keep);
        }
        got_data
    }
}
