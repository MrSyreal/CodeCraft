#[derive(Clone, Debug)]
pub struct InstallSuggestion {
    pub label: String,
    pub command: String,
}

pub fn detect_missing_package(stderr_or_out: &str) -> Option<InstallSuggestion> {
    let s = stderr_or_out.to_lowercase();
    let is_win = cfg!(target_os = "windows");

    if s.contains("no module named 'pil'") || s.contains("no module named \"pil\"") {
        let cmd = if is_win {
            "py -m venv .venv && .venv\\Scripts\\pip install pillow"
        } else {
            "python3 -m venv .venv && .venv/bin/pip install pillow"
        };
        return Some(InstallSuggestion {
            label: "Python-Bibliothek 'Pillow' (Bildbearbeitung) fehlt".into(),
            command: cmd.into(),
        });
    }

    if let Some(idx) = s.find("no module named ") {
        let rest = s[idx + "no module named ".len()..].trim();
        let pkg: String = rest
            .trim_start_matches(['\'', '"'])
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
            .collect();
        if !pkg.is_empty() {
            let cmd = if is_win {
                format!("py -m venv .venv && .venv\\Scripts\\pip install {}", pkg)
            } else {
                format!("python3 -m venv .venv && .venv/bin/pip install {}", pkg)
            };
            return Some(InstallSuggestion {
                label: format!("Python-Bibliothek '{}' fehlt", pkg),
                command: cmd,
            });
        }
    }

    if s.contains("python: not found") || s.contains("'python' is not recognized") {
        let cmd = if is_win {
            "winget install Python.Python.3.12"
        } else {
            "sudo apt install -y python3 python3-venv python3-pip"
        };
        return Some(InstallSuggestion {
            label: "Python ist nicht installiert oder nicht im PATH".into(),
            command: cmd.into(),
        });
    }

    if s.contains("node: not found") || s.contains("'node' is not recognized") {
        let cmd = if is_win {
            "winget install OpenJS.NodeJS.LTS"
        } else {
            "sudo apt install -y nodejs npm"
        };
        return Some(InstallSuggestion {
            label: "Node.js / npm fehlt".into(),
            command: cmd.into(),
        });
    }

    None
}
