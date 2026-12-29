use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::{SimResult, SimStage};

pub struct ToolchainSpec {
    pub file_name: &'static str,
    pub binary: &'static str,
    pub shell_cmd: &'static str,
    pub install_hint: &'static str,
}

pub fn lookup_toolchain(lang: &str) -> Option<ToolchainSpec> {
    match lang {
        "python" | "py" => Some(ToolchainSpec {
            file_name: "main.py",
            binary: "python3",
            shell_cmd: "python3 main.py",
            install_hint: "sudo apt install python3",
        }),
        "rust" | "rs" => Some(ToolchainSpec {
            file_name: "main.rs",
            binary: "rustc",
            shell_cmd: "rustc -O main.rs -o main_bin && ./main_bin",
            install_hint: "curl --proto '=https' --tlsv1.2 -sSf [https://sh.rustup.rs](https://sh.rustup.rs) | sh",
        }),
        "javascript" | "js" | "mjs" | "cjs" => Some(ToolchainSpec {
            file_name: "main.mjs",
            binary: "node",
            shell_cmd: "node main.mjs",
            install_hint: "sudo apt install nodejs",
        }),
        "typescript" | "ts" => Some(ToolchainSpec {
            file_name: "main.ts",
            binary: "tsx",
            shell_cmd: "tsx main.ts",
            install_hint: "npm install -g tsx",
        }),
        "c" => Some(ToolchainSpec {
            file_name: "main.c",
            binary: "gcc",
            shell_cmd: "gcc -O2 main.c -o main_bin -lm && ./main_bin",
            install_hint: "sudo apt install build-essential",
        }),
        "cpp" | "cc" | "cxx" | "c++" => Some(ToolchainSpec {
            file_name: "main.cpp",
            binary: "g++",
            shell_cmd: "g++ -std=c++20 -O2 main.cpp -o main_bin && ./main_bin",
            install_hint: "sudo apt install g++",
        }),
        "go" => Some(ToolchainSpec {
            file_name: "main.go",
            binary: "go",
            shell_cmd: "go run main.go",
            install_hint: "sudo apt install golang-go",
        }),
        "java" => Some(ToolchainSpec {
            file_name: "Main.java",
            binary: "java",
            shell_cmd: "java Main.java",
            install_hint: "sudo apt install default-jdk",
        }),
        "bash" | "sh" | "shell" => Some(ToolchainSpec {
            file_name: "main.sh",
            binary: "bash",
            shell_cmd: "bash main.sh",
            install_hint: "sudo apt install bash",
        }),
        "php" => Some(ToolchainSpec {
            file_name: "main.php",
            binary: "php",
            shell_cmd: "php main.php",
            install_hint: "sudo apt install php-cli",
        }),
        "ruby" | "rb" => Some(ToolchainSpec {
            file_name: "main.rb",
            binary: "ruby",
            shell_cmd: "ruby main.rb",
            install_hint: "sudo apt install ruby",
        }),
        "lua" => Some(ToolchainSpec {
            file_name: "main.lua",
            binary: "lua",
            shell_cmd: "lua main.lua",
            install_hint: "sudo apt install lua5.4",
        }),
        "perl" | "pl" => Some(ToolchainSpec {
            file_name: "main.pl",
            binary: "perl",
            shell_cmd: "perl main.pl",
            install_hint: "sudo apt install perl",
        }),
        "zig" => Some(ToolchainSpec {
            file_name: "main.zig",
            binary: "zig",
            shell_cmd: "zig run main.zig",
            install_hint: "[https://ziglang.org/download/](https://ziglang.org/download/)",
        }),
        "sql" => Some(ToolchainSpec {
            file_name: "main.sql",
            binary: "sqlite3",
            shell_cmd: "sqlite3 :memory: < main.sql",
            install_hint: "sudo apt install sqlite3",
        }),
        "powershell" | "ps1" => Some(ToolchainSpec {
            file_name: "main.ps1",
            binary: if cfg!(target_os = "windows") { "powershell.exe" } else { "pwsh" },
            shell_cmd: if cfg!(target_os = "windows") {
                "powershell.exe -NoLogo -NoProfile -File main.ps1"
            } else {
                "pwsh -NoLogo -NoProfile -File main.ps1"
            },
            install_hint: "[https://learn.microsoft.com/powershell/](https://learn.microsoft.com/powershell/)",
        }),
        _ => None,
    }
}

pub fn binary_exists(bin: &str) -> bool {
    let probe = if cfg!(target_os = "windows") { "where" } else { "which" };
    Command::new(probe)
        .arg(bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn make_temp_sim_dir() -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("codecraft-sim-{}-{}", std::process::id(), nanos));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Temp-Ordner fehlgeschlagen: {}", e))?;
    Ok(dir)
}

