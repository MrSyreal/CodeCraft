pub mod workspace_qa;
mod parser;
mod profiles;

use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

#[allow(unused_imports)]
pub use parser::parse_compiler_output;
#[allow(unused_imports)]
pub use profiles::{discover_build_profiles, parse_tasks_json_str, BuildProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
    Hint,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum DiagnosticSource {
    Build,
    Lsp,
}

/// UI-entkoppelte Diagnose-Struktur.
/// `explanation` dient als definierter Hook für den späteren KI-Erklär-/Lern-Modus (Phase 4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticItem {
    pub file: PathBuf,
    pub line: usize,
    pub col: Option<usize>,
    pub severity: DiagnosticSeverity,
    pub code: Option<String>,
    pub message: String,
    pub source: DiagnosticSource,
    pub suggestion: Option<String>,
    #[allow(dead_code)]
    pub explanation: Option<String>,
}

struct BuildRunResult {
    raw_output: String,
    items: Vec<DiagnosticItem>,
    exit_code: Option<i32>,
    duration_ms: u64,
}


#[derive(Default)]
pub struct BuildDiagnosticsState {
    pub items: Vec<DiagnosticItem>,
    pub raw_output: String,
    pub last_command: String,
    pub last_duration_ms: Option<u64>,
    pub exit_code: Option<i32>,
    pub running: bool,
    pub selected_profile: usize,
    rx: Option<Receiver<BuildRunResult>>,
}

impl BuildDiagnosticsState {
    /// Startet einen Build-/Check-Befehl asynchron im Hintergrund, ohne die egui-UI zu blockieren.
    pub fn start_build(&mut self, workspace: PathBuf, cmd: String) {
        self.last_command = cmd.clone();
        self.running = true;
        self.exit_code = None;
        self.last_duration_ms = None;
        self.raw_output = format!("$ {}\n(Läuft...)", cmd);

        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);

        std::thread::spawn(move || {
            let started = Instant::now();
            #[cfg(target_os = "windows")]
            let output_res = Command::new("cmd")
                .args(["/C", &cmd])
                .current_dir(&workspace)
                .output();
            #[cfg(not(target_os = "windows"))]
            let output_res = Command::new("sh")
                .args(["-c", &cmd])
                .current_dir(&workspace)
                .output();

            let duration_ms = started.elapsed().as_millis() as u64;
            let result = match output_res {
                Ok(out) => {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    let mut combined = String::new();
                    if !stdout.is_empty() {
                        combined.push_str(&stdout);
                    }
                    if !stderr.is_empty() {
                        if !combined.is_empty() && !combined.ends_with('\n') {
                            combined.push('\n');
                        }
                        combined.push_str(&stderr);
                    }
                    let items = parse_compiler_output(&combined, &workspace);
                    BuildRunResult {
                        raw_output: combined,
                        items,
                        exit_code: out.status.code(),
                        duration_ms,
                    }
                }
                Err(err) => BuildRunResult {
                    raw_output: format!("Fehler beim Starten von '{}': {}", cmd, err),
                    items: Vec::new(),
                    exit_code: Some(-1),
                    duration_ms,
                },
            };
            let _ = tx.send(result);
        });
    }

    /// Übernimmt fertige Hintergrund-Ergebnisse. Gibt `true` zurück, wenn ein Lauf gerade abgeschlossen wurde.
    pub fn poll(&mut self) -> bool {
        let Some(rx) = &self.rx else {
            return false;
        };
        match rx.try_recv() {
            Ok(res) => {
                self.raw_output = res.raw_output;
                self.items = res.items;
                self.exit_code = res.exit_code;
                self.last_duration_ms = Some(res.duration_ms);
                self.running = false;
                self.rx = None;
                true
            }
            Err(mpsc::TryRecvError::Empty) => false,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.running = false;
                self.rx = None;
                false
            }
        }
    }

    pub fn counts(&self) -> (usize, usize) {
        let mut errors = 0;
        let mut warnings = 0;
        for item in &self.items {
            match item.severity {
                DiagnosticSeverity::Error => errors += 1,
                DiagnosticSeverity::Warning => warnings += 1,
                _ => {}
            }
        }
        (errors, warnings)
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn parses_cargo_rust_diagnostics_with_help() {
        let sample = r#"
error[E0382]: borrow of moved value: `x`
  --> src/main.rs:14:20
   |
12 |     let y = x;
   |             - value moved here
help: consider cloning the value if the performance cost is acceptable

warning: unused variable: `z`
  --> src/lib.rs:5:9
"#;
        let ws = Path::new("/tmp/demo");
        let parsed = parse_compiler_output(sample, ws);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].file, PathBuf::from("/tmp/demo/src/main.rs"));
        assert_eq!(parsed[0].line, 14);
        assert_eq!(parsed[0].col, Some(20));
        assert_eq!(parsed[0].code.as_deref(), Some("E0382"));
        assert_eq!(parsed[0].severity, DiagnosticSeverity::Error);
        assert!(parsed[0].suggestion.as_deref().unwrap().contains("cloning"));
        assert_eq!(parsed[1].severity, DiagnosticSeverity::Warning);
        assert_eq!(parsed[1].line, 5);
    }

    #[test]
    fn parses_gcc_and_python_diagnostics() {
        let sample = "src/app.c:22:7: error: expected ';' before '}' token\n  File \"script.py\", line 9, in <module>\n";
        let ws = Path::new("/ws");
        let parsed = parse_compiler_output(sample, ws);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].file, PathBuf::from("/ws/src/app.c"));
        assert_eq!(parsed[0].line, 22);
        assert_eq!(parsed[0].col, Some(7));
        assert_eq!(parsed[1].file, PathBuf::from("/ws/script.py"));
        assert_eq!(parsed[1].line, 9);
    }

    #[test]
    fn parses_vscode_tasks_json() {
        let json = r#"{
            "version": "2.0.0",
            "tasks": [
                { "label": "check-all", "type": "shell", "command": "cargo", "args": ["check", "--all-targets"] }
            ]
        }"#;
        let profiles = parse_tasks_json_str(json);
        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].label, "Task: check-all");
        assert_eq!(profiles[0].command, "cargo check --all-targets");
    }
}
