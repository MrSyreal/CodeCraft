use crate::commands::Command;
use crate::editor::EditorTab;
use crate::model::{CodeCraftModel, SidebarMode};
use eframe::egui;
use std::path::PathBuf;
use walkdir::WalkDir;

use super::*;

pub fn refresh_explorer(m: &mut CodeCraftModel) {
    if let Some(ws) = m.workspace_root.clone() {
        m.explorer_files = WalkDir::new(&ws)
            .max_depth(4)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .take(500)
            .collect();
    }
}

pub fn create_file_in_ws(m: &mut CodeCraftModel, rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let full = ws.join(rel.trim());
    if let Some(parent) = full.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::write(&full, "").is_ok() {
        m.workspace_root = Some(ws);
        refresh_explorer(m);
            sync_terminals_to_workspace(m);
        if let Ok(tab) = EditorTab::from_file(full.clone()) {
            m.tabs.push(tab);
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        m.status_message = format!("Datei erstellt: {}", rel);
    }
}

pub fn create_folder_in_ws(m: &mut CodeCraftModel, rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let full = ws.join(rel.trim());
    if std::fs::create_dir_all(&full).is_ok() {
        m.workspace_root = Some(ws);
        refresh_explorer(m);
        m.status_message = format!("Ordner erstellt: {}", rel);
    }
}

pub fn delete_path(m: &mut CodeCraftModel, target: &PathBuf) {
    let ok = if target.is_dir() {
        std::fs::remove_dir_all(target).is_ok()
    } else {
        std::fs::remove_file(target).is_ok()
    };
    if ok {
        m.tabs.retain(|t| t.path.as_ref() != Some(target));
        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        refresh_explorer(m);
        m.status_message = format!("Gelöscht: {}", target.display());
    }
}

pub fn rename_or_move_path(m: &mut CodeCraftModel, target: &PathBuf, new_rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let dest = ws.join(new_rel.trim());
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::rename(target, &dest).is_ok() {
        for t in &mut m.tabs {
            if t.path.as_ref() == Some(target) {
                t.path = Some(dest.clone());
                t.title = dest
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t.title.clone());
            }
        }
        refresh_explorer(m);
        m.status_message = format!("Verschoben/Umbenannt -> {}", new_rel);
    }
}


pub fn open_in_system_browser(path: &std::path::Path) {
    let raw = path.to_string_lossy();
    if raw.starts_with("http://") || raw.starts_with("https://") || raw.starts_with("file://") {
        let _ = crate::platform::open_external(raw.as_ref());
        return;
    }
    if path.is_file() {
        let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let url = format!("file://{}", abs.to_string_lossy());
        let _ = crate::platform::open_external(&url);
        return;
    }
    let _ = crate::platform::open_external(path);
}


/// Öffnet eine der CodeCraft-Dokumentationen direkt im Editor
pub fn open_doc_file(m: &mut CodeCraftModel, filename: &str) {
    let base = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let mut path = base.join(filename);
    if !path.exists() {
        if let Some(home) = std::env::var_os("HOME") {
            let fallback = PathBuf::from(home).join("codecraft").join(filename);
            if fallback.exists() {
                path = fallback;
            }
        }
    }
    if let Ok(content) = std::fs::read_to_string(&path) {
        m.status_message = format!("Doku geöffnet: {}", filename);
        if let Some(idx) = m.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
            m.active_tab = idx;
            m.welcome_active = false;
        } else {
            m.tabs.push(EditorTab {
                title: filename.to_string(),
                path: Some(path),
                rope: ropey::Rope::from_str(&content),
                content,
                dirty: false,
            });
            m.active_tab = m.tabs.len().saturating_sub(1);
            m.welcome_active = false;
        }
    } else {
        m.status_message = format!("Doku nicht gefunden: {}", filename);
    }
}

pub fn open_folder_path(m: &mut CodeCraftModel, folder: PathBuf) {
    m.explorer_files = WalkDir::new(&folder)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .take(500)
        .collect();
    m.status_message = format!("{} {}", m.strings.tr("Folder:", "Ordner:"), folder.display());
    m.workspace_root = Some(folder);
    m.show_left_sidebar = true;
    m.sidebar_mode = SidebarMode::Explorer;
}

pub fn new_file_with_dialog(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let mut dialog = rfd::FileDialog::new();
    if let Some(ws) = &m.workspace_root {
        dialog = dialog.set_directory(ws);
    }
    if let Some(dest) = dialog.save_file() {
        if !dest.exists() {
            let _ = std::fs::write(&dest, "");
        }
        execute_command(
            m,
            Command::OpenFile {
                path: dest.to_string_lossy().to_string(),
            },
            ctx,
        );
        refresh_explorer(m);
    }
}

pub fn add_folder_to_workspace(m: &mut CodeCraftModel) {
    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
        if m.workspace_root.is_none() {
            open_folder_path(m, folder);
            return;
        }
        let mut added = 0usize;
        for entry in WalkDir::new(&folder)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .take(500)
        {
            let p = entry.into_path();
            if !m.explorer_files.contains(&p) {
                m.explorer_files.push(p);
                added += 1;
            }
        }
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Explorer;
        m.status_message = format!(
            "{} {} (+{})",
            m.strings.tr("Added folder:", "Ordner hinzugefügt:"),
            folder.display(),
            added
        );
    }
}

