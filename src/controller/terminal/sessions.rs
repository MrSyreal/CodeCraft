use crate::model::CodeCraftModel;



pub(super) fn ensure_terminal_ready(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    let ws = m.workspace_root.clone();
    m.active_pty_mut().start(ws.as_deref());
}

pub(super) fn send_to_terminal(m: &mut CodeCraftModel, cmd: &str) {
    ensure_terminal_ready(m);
    m.active_pty_mut().send_line(cmd);
    m.terminal_lines.push(format!("$ {}", cmd));
}

pub fn terminal_new(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    let idx = m.add_terminal_session();
    m.status_message = format!(
        "{} {}",
        m.strings.tr("New terminal:", "Neues Terminal:"),
        m.terminals[idx].title
    );
}

pub fn terminal_split(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    m.split_active_terminal();
    m.status_message = if m.split_terminal.is_some() {
        m.strings.tr("Terminal split enabled.", "Terminal geteilt.").to_string()
    } else {
        m.strings.tr("Terminal split closed.", "Terminal-Teilung beendet.").to_string()
    };
}


pub fn sync_terminals_to_workspace(m: &mut CodeCraftModel) {
    let Some(ws) = m.workspace_root.clone() else { return };
    let escaped = ws.display().to_string().replace('"', "\\\"");
    let cmd = format!("cd \"{}\"", escaped);
    for sess in &mut m.terminals {
        if sess.pty.running {
            sess.pty.send_line(&cmd);
        }
    }
}


pub fn terminal_cd_workspace(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    sync_terminals_to_workspace(m);
}

pub fn terminal_run_last_command(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    if m.last_terminal_command.is_empty() {
        m.active_pty_mut().send_bytes(b"\x12");
    } else {
        let cmd = m.last_terminal_command.clone();
        m.active_pty_mut().send_line(&cmd);
    }
}

pub fn terminal_open_new_window(m: &mut CodeCraftModel) {
    let cwd = m.workspace_root.clone();
    let exe = std::env::current_exe().unwrap_or_else(|_| "codecraft".into());
    let mut cmd = std::process::Command::new(exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let _ = cmd.spawn();
}
