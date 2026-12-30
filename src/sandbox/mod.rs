pub mod trust;
pub mod worktree;

use std::path::Path;
use std::process::{Command, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxBackend {
    Bubblewrap,
    Seatbelt,
    WindowsRestricted,
    HostFallback,
}

impl SandboxBackend {
    pub fn label(self) -> &'static str {
        match self {
            SandboxBackend::Bubblewrap => "bwrap",
            SandboxBackend::Seatbelt => "seatbelt",
            SandboxBackend::WindowsRestricted => "win-safe",
            SandboxBackend::HostFallback => "host",
        }
    }
}

#[derive(Debug)]
pub struct SandboxedOutput {
    pub backend: SandboxBackend,
    pub output: Output,
}

pub fn bwrap_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new("/usr/bin/bwrap").exists()
            || Path::new("/bin/bwrap").exists()
            || Command::new("bwrap")
                .arg("--version")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

pub fn seatbelt_available() -> bool {
    #[cfg(target_os = "macos")]
    {
        Path::new("/usr/bin/sandbox-exec").exists()
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub fn windows_restricted_available() -> bool {
    cfg!(target_os = "windows")
}

pub fn active_backend() -> SandboxBackend {
    if !crate::ui::settings::live::sandbox_bwrap_enabled() {
        return SandboxBackend::HostFallback;
    }
    if bwrap_available() {
        SandboxBackend::Bubblewrap
    } else if seatbelt_available() {
        SandboxBackend::Seatbelt
    } else if windows_restricted_available() {
        SandboxBackend::WindowsRestricted
    } else {
        SandboxBackend::HostFallback
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn build_seatbelt_profile(workspace: &Path, allow_network: bool, ro_mounts: bool) -> String {
    let ws = workspace
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    let mut profile = String::from("(version 1)\n(allow default)\n");
    if ro_mounts {
        profile.push_str("(deny file-write*)\n");
        profile.push_str(&format!(
            "(allow file-write* (subpath \"{ws}\") (subpath \"/tmp\") (subpath \"/private/tmp\") (subpath \"/var/folders\") (literal \"/dev/null\"))\n"
        ));
    }
    if !allow_network {
        profile.push_str("(deny network*)\n");
    }
    profile
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn windows_sanitized_env(allow_network: bool) -> Vec<(String, String)> {
    const SAFE_KEYS: &[&str] = &[
        "SystemRoot",
        "WINDIR",
        "COMSPEC",
        "PATH",
        "PATHEXT",
        "OS",
        "NUMBER_OF_PROCESSORS",
        "PROCESSOR_ARCHITECTURE",
        "USERPROFILE",
        "HOMEDRIVE",
        "HOMEPATH",
        "CARGO_HOME",
        "RUSTUP_HOME",
    ];
    let mut env = Vec::new();
    for key in SAFE_KEYS {
        if let Ok(val) = std::env::var(key) {
            env.push(((*key).to_string(), val));
        }
    }
    let tmp_dir = std::env::temp_dir().join("codecraft-sandbox");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let tmp_str = tmp_dir.to_string_lossy().to_string();
    env.push(("TEMP".into(), tmp_str.clone()));
    env.push(("TMP".into(), tmp_str));
    env.push(("__PSLockdownPolicy".into(), "4".into()));
    env.push(("CODECRAFT_SANDBOX".into(), "win-safe".into()));
    if !allow_network {
        env.push(("HTTP_PROXY".into(), "http://127.0.0.1:0".into()));
        env.push(("HTTPS_PROXY".into(), "http://127.0.0.1:0".into()));
        env.push(("NO_PROXY".into(), String::new()));
    }
    env
}

#[cfg(target_os = "linux")]
fn run_bwrap(ws: &Path, cmd: &str, allow_network: bool) -> Option<SandboxedOutput> {
    let mut c = Command::new("bwrap");
    c.arg("--die-with-parent")
        .arg("--new-session")
        .arg("--unshare-pid");
    if !allow_network && crate::ui::settings::live::sandbox_unshare_net() {
        c.arg("--unshare-net");
    }
    if crate::ui::settings::live::sandbox_readonly_mounts() {
        for ro in ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc"] {
            if Path::new(ro).exists() {
                c.args(["--ro-bind", ro, ro]);
            }
        }
    }
    c.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
    if let Ok(home) = std::env::var("HOME") {
        let home_path = Path::new(&home);
        for tool_dir in [".cargo", ".rustup"] {
            let full = home_path.join(tool_dir);
            if full.exists() {
                let s = full.to_string_lossy().to_string();
                c.args(["--ro-bind", &s, &s]);
            }
        }
    }
    let ws_str = ws.to_string_lossy().to_string();
    c.args(["--bind", &ws_str, &ws_str])
        .args(["--chdir", &ws_str])
        .args(["--", "/bin/sh", "-c", cmd]);
    c.output().ok().map(|output| SandboxedOutput {
        backend: SandboxBackend::Bubblewrap,
        output,
    })
}

#[cfg(target_os = "macos")]
fn run_seatbelt(ws: &Path, cmd: &str, allow_network: bool) -> Option<SandboxedOutput> {
    let net_allowed = allow_network || !crate::ui::settings::live::sandbox_unshare_net();
    let ro_mounts = crate::ui::settings::live::sandbox_readonly_mounts();
    let profile = build_seatbelt_profile(ws, net_allowed, ro_mounts);
    Command::new("/usr/bin/sandbox-exec")
        .args(["-p", &profile, "/bin/sh", "-c", cmd])
        .current_dir(ws)
        .output()
        .ok()
        .map(|output| SandboxedOutput {
            backend: SandboxBackend::Seatbelt,
            output,
        })
}

#[cfg(target_os = "windows")]
fn run_windows_restricted(ws: &Path, cmd: &str, allow_network: bool) -> Option<SandboxedOutput> {
    let net_allowed = allow_network || !crate::ui::settings::live::sandbox_unshare_net();
    let env = windows_sanitized_env(net_allowed);
    Command::new("cmd.exe")
        .args(["/D", "/C", cmd])
        .env_clear()
        .envs(env)
        .current_dir(ws)
        .output()
        .ok()
        .map(|output| SandboxedOutput {
            backend: SandboxBackend::WindowsRestricted,
            output,
        })
}

/// Führt einen Shell-Befehl im Workspace aus und nutzt je nach OS das passende Sandbox-Backend:
/// Linux (`bwrap`), macOS (`sandbox-exec`/Seatbelt) oder Windows (`win-safe` Restricted Env).
pub fn run_shell_command(
    workspace: &Path,
    cmd: &str,
    allow_network: bool,
) -> Result<SandboxedOutput, String> {
    let ws = std::fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());

    if crate::ui::settings::live::sandbox_bwrap_enabled() {
        #[cfg(target_os = "linux")]
        if bwrap_available() {
            if let Some(res) = run_bwrap(&ws, cmd, allow_network) {
                return Ok(res);
            }
        }
        #[cfg(target_os = "macos")]
        if seatbelt_available() {
            if let Some(res) = run_seatbelt(&ws, cmd, allow_network) {
                return Ok(res);
            }
        }
        #[cfg(target_os = "windows")]
        if windows_restricted_available() {
            if let Some(res) = run_windows_restricted(&ws, cmd, allow_network) {
                return Ok(res);
            }
        }
    }

    let output = crate::platform::shell_command(cmd)
        .current_dir(&ws)
        .output()
        .map_err(|e| format!("Shell-Befehl fehlgeschlagen: {}", e))?;

    Ok(SandboxedOutput {
        backend: SandboxBackend::HostFallback,
        output,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runs_command_inside_workspace() {
        let dir = std::env::temp_dir().join(format!("codecraft_sbx_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let res = run_shell_command(&dir, "echo sandbox_ok", false).expect("run_shell_command");
        let stdout = String::from_utf8_lossy(&res.output.stdout);
        assert!(res.output.status.success());
        assert!(stdout.contains("sandbox_ok"));

        if res.backend == SandboxBackend::Bubblewrap {
            let ro_try = run_shell_command(&dir, "touch /etc/codecraft_should_fail", false)
                .expect("ro check");
            assert!(!ro_try.output.status.success());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn builds_macos_seatbelt_and_windows_env_profiles() {
        let profile = build_seatbelt_profile(Path::new("/Users/dev/project"), false, true);
        assert!(profile.contains("(deny file-write*)"));
        assert!(profile.contains("(subpath \"/Users/dev/project\")"));
        assert!(profile.contains("(deny network*)"));

        let env = windows_sanitized_env(false);
        assert!(env.iter().any(|(k, v)| k == "__PSLockdownPolicy" && v == "4"));
        assert!(env.iter().any(|(k, v)| k == "HTTP_PROXY" && v == "http://127.0.0.1:0"));
        assert!(!env.iter().any(|(k, _)| k == "OPENAI_API_KEY"));
    }
}