pub fn save_active_tab_as(m: &mut CodeCraftModel) {
    let idx = m.groups
        .get(m.active_group)
        .and_then(|g| g.tabs.get(g.active_tab).copied())
        .unwrap_or(m.active_tab);
    if let Some(tab) = m.tabs.get_mut(idx) {
        let mut dialog = rfd::FileDialog::new().set_file_name(&tab.title);
        if let Some(ws) = &m.workspace_root {
            dialog = dialog.set_directory(ws);
        }
        if let Some(dest) = dialog.save_file() {
            tab.title = dest
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "saved".into());
            tab.path = Some(dest);
            if tab.save().is_ok() {
                m.status_message = format!("{} {}", m.strings.tr("Saved as:", "Gespeichert unter:"), tab.title);
            }
        }
    }
}

pub fn save_all_tabs(m: &mut CodeCraftModel) {
    let mut saved = 0usize;
    for tab in &mut m.tabs {
        if tab.path.is_some() && tab.save().is_ok() {
            saved += 1;
        }
    }
    m.status_message = format!(
        "{} ({})",
        m.strings.tr("Saved all open files", "Alle offenen Dateien gespeichert"),
        saved
    );
}

pub fn revert_active_file(m: &mut CodeCraftModel) {
    let idx = m.groups
        .get(m.active_group)
        .and_then(|g| g.tabs.get(g.active_tab).copied())
        .unwrap_or(m.active_tab);
    let path_opt = m.tabs.get(idx).and_then(|t| t.path.clone());
    if let Some(path) = path_opt {
        match EditorTab::from_file(path.clone()) {
            Ok(fresh) => {
                if let Some(slot) = m.tabs.get_mut(idx) {
                    *slot = fresh;
                }
                m.status_message = format!(
                    "{} {}",
                    m.strings.tr("Reverted:", "Wiederhergestellt:"),
                    path.display()
                );
            }
            Err(e) => {
                m.status_message = format!("{} {}", m.strings.tr("Revert failed:", "Wiederherstellen fehlgeschlagen:"), e);
            }
        }
    } else {
        m.status_message = m.strings.tr("File is not saved on disk yet.", "Datei wurde noch nicht gespeichert.").to_string();
    }
}

pub fn spawn_new_window(m: &mut CodeCraftModel, profile: Option<&str>) {
    match std::env::current_exe() {
        Ok(exe) => {
            let mut cmd = std::process::Command::new(exe);
            if let Some(prof) = profile {
                cmd.env("CODECRAFT_PROFILE", prof);
            }
            match cmd.spawn() {
                Ok(_) => {
                    m.status_message = m.strings.tr("Opened new window.", "Neues Fenster geöffnet.").to_string();
                }
                Err(e) => {
                    m.status_message = format!("{} {}", m.strings.tr("Could not open window:", "Fenster konnte nicht geöffnet werden:"), e);
                }
            }
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Executable error:", "Startfehler:"), e);
        }
    }
}

pub fn save_workspace_as(m: &mut CodeCraftModel) {
    let Some(ws) = m.workspace_root.clone() else {
        m.status_message = m.strings.tr("No open workspace to save.", "Kein geöffneter Arbeitsbereich zum Speichern.").to_string();
        return;
    };
    let default_name = ws
        .file_name()
        .map(|n| format!("{}.code-workspace", n.to_string_lossy()))
        .unwrap_or_else(|| "codecraft.code-workspace".to_string());
    if let Some(dest) = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter("Workspace", &["code-workspace"])
        .save_file()
    {
        let doc = serde_json::json!({
            "folders": [{ "path": ws.to_string_lossy() }],
            "settings": { "autoSave": m.auto_save }
        });
        if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
            if std::fs::write(&dest, pretty).is_ok() {
                m.status_message = format!(
                    "{} {}",
                    m.strings.tr("Workspace saved:", "Arbeitsbereich gespeichert:"),
                    dest.display()
                );
            }
        }
    }
}

pub fn open_workspace_from_file(m: &mut CodeCraftModel) {
    if let Some(file) = rfd::FileDialog::new()
        .add_filter("Workspace", &["code-workspace", "json"])
        .pick_file()
    {
        if let Ok(raw) = std::fs::read_to_string(&file) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(path_str) = val
                    .get("folders")
                    .and_then(|f| f.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|entry| entry.get("path"))
                    .and_then(|p| p.as_str())
                {
                    let mut target = PathBuf::from(path_str);
                    if target.is_relative() {
                        if let Some(parent) = file.parent() {
                            target = parent.join(target);
                        }
                    }
                    if target.exists() {
                        open_folder_path(m, target);
                        return;
                    }
                }
            }
        }
        m.status_message = m.strings.tr("Invalid workspace file.", "Ungültige Arbeitsbereichsdatei.").to_string();
    }
}

pub fn duplicate_workspace(m: &mut CodeCraftModel) {
    match std::env::current_exe() {
        Ok(exe) => {
            let mut cmd = std::process::Command::new(exe);
            if let Some(ws) = &m.workspace_root {
                cmd.current_dir(ws);
            }
            let _ = cmd.spawn();
            m.status_message = m.strings.tr("Workspace duplicated in new window.", "Arbeitsbereich in neuem Fenster dupliziert.").to_string();
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Duplicate failed:", "Duplizieren fehlgeschlagen:"), e);
        }
    }
}

