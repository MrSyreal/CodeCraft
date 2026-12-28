use std::collections::BTreeMap;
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
    pub run_on_save: bool,
    pub filter: String,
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

    /// Gruppiert gefilterte Tests nach Modul-Präfix für die Baumansicht.
    pub fn grouped_indices(&self) -> BTreeMap<String, Vec<usize>> {
        let q = self.filter.trim().to_lowercase();
        let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (idx, item) in self.items.iter().enumerate() {
            if !q.is_empty() && !item.name.to_lowercase().contains(&q) {
                continue;
            }
            let group = match item.name.rsplit_once("::") {
                Some((prefix, _)) => prefix.to_string(),
                None => "Suite".to_string(),
            };
            groups.entry(group).or_default().push(idx);
        }
        groups
    }

    /// Parst Standard-`cargo test`-Ausgaben und aktualisiert die Status-Icons.
    pub fn apply_cargo_output(&mut self, output: &str) -> (usize, usize) {
        let mut passed = 0usize;
        let mut failed = 0usize;
        for line in output.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("test ") {
                if let Some((name, result)) = rest.rsplit_once(" ... ") {
                    let status = match result.trim() {
                        "ok" => {
                            passed += 1;
                            TestStatus::Passed
                        }
                        "FAILED" => {
                            failed += 1;
                            TestStatus::Failed
                        }
                        _ => continue,
                    };
                    if let Some(item) = self.items.iter_mut().find(|i| i.name == name.trim()) {
                        item.status = status;
                    }
                }
            }
        }
        if passed + failed > 0 {
            self.last_summary = format!("Ergebnis: {} bestanden, {} fehlgeschlagen", passed, failed);
        }
        (passed, failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_tests_by_module_and_parses_cargo_output() {
        let mut st = TestingState {
            items: vec![
                TestItem { name: "Alle Rust-Tests".into(), command: "cargo test".into(), status: TestStatus::Unknown },
                TestItem { name: "git::merge::tests::ok_case".into(), command: "cargo test ok_case".into(), status: TestStatus::Unknown },
                TestItem { name: "git::merge::tests::fail_case".into(), command: "cargo test fail_case".into(), status: TestStatus::Unknown },
            ],
            ..Default::default()
        };
        let groups = st.grouped_indices();
        assert_eq!(groups.get("git::merge::tests").map(|v| v.len()), Some(2));

        let out = "test git::merge::tests::ok_case ... ok\ntest git::merge::tests::fail_case ... FAILED\n";
        let (p, f) = st.apply_cargo_output(out);
        assert_eq!((p, f), (1, 1));
        assert_eq!(st.items[1].status, TestStatus::Passed);
        assert_eq!(st.items[2].status, TestStatus::Failed);
    }
}
