use crate::commands::Command;
use crate::model::CodeCraftModel;
use eframe::egui;
use std::path::PathBuf;

use crate::controller::*;
use crate::controller::editor_ops::{
    active_editor_id, active_group_tab_indices,
    char_to_byte_idx, get_editor_char_range, line_bounds_for_range,
};

use super::*;

pub fn terminal_run_build_task(m: &mut CodeCraftModel) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cmd = if ws.join("Cargo.toml").exists() {
        "cargo build"
    } else if ws.join("package.json").exists() {
        "npm run build"
    } else if ws.join("Makefile").exists() {
        "make"
    } else if ws.join("pyproject.toml").exists() {
        "python3 -m build"
    } else {
        "echo 'No standard build file found (Cargo.toml, package.json, Makefile)'"
    };
    m.build_diagnostics.start_build(ws, cmd.to_string());
    m.status_message = format!("{} {}", m.strings.tr("Build task:", "Buildaufgabe:"), cmd);
}

pub fn terminal_run_task(m: &mut CodeCraftModel) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cmd = if ws.join("Cargo.toml").exists() {
        "cargo check"
    } else if ws.join("package.json").exists() {
        "npm test"
    } else if ws.join("pytest.ini").exists() || ws.join("pyproject.toml").exists() {
        "pytest"
    } else {
        "ls -la"
    };
    m.build_diagnostics.start_build(ws, cmd.to_string());
    m.status_message = format!("{} {}", m.strings.tr("Task:", "Aufgabe:"), cmd);
}

pub fn terminal_run_active_file(m: &mut CodeCraftModel) {
    let active_path = active_group_tab_indices(m)
        .and_then(|(_, t_idx)| m.tabs.get(t_idx))
        .and_then(|t| t.path.clone());
    let Some(path) = active_path else {
        m.status_message = m.strings.tr("Save the active file before running.", "Aktive Datei vor dem Ausführen speichern.").to_string();
        return;
    };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let p_str = path.display().to_string();
    let py = crate::platform::python_executable();
    let run_bin = std::env::temp_dir()
        .join(if cfg!(target_os = "windows") {
            "codecraft_run.exe"
        } else {
            "codecraft_run"
        })
        .display()
        .to_string();
    let cmd = match ext {
        "rs" => "cargo run".to_string(),
        "py" => format!("{} \"{}\"", py, p_str),
        "js" => format!("node \"{}\"", p_str),
        "ts" => format!("npx ts-node \"{}\"", p_str),
        "sh" => format!("bash \"{}\"", p_str),
        "go" => format!("go run \"{}\"", p_str),
        "c" => format!("cc \"{}\" -o \"{}\" && \"{}\"", p_str, run_bin, run_bin),
        "cpp" | "cc" => format!("c++ \"{}\" -o \"{}\" && \"{}\"", p_str, run_bin, run_bin),
        _ => format!("echo No runner configured for .{}", ext),
    };
    send_to_terminal(m, &cmd);
    m.status_message = format!("{} {}", m.strings.tr("Running:", "Ausführen:"), path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
}

pub fn terminal_run_selected_text(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let snippet = if sb != eb {
        text[sb..eb].trim().to_string()
    } else {
        let (ls, le) = line_bounds_for_range(&text, sb, eb);
        text[ls..le].trim().to_string()
    };
    if snippet.is_empty() {
        m.status_message = m.strings.tr("No text selected to run.", "Kein Text zum Ausführen markiert.").to_string();
        return;
    }
    send_to_terminal(m, &snippet);
}

pub fn terminal_open_or_create_tasks_json(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let vscode_dir = ws.join(".vscode");
    let tasks_file = vscode_dir.join("tasks.json");
    if !tasks_file.exists() {
        let _ = std::fs::create_dir_all(&vscode_dir);
        let template = r#"{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "build",
      "type": "shell",
      "command": "cargo build",
      "group": {
        "kind": "build",
        "isDefault": true
      }
    }
  ]
}
"#;
        let _ = std::fs::write(&tasks_file, template);
        refresh_explorer(m);
    }
    execute_command(
        m,
        Command::OpenFile {
            path: tasks_file.to_string_lossy().to_string(),
        },
        ctx,
    );
}


pub fn terminal_run_selection(m: &mut CodeCraftModel, ctx: &egui::Context) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    if let Some(sel) = m.active_pty_mut().selected_text() {
        m.last_terminal_command = sel.clone();
        m.active_pty_mut().send_bytes(sel.as_bytes());
        m.active_pty_mut().send_bytes(b"\r");
        return;
    }
    let first_line = m
        .tabs
        .get(m.active_tab)
        .and_then(|tab| tab.content.lines().map(str::trim).find(|l| !l.is_empty()))
        .map(str::to_string);
    if let Some(line) = first_line {
        m.last_terminal_command = line.clone();
        m.active_pty_mut().send_line(&line);
        return;
    }
    let _ = ctx;
    m.status_message = m.strings.tr("No selected text to run.", "Kein ausgewählter Text zum Ausführen.").to_string();
}

