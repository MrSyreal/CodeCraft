use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RemoteLspConfig {
    pub host: String,
    pub remote_root: String,
    #[serde(default)]
    pub port: Option<u16>,
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Lädt eine optionale Remote-SSH-LSP-Konfiguration aus `<workspace>/.codecraft/remote.json`
/// oder aus der Umgebungsvariable `CODECRAFT_REMOTE_SSH` (`user@host:/remote/pfad`).
pub fn load_remote_config(workspace_root: Option<&Path>) -> Option<RemoteLspConfig> {
    if let Some(ws) = workspace_root {
        let cfg_path = ws.join(".codecraft").join("remote.json");
        if let Ok(raw) = std::fs::read_to_string(&cfg_path) {
            if let Ok(cfg) = serde_json::from_str::<RemoteLspConfig>(&raw) {
                if !cfg.host.trim().is_empty() && !cfg.remote_root.trim().is_empty() {
                    return Some(cfg);
                }
            }
        }
    }
    if let Ok(env_val) = std::env::var("CODECRAFT_REMOTE_SSH") {
        let trimmed = env_val.trim();
        if let Some((host, remote_root)) = trimmed.split_once(':') {
            if !host.trim().is_empty() && !remote_root.trim().is_empty() {
                return Some(RemoteLspConfig {
                    host: host.trim().to_string(),
                    remote_root: remote_root.trim().to_string(),
                    port: None,
                });
            }
        }
    }
    None
}

/// Baut ein `ssh`-Kommando, das den gewünschten LSP-Server über stdio im Remote-Workspace startet.
pub fn build_ssh_lsp_command(cfg: &RemoteLspConfig, bin: &str, args: &[&str]) -> Command {
    let mut remote_cmd = format!("cd {} && {}", shell_quote(&cfg.remote_root), shell_quote(bin));
    for a in args {
        remote_cmd.push(' ');
        remote_cmd.push_str(&shell_quote(a));
    }

    let mut cmd = Command::new("ssh");
    cmd.args(["-T", "-o", "BatchMode=yes"]);
    if let Some(port) = cfg.port {
        cmd.args(["-p", &port.to_string()]);
    }
    cmd.arg(&cfg.host)
        .arg(remote_cmd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_remote_json_and_builds_ssh_command() {
        let dir = std::env::temp_dir().join(format!("cc_remote_lsp_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".codecraft")).unwrap();
        std::fs::write(
            dir.join(".codecraft/remote.json"),
            r#"{"host":"dev@buildbox","remote_root":"/srv/my repo","port":2222}"#,
        )
        .unwrap();

        let cfg = load_remote_config(Some(&dir)).expect("remote config");
        assert_eq!(cfg.host, "dev@buildbox");
        assert_eq!(cfg.port, Some(2222));

        let cmd = build_ssh_lsp_command(&cfg, "rust-analyzer", &[]);
        let args: Vec<String> = cmd
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        assert!(args.contains(&"-p".to_string()));
        assert!(args.contains(&"2222".to_string()));
        assert!(args.iter().any(|a| a.contains("cd '/srv/my repo' && 'rust-analyzer'")));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
