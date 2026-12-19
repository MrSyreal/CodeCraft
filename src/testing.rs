use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestStatus {
    Unknown,
    Passed,
    Failed,
}

#[derive(Clone, Debug)]
pub struct TestItem {
    pub name: String,
    pub command: String,
    pub status: TestStatus,
}

#[derive(Clone, Debug, Default)]
pub struct TestingState {
    pub framework: String,
    pub items: Vec<TestItem>,
    pub last_summary: String,
}

impl TestingState {
    pub fn discover(&mut self, workspace: Option<&Path>) {
        self.items.clear();
        self.framework.clear();
        let Some(ws) = workspace else {
            self.last_summary = "Kein Ordner geöffnet.".into();
            return;
        };

        if ws.join("Cargo.toml").exists() {
            self.framework = "Rust (cargo test)".into();
            self.items.push(TestItem {
                name: "Alle Rust-Tests".into(),
                command: "cargo test".into(),
                status: TestStatus::Unknown,
            });
            // Einzelne Tests per cargo test -- --list entdecken
            if let Ok(out) = Command::new("cargo")
                .args(["test", "--", "--list"])
                .current_dir(ws)
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    if let Some(name) = line.strip_suffix(": test") {
                        let tname = name.trim().to_string();
                        self.items.push(TestItem {
                            name: tname.clone(),
                            command: format!("cargo test {}", tname),
                            status: TestStatus::Unknown,
                        });
                    }
                }
            }
        } else if ws.join("package.json").exists() {
            self.framework = "Node.js (npm test)".into();
            self.items.push(TestItem {
                name: "Alle JS/TS-Tests".into(),
                command: "npm test".into(),
                status: TestStatus::Unknown,
            });
        } else if ws.join("go.mod").exists() {
            self.framework = "Go (go test)".into();
            self.items.push(TestItem {
                name: "Alle Go-Tests".into(),
                command: "go test ./...".into(),
                status: TestStatus::Unknown,
            });
        } else {
            let py = if cfg!(target_os = "windows") { "py" } else { "python3" };
            self.framework = "Python (pytest / unittest)".into();
            self.items.push(TestItem {
                name: "Alle Python-Tests (pytest)".into(),
                command: format!("{} -m pytest", py),
                status: TestStatus::Unknown,
            });
            self.items.push(TestItem {
                name: "Alle Python-Tests (unittest)".into(),
                command: format!("{} -m unittest discover", py),
                status: TestStatus::Unknown,
            });
        }

        self.last_summary = format!("{} Test-Einträge gefunden ({})", self.items.len(), self.framework);
    }

    pub fn run_all_command(&self) -> Option<String> {
        self.items.first().map(|i| i.command.clone())
    }
}
