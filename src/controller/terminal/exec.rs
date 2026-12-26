use crate::model::CodeCraftModel;
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;



/// Führt einen Shell-Befehl im Workspace aus und schreibt die Ausgabe ins Terminal-Panel.
pub fn run_terminal_command(m: &mut CodeCraftModel, cmd: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    match std::process::Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(&ws)
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            for line in stdout.lines() {
                m.terminal_lines.push(line.to_string());
            }
            for line in stderr.lines() {
                m.terminal_lines.push(format!("[stderr] {}", line));
            }
            m.terminal_lines.push(format!("[Beendet mit Code {:?}]", out.status.code()));
        }
        Err(e) => {
            m.terminal_lines.push(format!("[FEHLER beim Ausführen]: {}", e));
        }
    }
}


pub fn start_terminal_command_async(m: &mut CodeCraftModel, cmd: &str) {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    m.terminal_lines.push(format!("$ {}", cmd));

    let cmd_str = cmd.to_string();
    let (tx, rx) = channel();
    m.term_rx = Some(rx);

    thread::spawn(move || {
        match Command::new("sh")
            .arg("-c")
            .arg(&cmd_str)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                if let Some(stdout) = child.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = tx.send(line);
                    }
                }
                if let Some(stderr) = child.stderr.take() {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().map_while(Result::ok) {
                        let _ = tx.send(line);
                    }
                }
                match child.wait() {
                    Ok(status) => {
                        let _ = tx.send(format!("[Fertig: {}]", status));
                    }
                    Err(e) => {
                        let _ = tx.send(format!("[Fehler beim Warten: {}]", e));
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(format!("[Startfehler: {}]", e));
            }
        }
    });
}

pub fn poll_terminal(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let mut disconnected = false;
    if let Some(rx) = &m.term_rx {
        loop {
            match rx.try_recv() {
                Ok(line) => {
                    m.terminal_lines.push(line);
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
    }
    if disconnected {
        m.term_rx = None;
    }
}


