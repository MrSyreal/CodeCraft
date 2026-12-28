use super::*;
use std::path::Path;

#[test]
fn start_with_invalid_shell_and_cwd_falls_back_without_retry_loop() {
    let mut pty = PtyTerminal::default();
    pty.start_with_shell(
        Some(Path::new("/nonexistent_codecraft_cwd_xyz")),
        Some("/nonexistent_codecraft_shell_xyz"),
    );
    assert!(
        pty.running || pty.exited,
        "PTY darf nach start_with_shell nicht im Zustand (!running && !exited) hängen"
    );
    if pty.running {
        pty.send_line("exit");
    }
}

#[test]
fn pipe_fallback_executes_echo_and_reads_output() {
    let mut pty = PtyTerminal::default();
    let candidates = if cfg!(target_os = "windows") {
        vec!["cmd.exe".to_string()]
    } else {
        PtyTerminal::shell_candidates(None)
    };
    assert!(
        pty.start_pipe_fallback(None, &candidates, "unit-test"),
        "Pipe-Shell-Fallback sollte eine lokale Shell starten können"
    );
    assert!(pty.running && pty.pipe_mode);
    pty.send_line("echo codecraft_pipe_ok");
    pty.send_line("exit");

    let mut found = false;
    for _ in 0..200 {
        pty.poll();
        if pty.lines.iter().any(|row| {
            let s: String = row.iter().map(|c| c.ch).collect();
            s.contains("codecraft_pipe_ok")
        }) {
            found = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    assert!(found, "Pipe-Shell-Fallback sollte echo-Ausgabe liefern");
}
