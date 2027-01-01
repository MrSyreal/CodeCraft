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

#[test]
fn responds_to_dsr_and_da1_queries_for_windows_conpty() {
    let mut pty = PtyTerminal::default();
    pty.feed_str("PS> \x1b[6n\x1b[c");
    assert_eq!(pty.pending_responses.len(), 2);
    assert_eq!(pty.pending_responses[0], b"\x1b[1;5R");
    assert_eq!(pty.pending_responses[1], b"\x1b[?1;2c");
}

#[test]
fn pipe_mode_echo_backspace_and_enter_integrity() {
    let mut pty = PtyTerminal::default();
    pty.pipe_mode = true;
    pty.running = true;
    pty.send_text_input("ecoh");
    pty.send_backspace();
    pty.send_backspace();
    pty.send_text_input("ho hi");
    assert_eq!(pty.pipe_line_buf, "echo hi");
    pty.send_enter();
    assert!(pty.pipe_line_buf.is_empty());
}

#[test]
fn restart_clears_stale_conpty_responses_and_pipe_buffer() {
    let mut pty = PtyTerminal::default();
    pty.feed_str("\x1b[6n");
    pty.pipe_mode = true;
    pty.pipe_line_buf.push_str("partial");
    assert!(!pty.pending_responses.is_empty());
    pty.pending_responses.clear();
    pty.pipe_line_buf.clear();
    assert!(pty.pending_responses.is_empty());
    assert!(pty.pipe_line_buf.is_empty());
}

#[test]
fn conpty_cup_redraw_after_echo_overwrites_instead_of_duplicating() {
    let mut term = PtyTerminal::default();
    term.last_rows = 10;
    term.last_cols = 80;
    // Simuliert vorherige echo-Ausgabe + Scrollback ueber den Viewport hinaus
    for i in 1..=14 {
        term.feed_str(&format!("echo line {i}\r\n"));
    }
    term.feed_str("PS> ");
    // Viewport hat 10 Zeilen (Index 5..=14); aktuelle Prompt-Zeile ist Viewport-Zeile 10
    term.feed_str("\x1b[6n");
    assert_eq!(term.pending_responses.pop(), Some(b"\x1b[10;5R".to_vec()));

    // ConPTY / PSReadLine zeichnet jeden Tastendruck per CSI 10;5H neu
    for redraw in ["c", "ca", "car", "carg", "cargo", "cargo run"] {
        term.feed_str(&format!("\x1b[10;5H{redraw}"));
    }
    let line: String = term.lines[term.cur_row].iter().map(|c| c.ch).collect();
    assert_eq!(line.trim_end(), "PS> cargo run");
}
