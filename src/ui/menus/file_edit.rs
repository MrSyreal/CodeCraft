use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use super::widgets::*;

pub(super) fn render_menu_file(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    if menu_item(ui, m.strings.tr("New Text File", "Neue Textdatei"), m.strings.tr("CTRL+N", "STRG+N")) {
        controller::execute_command(m, Command::NewTab, ctx);
    }
    if menu_item(ui, m.strings.tr("New File...", "Neue Datei..."), m.strings.tr("CTRL+ALT+Super+N", "STRG+ALT+Super+N")) {
        controller::new_file_with_dialog(m, ctx);
    }
    if menu_item(ui, m.strings.tr("New Window", "Neues Fenster"), m.strings.tr("CTRL+SHIFT+N", "STRG+UMSCHALTTASTE+N")) {
        controller::spawn_new_window(m, None);
    }
    vs_submenu_item(ui, "sub_file_profile", m.strings.tr("New Window with Profile", "Neues Fenster mit Profil"), |ui| {
        if menu_item(ui, m.strings.tr("Default", "Standard"), "") {
            controller::spawn_new_window(m, Some("Default"));
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Open File...", "Datei öffnen..."), m.strings.tr("CTRL+O", "STRG+O")) {
        controller::open_single_file(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Open Folder...", "Ordner öffnen..."), m.strings.tr("CTRL+K CTRL+O", "STRG+K STRG+O")) {
        controller::execute_command(m, Command::OpenFolder, ctx);
    }
    if menu_item(ui, m.strings.tr("Open Workspace from File...", "Arbeitsbereich aus Datei öffnen..."), "") {
        controller::open_workspace_from_file(m);
    }
    if menu_item(ui, m.strings.tr("Open Database...", "Datenbank öffnen..."), "") {
        crate::ui::sidebar::database::open_db_file_dialog(m);
    }
    vs_submenu_item(ui, "sub_file_recent", m.strings.tr("Open Recent", "Zuletzt verwendete Dateien öffnen"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.tr("No recent files", "Keine zuletzt verwendeten Dateien"), "", false);
        } else {
            let mut pick: Option<usize> = None;
            for (idx, t) in m.tabs.iter().enumerate() {
                let name = t.path.as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t.title.clone());
                if menu_item(ui, &name, "") {
                    pick = Some(idx);
                }
            }
            if let Some(idx) = pick {
                focus_tab_across_groups(m, idx);
            }
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Add Folder to Workspace...", "Ordner zu Arbeitsbereich hinzufügen..."), "") {
        controller::add_folder_to_workspace(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Save Workspace As...", "Arbeitsbereich speichern unter..."), "", m.workspace_root.is_some()) {
        controller::save_workspace_as(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Duplicate Workspace", "Arbeitsbereich duplizieren"), "", m.workspace_root.is_some()) {
        controller::duplicate_workspace(m);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Save", "Speichern"), m.strings.tr("CTRL+S", "STRG+S"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::SaveActiveTab, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Save As...", "Speichern unter..."), m.strings.tr("CTRL+SHIFT+S", "STRG+UMSCHALTTASTE+S"), !m.tabs.is_empty()) {
        controller::save_active_tab_as(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Save All", "Alles speichern"), "", !m.tabs.is_empty()) {
        controller::save_all_tabs(m);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_file_share", m.strings.tr("Share", "Freigeben"), |ui| {
        if menu_item_enabled(ui, m.strings.tr("Copy Workspace Path", "Arbeitsbereichspfad kopieren"), "", m.workspace_root.is_some()) {
            if let Some(ws) = &m.workspace_root {
                ctx.copy_text(ws.display().to_string());
                m.status_message = m.strings.tr("Workspace path copied.", "Arbeitsbereichspfad kopiert.").to_string();
            }
        }
        let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
        if menu_item_enabled(ui, m.strings.tr("Copy Active File Path", "Pfad der aktiven Datei kopieren"), "", active_path.is_some()) {
            if let Some(p) = active_path {
                ctx.copy_text(p.display().to_string());
                m.status_message = m.strings.tr("File path copied.", "Dateipfad kopiert.").to_string();
            }
        }
    });
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Auto Save", "Automatisch speichern"), "", m.auto_save) {
        m.auto_save = !m.auto_save;
        m.status_message = if m.auto_save {
            m.strings.tr("Auto Save enabled.", "Automatisch speichern aktiviert.").to_string()
        } else {
            m.strings.tr("Auto Save disabled.", "Automatisch speichern deaktiviert.").to_string()
        };
    }
    vs_submenu_item(ui, "sub_file_prefs", m.strings.tr("Preferences", "Einstellungen"), |ui| {
        if menu_item(ui, m.strings.tr("Reload agents.json", "agents.json neu laden"), "") {
            controller::reload_agents_config(m);
        }
        if menu_item(ui, m.strings.tr("Extensions", "Erweiterungen"), m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X")) {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Extensions;
        }
    });
    ui.separator();
    let has_saved_file = m.tabs.get(m.active_tab).and_then(|t| t.path.as_ref()).is_some();
    if menu_item_enabled(ui, m.strings.tr("Revert File", "Datei wiederherstellen"), "", has_saved_file) {
        controller::revert_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Close Editor", "Editor schließen"), m.strings.tr("CTRL+W", "STRG+W"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::CloseActiveTab, ctx);
    }
    if menu_item(ui, m.strings.tr("Close Window", "Fenster schließen"), "ALT+F4") {
        controller::execute_command(m, Command::Quit, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Exit", "Beenden"), m.strings.tr("CTRL+Q", "STRG+Q")) {
        controller::execute_command(m, Command::Quit, ctx);
    }
}

pub(super) fn render_menu_edit(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.tr("Undo", "Rückgängig"), m.strings.tr("CTRL+Z", "STRG+Z"), !m.undo_stack.is_empty()) {
        if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.redo_stack.push(tab.content.clone());
            tab.content = prev;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Redo", "Wiederholen"), m.strings.tr("CTRL+Y", "STRG+Y"), !m.redo_stack.is_empty()) {
        if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.undo_stack.push(tab.content.clone());
            tab.content = next;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Cut", "Ausschneiden"), m.strings.tr("CTRL+X", "STRG+X"), has_tab) {
        controller::edit_cut(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Copy", "Kopieren"), m.strings.tr("CTRL+C", "STRG+C"), has_tab) {
        controller::edit_copy(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Paste", "Einfügen"), m.strings.tr("CTRL+V", "STRG+V"), has_tab) {
        controller::edit_paste(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Find", "Suchen"), m.strings.tr("CTRL+F", "STRG+F")) {
        m.show_find_bar = true;
    }
    if menu_item(ui, m.strings.tr("Replace", "Ersetzen"), m.strings.tr("CTRL+H", "STRG+H")) {
        m.show_find_bar = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Find in Files", "In Dateien suchen"), m.strings.tr("CTRL+SHIFT+F", "STRG+UMSCHALTTASTE+F")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.tr("Replace in Files", "In Dateien ersetzen"), m.strings.tr("CTRL+SHIFT+H", "STRG+UMSCHALTTASTE+H")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Toggle Line Comment", "Zeilenkommentar umschalten"), m.strings.tr("CTRL+SHIFT+7", "STRG+UMSCHALTTASTE+7"), has_tab) {
        controller::edit_toggle_line_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Toggle Block Comment", "Blockkommentar umschalten"), m.strings.tr("CTRL+SHIFT+A", "STRG+UMSCHALTTASTE+A"), has_tab) {
        controller::edit_toggle_block_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Emmet: Expand Abbreviation", "Emmet: Abkürzung erweitern"), "Tab", has_tab) {
        controller::edit_emmet_expand(m, ctx);
    }
}

pub(super) fn render_menu_selection(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(370.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.tr("Select All", "Alles auswählen"), m.strings.tr("CTRL+A", "STRG+A"), has_tab) {
        controller::selection_select_all(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Expand Selection", "Auswahl erweitern"), m.strings.tr("SHIFT+ALT+RightArrow", "UMSCHALTTASTE+ALT+RightArrow"), has_tab) {
        controller::selection_expand(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Shrink Selection", "Auswahl verkleinern"), m.strings.tr("SHIFT+ALT+LeftArrow", "UMSCHALTTASTE+ALT+LeftArrow"), has_tab) {
        controller::selection_shrink(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Copy Line Up", "Zeile nach oben kopieren"), m.strings.tr("CTRL+SHIFT+ALT+UpArrow", "STRG+UMSCHALTTASTE+ALT+UpArrow"), has_tab) {
        controller::selection_copy_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Copy Line Down", "Zeile nach unten kopieren"), m.strings.tr("CTRL+SHIFT+ALT+DownArrow", "STRG+UMSCHALTTASTE+ALT+DownArrow"), has_tab) {
        controller::selection_copy_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.tr("Move Line Up", "Zeile nach oben verschieben"), "ALT+UpArrow", has_tab) {
        controller::selection_move_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Move Line Down", "Zeile nach unten verschieben"), "ALT+DownArrow", has_tab) {
        controller::selection_move_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.tr("Duplicate Selection", "Auswahl duplizieren"), "", has_tab) {
        controller::selection_duplicate(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursor Above", "Cursor oberhalb hinzufügen"), m.strings.tr("SHIFT+ALT+UpArrow", "UMSCHALTTASTE+ALT+UpArrow"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursor Below", "Cursor unterhalb hinzufügen"), m.strings.tr("SHIFT+ALT+DownArrow", "UMSCHALTTASTE+ALT+DownArrow"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursors to Line Ends", "Cursor an Zeilenenden hinzufügen"), m.strings.tr("SHIFT+ALT+I", "UMSCHALTTASTE+ALT+I"), false);
    if menu_item_enabled(ui, m.strings.tr("Add Next Occurrence", "Nächstes Vorkommen hinzufügen"), m.strings.tr("CTRL+D", "STRG+D"), has_tab) {
        controller::selection_jump_occurrence(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Add Previous Occurrence", "Vorheriges Vorkommen hinzufügen"), "", has_tab) {
        controller::selection_jump_occurrence(m, ctx, false);
    }
    let _ = menu_item_enabled(ui, m.strings.tr("Select All Occurrences", "Alle Vorkommen auswählen"), m.strings.tr("CTRL+SHIFT+L", "STRG+UMSCHALTTASTE+L"), false);
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Switch to Ctrl+Click for Multi-Cursor", "Für Multi-Cursor zu STRG+Mausklick wechseln"), "", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Column Selection Mode", "Modus für Spaltenauswahl"), "", false);
}

