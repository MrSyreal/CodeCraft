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
    pub failure_location: Option<(String, usize)>,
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
                failure_location: None,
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
                            failure_location: None,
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
                failure_location: None,
            });
            if let Ok(raw) = std::fs::read_to_string(ws.join("package.json")) {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(scripts) = val.get("scripts").and_then(|s| s.as_object()) {
                        for k in scripts.keys() {
                            if k.contains("test") || k.contains("check") || k.contains("lint") {
                                self.items.push(TestItem {
                                    name: format!("npm::{}", k),
                                    command: format!("npm run {}", k),
                                    status: TestStatus::Unknown,
                                    failure_location: None,
                                });
                            }
                        }
                    }
                }
            }
        } else if ws.join("go.mod").exists() {
            self.framework = "Go (go test)".into();
            self.items.push(TestItem {
                name: "Alle Go-Tests".into(),
                command: "go test ./...".into(),
                status: TestStatus::Unknown,
                failure_location: None,
            });
            if let Ok(out) = Command::new("go").args(["test", "-list", ".", "./..."]).current_dir(ws).output() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    let trimmed = line.trim();
                    if trimmed.starts_with("Test") && !trimmed.contains(' ') {
                        self.items.push(TestItem {
                            name: format!("go::{}", trimmed),
                            command: format!("go test -run ^{}$ ./...", trimmed),
                            status: TestStatus::Unknown,
                            failure_location: None,
                        });
                    }
                }
            }
        } else {
            let py = if cfg!(target_os = "windows") { "py" } else { "python3" };
            self.framework = "Python (pytest / unittest)".into();
            self.items.push(TestItem {
                name: "Alle Python-Tests (pytest)".into(),
                command: format!("{} -m pytest", py),
                status: TestStatus::Unknown,
                failure_location: None,
            });
            self.items.push(TestItem {
                name: "Alle Python-Tests (unittest)".into(),
                command: format!("{} -m unittest discover", py),
                status: TestStatus::Unknown,
                failure_location: None,
            });
            discover_python_tests(ws, py, &mut self.items);
        }

        self.last_summary = format!("{} Test-Einträge gefunden ({})", self.items.len(), self.framework);
    }

    pub fn run_all_command(&self) -> Option<String> {
        self.items.first().map(|i| i.command.clone())
    }

    pub fn module_run_command(&self, group: &str) -> Option<String> {
        if group == "Suite" || group.is_empty() {
            return self.run_all_command();
        }
        if self.framework.starts_with("Rust") {
            return Some(format!("cargo test {}", group));
        }
        self.run_all_command()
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
                        item.status = status.clone();
                        if status == TestStatus::Passed {
                            item.failure_location = None;
                        }
                    }
                }
            } else if let Some((test_name, file, line_no)) = parse_rust_panic_location(trimmed) {
                if let Some(item) = self
                    .items
                    .iter_mut()
                    .find(|i| i.name == test_name || i.name.ends_with(&format!("::{}", test_name)))
                {
                    item.status = TestStatus::Failed;
                    item.failure_location = Some((file, line_no));
                }
            }
        }
        if passed + failed > 0 {
            self.last_summary = format!("Ergebnis: {} bestanden, {} fehlgeschlagen", passed, failed);
        }
        (passed, failed)
    }
}



fn discover_python_tests(ws: &Path, py: &str, items: &mut Vec<TestItem>) {
    let mut stack = vec![ws.to_path_buf()];
    let mut found = 0usize;
    while let Some(dir) = stack.pop() {
        if found >= 80 {
            break;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let p = entry.path();
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if p.is_dir() {
                if !matches!(name, ".git" | "target" | "node_modules" | "__pycache__" | ".venv" | "venv") {
                    stack.push(p);
                }
            } else if name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py")) {
                let rel = p.strip_prefix(ws).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                if let Ok(content) = std::fs::read_to_string(&p) {
                    for line in content.lines() {
                        let trimmed = line.trim();
                        if let Some(rest) = trimmed.strip_prefix("def test_") {
                            if let Some((fn_part, _)) = rest.split_once('(') {
                                let test_fn = format!("test_{}", fn_part.trim());
                                items.push(TestItem {
                                    name: format!("{}::{}", rel, test_fn),
                                    command: format!("{} -m pytest {}::{}", py, rel, test_fn),
                                    status: TestStatus::Unknown,
                                    failure_location: None,
                                });
                                found += 1;
                                if found >= 80 {
                                    return;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn parse_rust_panic_location(line: &str) -> Option<(String, String, usize)> {
    let rest = line.strip_prefix("thread '")?;
    let (test_name, after_name) = rest.split_once("' panicked at ")?;
    let loc_part = if let Some((_, tail)) = after_name.rsplit_once(", ") {
        tail
    } else {
        after_name
    };
    let loc = loc_part.trim_end_matches(':').trim();
    let mut parts = loc.rsplitn(3, ':');
    let _col = parts.next()?.parse::<usize>().ok()?;
    let line_no = parts.next()?.parse::<usize>().ok()?;
    let file = parts.next()?.trim().to_string();
    if file.is_empty() || line_no == 0 {
        return None;
    }
    Some((test_name.to_string(), file, line_no))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_tests_by_module_and_parses_cargo_output() {
        let mut st = TestingState {
            items: vec![
                TestItem { name: "Alle Rust-Tests".into(), command: "cargo test".into(), status: TestStatus::Unknown, failure_location: None },
                TestItem { name: "git::merge::tests::ok_case".into(), command: "cargo test ok_case".into(), status: TestStatus::Unknown, failure_location: None },
                TestItem { name: "git::merge::tests::fail_case".into(), command: "cargo test fail_case".into(), status: TestStatus::Unknown, failure_location: None },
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

    #[test]
    fn parses_rust_panic_assertion_location_and_module_cmd() {
        let mut st = TestingState {
            framework: "Rust (cargo test)".into(),
            items: vec![
                TestItem { name: "Alle Rust-Tests".into(), command: "cargo test".into(), status: TestStatus::Unknown, failure_location: None },
                TestItem { name: "diff::tests::broken".into(), command: "cargo test diff::tests::broken".into(), status: TestStatus::Unknown, failure_location: None },
            ],
            ..Default::default()
        };
        assert_eq!(st.module_run_command("diff::tests").as_deref(), Some("cargo test diff::tests"));
        let out = "test diff::tests::broken ... FAILED
thread 'diff::tests::broken' panicked at src/diff.rs:42:9:
assertion failed
";
        let (p, f) = st.apply_cargo_output(out);
        assert_eq!((p, f), (0, 1));
        assert_eq!(st.items[1].failure_location, Some(("src/diff.rs".into(), 42)));
    }
}
