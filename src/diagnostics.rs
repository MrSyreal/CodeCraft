use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildProfile {
    pub label: String,
    pub command: String,
}

/// Liest Shell-Tasks aus `.vscode/tasks.json` (falls vorhanden).
pub fn parse_tasks_json_str(raw: &str) -> Vec<BuildProfile> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(tasks) = val.get("tasks").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for task in tasks {
        let Some(cmd) = task.get("command").and_then(|v| v.as_str()) else {
            continue;
        };
        let label = task
            .get("label")
            .and_then(|v| v.as_str())
            .unwrap_or(cmd)
            .trim()
            .to_string();
        let mut full_cmd = cmd.trim().to_string();
        if let Some(args) = task.get("args").and_then(|v| v.as_array()) {
            for a in args {
                if let Some(s) = a.as_str() {
                    full_cmd.push(' ');
                    full_cmd.push_str(s);
                }
            }
        }
        if !full_cmd.is_empty() {
            out.push(BuildProfile {
                label: format!("Task: {}", label),
                command: full_cmd,
            });
        }
    }
    out
}

/// Ermittelt verfügbare Build-/Test-Profile aus `.vscode/tasks.json` und Projektdateien.
pub fn discover_build_profiles(workspace: &Path) -> Vec<BuildProfile> {
    let mut profiles: Vec<BuildProfile> = Vec::new();

    let tasks_path = workspace.join(".vscode").join("tasks.json");
    if let Ok(raw) = std::fs::read_to_string(&tasks_path) {
        profiles.extend(parse_tasks_json_str(&raw));
    }

    let mut push_unique = |label: &str, command: &str| {
        if !profiles.iter().any(|p| p.command == command) {
            profiles.push(BuildProfile {
                label: label.to_string(),
                command: command.to_string(),
            });
        }
    };

    if workspace.join("Cargo.toml").exists() {
        push_unique("Cargo Check", "cargo check --all-targets");
        push_unique("Cargo Build", "cargo build");
        push_unique("Cargo Test", "cargo test");
        push_unique("Cargo Clippy", "cargo clippy --all-targets");
        push_unique("Cargo Release", "cargo build --release");
    }
    if workspace.join("package.json").exists() {
        push_unique("NPM Build", "npm run build");
        push_unique("NPM Test", "npm test");
        push_unique("NPM Lint", "npm run lint");
    }
    if workspace.join("pyproject.toml").exists() || workspace.join("pytest.ini").exists() {
        push_unique("Pytest", "pytest");
        push_unique("Python Build", "python3 -m build");
    }
    if workspace.join("go.mod").exists() {
        push_unique("Go Build", "go build ./...");
        push_unique("Go Test", "go test ./...");
    }
    if workspace.join("Makefile").exists() {
        push_unique("Make", "make");
        push_unique("Make Test", "make test");
    }

    drop(push_unique);
    if profiles.is_empty() {
        profiles.push(BuildProfile {
            label: "Workspace Info".to_string(),
            command: "ls -la".to_string(),
        });
    }
    profiles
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

fn resolve_path(raw: &str, workspace: &Path) -> PathBuf {
    let p = PathBuf::from(raw.trim());
    if p.is_absolute() {
        p
    } else {
        workspace.join(p)
    }
}

fn parse_rust_header(line: &str) -> Option<(DiagnosticSeverity, Option<String>, String)> {
    let trimmed = line.trim_start();
    let (sev, rest) = if let Some(r) = trimmed.strip_prefix("error") {
        (DiagnosticSeverity::Error, r)
    } else if let Some(r) = trimmed.strip_prefix("warning") {
        (DiagnosticSeverity::Warning, r)
    } else {
        return None;
    };

    if let Some(after_bracket) = rest.strip_prefix('[') {
        let (code, after_code) = after_bracket.split_once("]:")?;
        return Some((sev, Some(code.trim().to_string()), after_code.trim().to_string()));
    }
    if let Some(msg) = rest.strip_prefix(':') {
        let msg = msg.trim();
        if !msg.is_empty() && !msg.starts_with("could not compile") && !msg.starts_with("aborting due to") {
            return Some((sev, None, msg.to_string()));
        }
    }
    None
}

fn parse_location_triple(loc: &str) -> Option<(&str, usize, Option<usize>)> {
    let parts: Vec<&str> = loc.trim().rsplitn(3, ':').collect();
    if parts.len() == 3 {
        if let (Ok(col), Ok(line)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) {
            return Some((parts[2], line, Some(col)));
        }
    }
    let parts2: Vec<&str> = loc.trim().rsplitn(2, ':').collect();
    if parts2.len() == 2 {
        if let Ok(line) = parts2[0].parse::<usize>() {
            return Some((parts2[1], line, None));
        }
    }
    None
}

/// Parst Compiler-Ausgaben (Rust/Cargo, GCC/Clang/Go/TS, Python) in strukturierte `DiagnosticItem`s.
pub fn parse_compiler_output(output: &str, workspace: &Path) -> Vec<DiagnosticItem> {
    let mut items: Vec<DiagnosticItem> = Vec::new();
    let mut pending_rust: Option<(DiagnosticSeverity, Option<String>, String)> = None;

    for raw_line in output.lines() {
        let trimmed = raw_line.trim();

        // 1. Rust/Cargo Header (`error[E0382]: ...` / `warning: ...`)
        if let Some(header) = parse_rust_header(raw_line) {
            pending_rust = Some(header);
            continue;
        }

        // 2. Rust/Cargo Span (`--> src/main.rs:12:5`)
        if let Some(loc) = trimmed.strip_prefix("-->").map(str::trim) {
            if let (Some((sev, code, msg)), Some((file, line, col))) =
                (pending_rust.take(), parse_location_triple(loc))
            {
                items.push(DiagnosticItem {
                    file: resolve_path(file, workspace),
                    line,
                    col,
                    severity: sev,
                    code,
                    message: msg,
                    source: DiagnosticSource::Build,
                    suggestion: None,
                    explanation: None,
                });
                continue;
            }
        }

        // 3. Rust `help:`-Zeile an letztes Item anhängen
        if let Some(help) = trimmed.strip_prefix("help:").or_else(|| trimmed.strip_prefix("= help:")).map(str::trim) {
            if let Some(last) = items.last_mut() {
                if last.suggestion.is_none() && !help.is_empty() {
                    last.suggestion = Some(help.to_string());
                    continue;
                }
            }
        }

        // 4. Python Traceback (`File "app.py", line 42, in main`)
        if let Some(rest) = trimmed.strip_prefix("File \"") {
            if let Some((file, after_file)) = rest.split_once("\", line ") {
                let line_digits: String = after_file
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(line) = line_digits.parse::<usize>() {
                    items.push(DiagnosticItem {
                        file: resolve_path(file, workspace),
                        line,
                        col: None,
                        severity: DiagnosticSeverity::Error,
                        code: None,
                        message: trimmed.to_string(),
                        source: DiagnosticSource::Build,
                        suggestion: None,
                        explanation: None,
                    });
                    continue;
                }
            }
        }

        // 5. Standard-Format `file:line:col: error|warning: message` (GCC, Clang, Go, tsc)
        for (needle, sev) in [
            (": error:", DiagnosticSeverity::Error),
            (": warning:", DiagnosticSeverity::Warning),
        ] {
            if let Some((loc_part, msg_part)) = trimmed.split_once(needle) {
                if let Some((file, line, col)) = parse_location_triple(loc_part) {
                    if !file.is_empty() && !file.contains(' ') {
                        items.push(DiagnosticItem {
                            file: resolve_path(file, workspace),
                            line,
                            col,
                            severity: sev,
                            code: None,
                            message: msg_part.trim().to_string(),
                            source: DiagnosticSource::Build,
                            suggestion: None,
                            explanation: None,
                        });
                        break;
                    }
                }
            }
        }
    }

    // Doppelte Einträge entfernen
    let mut deduped: Vec<DiagnosticItem> = Vec::with_capacity(items.len());
    for item in items {
        if !deduped.iter().any(|d| {
            d.file == item.file
                && d.line == item.line
                && d.col == item.col
                && d.message == item.message
        }) {
            deduped.push(item);
        }
    }
    deduped
}

#[cfg(test)]
mod tests {
    use super::*;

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
