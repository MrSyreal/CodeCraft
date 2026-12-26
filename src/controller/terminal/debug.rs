use crate::commands::Command;
use crate::model::{CodeCraftModel, SidebarMode};
use eframe::egui;
use std::path::PathBuf;

use crate::controller::*;
use crate::controller::editor_ops::{
    active_editor_id,
    char_to_byte_idx, get_editor_char_range,
};

use super::*;

pub fn run_open_or_create_launch_json(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let vscode_dir = ws.join(".vscode");
    let launch_file = vscode_dir.join("launch.json");
    if !launch_file.exists() {
        let _ = std::fs::create_dir_all(&vscode_dir);
        let template = r#"{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "CodeCraft Run",
      "type": "lldb",
      "request": "launch",
      "program": "${workspaceFolder}/target/debug/app",
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
"#;
        let _ = std::fs::write(&launch_file, template);
        refresh_explorer(m);
    }
    execute_command(
        m,
        Command::OpenFile {
            path: launch_file.to_string_lossy().to_string(),
        },
        ctx,
    );
}

pub fn run_start_debugging(m: &mut CodeCraftModel) {
    m.show_left_sidebar = true;
    m.sidebar_mode = SidebarMode::Debug;
    if m.dap.is_running() {
        m.dap.continue_exec();
        m.status_message = "DAP: Fortsetzen (F5)".into();
        return;
    }
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();
    if let Some(active_file) = m.tabs.get(m.active_tab).and_then(|t| t.path.clone()) {
        match m
            .dap
            .start(m.workspace_root.as_deref(), &active_file, &m.debug.breakpoints)
        {
            Ok(msg) => {
                m.debug.active = true;
                m.debug.engine = m.dap.adapter_name.clone();
                m.show_bottom_panel = true;
                m.bottom_tab = crate::model::BottomTab::DebugConsole;
                m.terminal_lines.push(format!("[DAP] {} ({} Haltepunkte)", msg, bp_count));
                m.status_message = msg;
                return;
            }
            Err(reason) => {
                m.terminal_lines.push(format!("[DAP Fallback] {}", reason));
            }
        }
    }
    terminal_run_active_file(m);
    m.status_message = format!(
        "{} ({} {})",
        m.strings.tr("Run started", "Ausführung gestartet"),
        bp_count,
        m.strings.tr("breakpoints", "Haltepunkte")
    );
}

pub fn debug_step_over(m: &mut CodeCraftModel) {
    if m.dap.is_running() {
        m.dap.step_over();
    } else {
        let c = m.debug.cmd_step_over().to_string();
        m.active_pty_mut().send_line(&c);
    }
}

pub fn debug_step_into(m: &mut CodeCraftModel) {
    if m.dap.is_running() {
        m.dap.step_into();
    } else {
        let c = m.debug.cmd_step_into().to_string();
        m.active_pty_mut().send_line(&c);
    }
}

pub fn debug_step_out(m: &mut CodeCraftModel) {
    if m.dap.is_running() {
        m.dap.step_out();
    } else {
        let c = m.debug.cmd_step_out().to_string();
        m.active_pty_mut().send_line(&c);
    }
}

pub fn debug_stop(m: &mut CodeCraftModel) {
    if m.dap.is_running() {
        m.dap.stop();
    } else {
        let c = m.debug.cmd_stop().to_string();
        m.active_pty_mut().send_line(&c);
    }
    m.debug.active = false;
    m.debug.current_line = None;
    m.status_message = "Debug-Sitzung gestoppt.".into();
}

pub fn debug_evaluate_watch(m: &mut CodeCraftModel, expr: &str) {
    let trimmed = expr.trim();
    if trimmed.is_empty() {
        return;
    }
    if !m.debug.watch_results.iter().any(|(k, _)| k == trimmed) {
        m.debug
            .watch_results
            .push((trimmed.to_string(), "(ausstehend)".into()));
    }
    if m.dap.is_running() {
        m.dap.evaluate_watch(trimmed);
    } else {
        m.active_pty_mut().send_line(&format!("p {}", trimmed));
    }
}

pub fn debug_toggle_breakpoint_at_cursor(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(path) = m.tabs[t_idx].path.clone() else {
        m.status_message = m.strings.tr("Save file to set breakpoints.", "Datei speichern, um Haltepunkte zu setzen.").to_string();
        return;
    };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let line_1 = text[..sb].matches('\n').count() + 1;
    m.debug.toggle_breakpoint(&path, line_1);
    let active = m.debug.has_breakpoint(&path, line_1);
    m.status_message = if active {
        format!("{} {}", m.strings.tr("Breakpoint set at line", "Haltepunkt gesetzt in Zeile"), line_1)
    } else {
        format!("{} {}", m.strings.tr("Breakpoint removed at line", "Haltepunkt entfernt in Zeile"), line_1)
    };
}

pub fn debug_disable_all_breakpoints(m: &mut CodeCraftModel) {
    if m.debug.breakpoints.is_empty() {
        return;
    }
    for (p, lines) in m.debug.breakpoints.drain() {
        m.disabled_breakpoints.entry(p).or_default().extend(lines);
    }
    m.status_message = m.strings.tr("All breakpoints disabled.", "Alle Haltepunkte deaktiviert.").to_string();
}

pub fn debug_enable_all_breakpoints(m: &mut CodeCraftModel) {
    if m.disabled_breakpoints.is_empty() {
        return;
    }
    for (p, lines) in m.disabled_breakpoints.drain() {
        m.debug.breakpoints.entry(p).or_default().extend(lines);
    }
    m.status_message = m.strings.tr("All breakpoints enabled.", "Alle Haltepunkte aktiviert.").to_string();
}

pub fn debug_remove_all_breakpoints(m: &mut CodeCraftModel) {
    m.debug.breakpoints.clear();
    m.disabled_breakpoints.clear();
    m.status_message = m.strings.tr("All breakpoints removed.", "Alle Haltepunkte entfernt.").to_string();
}

