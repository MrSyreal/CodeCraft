use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunConfigFile {
    #[serde(default)]
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub cwd: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub preview_url: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
}

pub fn run_json_path(workspace: &Path) -> PathBuf {
    workspace.join(".codecraft").join("run.json")
}

pub fn load_run_config(workspace: &Path) -> Option<RunConfigFile> {
    let path = run_json_path(workspace);
    let raw = std::fs::read_to_string(path).ok()?;
    let cfg: RunConfigFile = serde_json::from_str(&raw).ok()?;
    if cfg.command.trim().is_empty() {
        return None;
    }
    Some(cfg)
}

pub fn ensure_sample_run_config(workspace: &Path) -> std::io::Result<PathBuf> {
    let path = run_json_path(workspace);
    if path.exists() {
        return Ok(path);
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let sample = RunConfigFile {
        name: "Custom Project Run".into(),
        command: "cargo".into(),
        args: vec!["run".into()],
        cwd: None,
        env: BTreeMap::new(),
        preview_url: None,
        kind: Some("native".into()),
    };
    let json = serde_json::to_string_pretty(&sample).unwrap_or_else(|_| "{}".into());
    std::fs::write(&path, format!("{json}\n"))?;
    Ok(path)
}
