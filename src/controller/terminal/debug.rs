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
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();
    terminal_run_active_file(m);
    m.status_message = format!(
        "{} ({} {})",
        m.strings.tr("Run started", "Ausführung gestartet"),
        bp_count,
        m.strings.tr("breakpoints", "Haltepunkte")
    );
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

