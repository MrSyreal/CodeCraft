use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use serde_json::Value;

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub(super) fn detect_adapter_for_file(file: &Path) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    let ext = file.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "rs" | "c" | "cpp" | "cc" | "h" | "hpp" => {
            if command_exists("lldb-dap") {
                Some(("lldb-dap", "lldb-dap", &[]))
            } else if command_exists("lldb-vscode") {
                Some(("lldb-vscode", "lldb-vscode", &[]))
            } else if command_exists("codelldb") {
                Some(("codelldb", "codelldb", &[]))
            } else if command_exists("gdb") {
                Some(("gdb-dap", "gdb", &["-i=dap"]))
            } else {
                None
            }
        }
        "py" => {
            let py = if cfg!(target_os = "windows") { "py" } else { "python3" };
            let has_debugpy = Command::new(py)
                .args(["-c", "import debugpy"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if has_debugpy {
                Some(("debugpy", py, &["-m", "debugpy.adapter"]))
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(crate) fn parse_launch_json_program(launch_txt: &str, workspace: &Path) -> Option<PathBuf> {
    let val: Value = serde_json::from_str(launch_txt).ok()?;
    let configs = val.get("configurations")?.as_array()?;
    let first = configs.first()?;
    let raw = first.get("program")?.as_str()?;
    let ws_str = workspace.to_string_lossy();
    let expanded = raw.replace("${workspaceFolder}", &ws_str);
    Some(PathBuf::from(expanded))
}

pub(crate) fn resolve_cargo_binary(workspace: &Path) -> Option<PathBuf> {
    let toml = std::fs::read_to_string(workspace.join("Cargo.toml")).ok()?;
    let mut in_package = false;
    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if in_package && t.starts_with("name") {
            if let Some((_, rhs)) = t.split_once('=') {
                let name = rhs.trim().trim_matches('"').trim_matches('\'');
                if !name.is_empty() {
                    let candidate = workspace.join("target").join("debug").join(name);
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    None
}

pub(super) fn resolve_debug_target(workspace: Option<&Path>, active_file: &Path) -> PathBuf {
    if let Some(ws) = workspace {
        let launch_path = ws.join(".vscode").join("launch.json");
        if let Ok(txt) = std::fs::read_to_string(&launch_path) {
            if let Some(prog) = parse_launch_json_program(&txt, ws) {
                if prog.is_file() {
                    return prog;
                }
            }
        }
        if active_file.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Some(bin) = resolve_cargo_binary(ws) {
                return bin;
            }
        }
    }
    active_file.to_path_buf()
}

