use std::path::Path;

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

    if crate::ui::settings::live::build_tasks_autodiscovery() {
        let tasks_path = workspace.join(".vscode").join("tasks.json");
        if let Ok(raw) = std::fs::read_to_string(&tasks_path) {
            profiles.extend(parse_tasks_json_str(&raw));
        }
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

