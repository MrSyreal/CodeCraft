pub mod trust;

use std::path::Path;
use std::process::{Command, Output};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxBackend {
    Bubblewrap,
    HostFallback,
}

impl SandboxBackend {
    pub fn label(self) -> &'static str {
        match self {
            SandboxBackend::Bubblewrap => "bwrap",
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

pub fn active_backend() -> SandboxBackend {
    if crate::ui::settings::live::sandbox_bwrap_enabled() && bwrap_available() {
        SandboxBackend::Bubblewrap
    } else {
        SandboxBackend::HostFallback
    }
}

/// Führt einen Shell-Befehl im Workspace aus. Unter Linux mit installiertem `bwrap`
/// läuft der Befehl mit Read-Only-Systempfaden, eigenem PID-/Netzwerk-Namespace
/// (`--unshare-net` sofern `!allow_network`) und Schreibzugriff nur auf `workspace` + `/tmp`.
pub fn run_shell_command(
    workspace: &Path,
    cmd: &str,
    allow_network: bool,
) -> Result<SandboxedOutput, String> {
    let ws = std::fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());

    if crate::ui::settings::live::sandbox_bwrap_enabled() && bwrap_available() {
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

        match c.output() {
            Ok(output) => {
                return Ok(SandboxedOutput {
                    backend: SandboxBackend::Bubblewrap,
                    output,
                });
            }
            Err(_) => {
                // Fallback falls User-Namespaces im Kernel/Container deaktiviert sind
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
            // Host-Systempfad muss read-only sein
            let ro_try = run_shell_command(&dir, "touch /etc/codecraft_should_fail", false)
                .expect("ro check");
            assert!(!ro_try.output.status.success());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
