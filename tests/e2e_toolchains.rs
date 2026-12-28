use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

fn command_available(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

#[test]
fn e2e_bwrap_sandbox_smoke() {
    if !command_available("bwrap") {
        eprintln!("SKIP: bwrap not installed");
        return;
    }
    let out = Command::new("bwrap")
        .args([
            "--ro-bind", "/", "/",
            "--dev", "/dev",
            "--proc", "/proc",
            "--unshare-net",
            "--",
            "sh", "-c", "echo sandbox_ok",
        ])
        .output()
        .expect("failed to execute bwrap");
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        if stderr.contains("Operation not permitted") || stderr.contains("uid") {
            eprintln!("SKIP: bwrap user namespaces restricted in this environment: {}", stderr.trim());
            return;
        }
        panic!("bwrap failed: {}", stderr);
    }
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "sandbox_ok");
    eprintln!("PASS: bwrap sandbox (--ro-bind + --unshare-net)");
}

#[test]
fn e2e_rust_analyzer_initialize_handshake() {
    if !command_available("rust-analyzer") {
        eprintln!("SKIP: rust-analyzer not installed");
        return;
    }
    let ver_ok = Command::new("rust-analyzer")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|st| st.success())
        .unwrap_or(false);
    if !ver_ok {
        eprintln!("SKIP: rust-analyzer shim present, but toolchain component not installed (run: rustup component add rust-analyzer)");
        return;
    }
    let mut child = Command::new("rust-analyzer")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn rust-analyzer");

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();

    let init = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "processId": std::process::id(),
            "rootUri": serde_json::Value::Null,
            "capabilities": {}
        }
    })
    .to_string();
    let frame = format!("Content-Length: {}\r\n\r\n{}", init.len(), init);
    stdin.write_all(frame.as_bytes()).unwrap();
    stdin.flush().unwrap();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut content_len = 0usize;
            loop {
                let mut line = String::new();
                if reader.read_line(&mut line).unwrap_or(0) == 0 {
                    return;
                }
                let t = line.trim();
                if t.is_empty() {
                    break;
                }
                if let Some(v) = t.strip_prefix("Content-Length:") {
                    content_len = v.trim().parse().unwrap_or(0);
                }
            }
            if content_len == 0 {
                continue;
            }
            let mut buf = vec![0u8; content_len];
            if reader.read_exact(&mut buf).is_err() {
                return;
            }
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&buf) {
                if val.get("id").and_then(|v| v.as_u64()) == Some(1) {
                    let _ = tx.send(val);
                    return;
                }
            }
        }
    });

    let resp = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("rust-analyzer initialize response timed out");
    let _ = child.kill();
    let _ = child.wait();

    assert!(resp.pointer("/result/capabilities").is_some(), "missing capabilities in response");
    eprintln!("PASS: rust-analyzer stdio initialize handshake");
}

#[test]
fn e2e_dap_adapter_binaries_smoke() {
    let candidates: &[(&str, &[&str])] = &[
        ("codelldb", &["--version"]),
        ("gdb", &["--version"]),
        ("lldb", &["--version"]),
        ("dlv", &["version"]),
        ("python3", &["-m", "debugpy", "--version"]),
    ];
    let mut found = 0usize;
    for &(bin, args) in candidates {
        if !command_available(bin) {
            continue;
        }
        if let Ok(out) = Command::new(bin).args(args).output() {
            if out.status.success() {
                found += 1;
                eprintln!("PASS: DAP tool '{}' reachable", bin);
            }
        }
    }
    if found == 0 {
        eprintln!("SKIP: no local DAP adapter binaries found");
    }
}

#[test]
fn e2e_remote_ssh_opt_in() {
    let Ok(host) = std::env::var("CODECRAFT_E2E_SSH_HOST") else {
        eprintln!("SKIP: set CODECRAFT_E2E_SSH_HOST to run live SSH LSP check");
        return;
    };
    let out = Command::new("ssh")
        .args(["-o", "BatchMode=yes", "-o", "ConnectTimeout=5", &host, "echo ssh_ok"])
        .output()
        .expect("failed to execute ssh");
    assert!(
        out.status.success(),
        "SSH check failed for {}: {}",
        host,
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "ssh_ok");
    eprintln!("PASS: SSH host '{}' reachable", host);
}