fn build_sandbox_command(dir: &Path, shell_cmd: &str) -> (Command, bool) {
    let use_bwrap = cfg!(target_os = "linux")
        && crate::ui::settings::live::sandbox_bwrap_enabled()
        && crate::sandbox::bwrap_available();

    if use_bwrap {
        let mut c = Command::new("bwrap");
        c.args(["--die-with-parent", "--new-session", "--unshare-pid"]);
        if crate::ui::settings::live::sandbox_unshare_net() {
            c.arg("--unshare-net");
        }
        if crate::ui::settings::live::sandbox_readonly_mounts() {
            for ro in ["/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc"] {
                if Path::new(ro).exists() {
                    c.args(["--ro-bind", ro, ro]);
                }
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            let hp = Path::new(&home);
            for tool_dir in [".cargo", ".rustup"] {
                let full = hp.join(tool_dir);
                if full.exists() {
                    let s = full.to_string_lossy().to_string();
                    c.args(["--ro-bind", &s, &s]);
                }
            }
        }
        let ds = dir.to_string_lossy().to_string();
        c.args(["--proc", "/proc", "--dev", "/dev", "--tmpfs", "/tmp"]);
        c.args(["--bind", &ds, &ds, "--chdir", &ds]);
        c.args(["/bin/sh", "-c", shell_cmd]);
        (c, true)
    } else if cfg!(target_os = "windows") {
        let mut c = Command::new("cmd.exe");
        c.args(["/C", shell_cmd]).current_dir(dir);
        (c, false)
    } else {
        let mut c = Command::new("/bin/sh");
        c.args(["-c", shell_cmd]).current_dir(dir);
        (c, false)
    }
}

pub fn run_sandbox_simulation(
    lang: &str,
    spec: &ToolchainSpec,
    code: &str,
    stdin_data: &str,
    timeout_secs: u64,
) -> SimResult {
    let t0 = Instant::now();
    let dir = match make_temp_sim_dir() {
        Ok(d) => d,
        Err(e) => {
            return SimResult {
                stage: SimStage::Sandbox,
                language: lang.to_string(),
                runner_label: spec.binary.to_string(),
                exit_code: Some(-1),
                duration_ms: 0,
                stdout: String::new(),
                stderr: e,
                install_hint: None,
                ai_prompt: None,
            };
        }
    };

    let src_path = dir.join(spec.file_name);
    if let Err(e) = std::fs::write(&src_path, code) {
        let _ = std::fs::remove_dir_all(&dir);
        return SimResult {
            stage: SimStage::Sandbox,
            language: lang.to_string(),
            runner_label: spec.binary.to_string(),
            exit_code: Some(-1),
            duration_ms: 0,
            stdout: String::new(),
            stderr: format!("Datei konnte nicht geschrieben werden: {}", e),
            install_hint: None,
            ai_prompt: None,
        };
    }

    let (mut cmd, is_bwrap) = build_sandbox_command(&dir, spec.shell_cmd);
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let runner_label = if is_bwrap {
        format!("bwrap-Sandbox ({})", spec.binary)
    } else {
        format!("Isolierter Temp-Runner ({})", spec.binary)
    };

    let mut child = match cmd.spawn() {
        Ok(ch) => ch,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            return SimResult {
                stage: SimStage::Sandbox,
                language: lang.to_string(),
                runner_label,
                exit_code: Some(-1),
                duration_ms: t0.elapsed().as_millis() as u64,
                stdout: String::new(),
                stderr: format!("Start fehlgeschlagen: {}", e),
                install_hint: Some(spec.install_hint.to_string()),
                ai_prompt: None,
            };
        }
    };

    if let Some(mut stdin_pipe) = child.stdin.take() {
        if !stdin_data.is_empty() {
            let _ = stdin_pipe.write_all(stdin_data.as_bytes());
        }
    }

    let limit = Duration::from_secs(timeout_secs.clamp(1, 30));
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if t0.elapsed() >= limit {
                    timed_out = true;
                    let _ = child.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(_) => break,
        }
    }

    let out = child.wait_with_output();
    let _ = std::fs::remove_dir_all(&dir);
    let duration_ms = t0.elapsed().as_millis() as u64;

    match out {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout).to_string();
            let mut stderr = String::from_utf8_lossy(&o.stderr).to_string();
            if timed_out {
                if !stderr.is_empty() {
                    stderr.push('\n');
                }
                stderr.push_str(&format!("⏱ Timeout nach {} s — Simulation abgebrochen.", limit.as_secs()));
            }
            SimResult {
                stage: SimStage::Sandbox,
                language: lang.to_string(),
                runner_label,
                exit_code: if timed_out { Some(124) } else { o.status.code() },
                duration_ms,
                stdout,
                stderr,
                install_hint: None,
                ai_prompt: None,
            }
        }
        Err(e) => SimResult {
            stage: SimStage::Sandbox,
            language: lang.to_string(),
            runner_label,
            exit_code: Some(-1),
            duration_ms,
            stdout: String::new(),
            stderr: format!("Ausgabe-Fehler: {}", e),
            install_hint: None,
            ai_prompt: None,
        },
    }
}
