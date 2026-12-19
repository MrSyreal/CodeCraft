use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::thread;

pub struct LspClient {
    pub language: String,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    rx: Option<Receiver<String>>,
    pub diagnostics: Vec<String>,
    pub active: bool,
}

impl Default for LspClient {
    fn default() -> Self {
        Self {
            language: "keiner".into(),
            child: None,
            stdin: None,
            rx: None,
            diagnostics: Vec::new(),
            active: false,
        }
    }
}

impl LspClient {
    pub fn start_for_file(&mut self, file: &Path, workspace: &Path) {
        let ext = file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let (bin, args, lang): (&str, &[&str], &str) = match ext.as_str() {
            "rs" => ("rust-analyzer", &[], "Rust (rust-analyzer)"),
            "py" => ("pyright-langserver", &["--stdio"], "Python (pyright)"),
            "c" | "cpp" | "h" | "hpp" => ("clangd", &[], "C/C++ (clangd)"),
            "js" | "ts" | "jsx" | "tsx" => ("typescript-language-server", &["--stdio"], "JS/TS"),
            _ => return,
        };

        if self.active && self.language == lang {
            return;
        }
        self.stop();

        let mut child = match Command::new(bin)
            .args(args)
            .current_dir(workspace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(_) => {
                self.language = format!("{} (nicht installiert)", bin);
                self.active = false;
                return;
            }
        };

        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let (tx, rx) = channel();

        if let Some(out) = stdout {
            thread::spawn(move || {
                let mut reader = BufReader::new(out);
                loop {
                    let mut content_len: usize = 0;
                    let mut header = String::new();
                    loop {
                        header.clear();
                        if reader.read_line(&mut header).unwrap_or(0) == 0 {
                            return;
                        }
                        let trimmed = header.trim();
                        if trimmed.is_empty() {
                            break;
                        }
                        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
                            content_len = rest.trim().parse().unwrap_or(0);
                        }
                    }
                    if content_len > 0 {
                        let mut body = vec![0u8; content_len];
                        if reader.read_exact(&mut body).is_ok() {
                            let _ = tx.send(String::from_utf8_lossy(&body).to_string());
                        }
                    }
                }
            });
        }

        self.stdin = stdin;
        self.rx = Some(rx);
        self.child = Some(child);
        self.language = lang.into();
        self.active = true;

        let init = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "processId": std::process::id(),
                "rootUri": format!("file://{}", workspace.display()),
                "capabilities": {}
            }
        });
        self.send_json(&init);
    }

    pub fn send_json(&mut self, value: &serde_json::Value) {
        if let Some(stdin) = &mut self.stdin {
            let body = value.to_string();
            let msg = format!("Content-Length: {}\r\n\r\n{}", body.len(), body);
            let _ = stdin.write_all(msg.as_bytes());
            let _ = stdin.flush();
        }
    }

    pub fn poll(&mut self) {
        if let Some(rx) = &self.rx {
            while let Ok(raw) = rx.try_recv() {
                if raw.contains("publishDiagnostics") {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                        if let Some(arr) = v["params"]["diagnostics"].as_array() {
                            self.diagnostics.clear();
                            for d in arr {
                                let line = d["range"]["start"]["line"].as_u64().unwrap_or(0) + 1;
                                let msg = d["message"].as_str().unwrap_or("");
                                self.diagnostics.push(format!("Zeile {}: {}", line, msg));
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
        }
        self.stdin = None;
        self.rx = None;
        self.active = false;
    }
}
