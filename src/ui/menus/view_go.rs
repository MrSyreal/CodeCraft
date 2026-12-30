use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

use super::widgets::*;

pub(super) fn render_menu_view(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.tr("Command Palette...", "Befehlspalette..."), m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.tr("Open View...", "Ansicht öffnen..."), "") {
        m.command_center_open = true;
        m.command_center_query = ">".to_string();
    }
    ui.separator();
    vs_submenu_item(ui, "sub_view_appearance", m.strings.tr("Appearance", "Darstellung"), |ui| {
        if menu_item_checked(ui, m.strings.tr("Primary Side Bar", "Primäre Seitenleiste"), m.strings.tr("CTRL+B", "STRG+B"), m.show_left_sidebar) {
            m.show_left_sidebar = !m.show_left_sidebar;
        }
        if menu_item_checked(ui, m.strings.tr("Panel", "Panel"), m.strings.tr("CTRL+J", "STRG+J"), m.show_bottom_panel) {
            m.show_bottom_panel = !m.show_bottom_panel;
        }
        if menu_item_checked(ui, m.strings.tr("Secondary Side Bar (Chat)", "Sekundäre Seitenleiste (Chat)"), m.strings.tr("CTRL+ALT+B", "STRG+ALT+B"), m.show_right_chat) {
            m.show_right_chat = !m.show_right_chat;
        }
    });
    vs_submenu_item(ui, "sub_view_layout", m.strings.tr("Editor Layout", "Editorlayout"), |ui| {
        if menu_item(ui, m.strings.tr("Split Right", "Rechts teilen"), "") {
            m.split_group_right(m.active_group);
        }
    });
    ui.separator();
    if menu_item(ui, "Explorer", m.strings.tr("CTRL+SHIFT+E", "STRG+UMSCHALTTASTE+E")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Explorer;
    }
    if menu_item(ui, m.strings.tr("Search", "Suchen"), m.strings.tr("CTRL+SHIFT+F", "STRG+UMSCHALTTASTE+F")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.tr("Source Control", "Quellcode verwaltung"), m.strings.tr("CTRL+SHIFT+G", "STRG+UMSCHALTTASTE+G")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Git;
    }
    if menu_item(ui, m.strings.tr("Run", "Ausführen"), m.strings.tr("CTRL+SHIFT+D", "STRG+UMSCHALTTASTE+D")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Debug;
    }
    if menu_item(ui, m.strings.tr("Extensions", "Erweiterungen"), m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
        if !m.ext_initial_loaded {
            m.ext_initial_loaded = true;
            controller::search_openvsx(m);
        }
    }
    if menu_item(ui, m.strings.tr("Testing", "Testen"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Testing;
    }
    if menu_item(ui, m.strings.tr("Databases", "Datenbanken"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Database;
    }
    ui.separator();
    if menu_item(ui, "Chat", m.strings.tr("CTRL+ALT+I", "STRG+ALT+I")) {
        m.show_right_chat = !m.show_right_chat;
    }
    if menu_item(ui, "Browser", m.strings.tr("CTRL+SHIFT+ALT+7", "STRG+UMSCHALTTASTE+ALT+7")) {
        controller::open_view_browser(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Problems", "Probleme"), m.strings.tr("CTRL+SHIFT+M", "STRG+UMSCHALTTASTE+M")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Problems;
    }
    if menu_item(ui, m.strings.tr("Output", "Ausgabe"), m.strings.tr("CTRL+K CTRL+H", "STRG+K STRG+H")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Output;
    }
    if menu_item(ui, m.strings.tr("Debug Console", "Debugging-Konsole"), m.strings.tr("CTRL+SHIFT+Y", "STRG+UMSCHALTTASTE+Y")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::DebugConsole;
    }
    if menu_item(ui, "Terminal", m.strings.tr("CTRL+SHIFT+`", "STRG+UMSCHALTTASTE+´")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Terminal;
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Word Wrap", "Zeilenumbruch"), "ALT+Z", m.word_wrap) {
        m.word_wrap = !m.word_wrap;
        m.status_message = if m.word_wrap {
            m.strings.tr("Word Wrap enabled.", "Zeilenumbruch aktiviert.").to_string()
        } else {
            m.strings.tr("Word Wrap disabled.", "Zeilenumbruch deaktiviert.").to_string()
        };
    }
}

pub(super) fn render_menu_go(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(360.0);
    let has_tab = !m.tabs.is_empty();
    let can_back = m.nav_pos > 0 && !m.nav_history.is_empty();
    let can_fwd = m.nav_pos + 1 < m.nav_history.len();
    if menu_item_enabled(ui, m.strings.tr("Back", "Zurück"), m.strings.tr("CTRL+ALT+-", "STRG+ALT+-"), can_back) {
        m.nav_pos -= 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Forward", "Weiterleiten"), m.strings.tr("CTRL+SHIFT+-", "STRG+UMSCHALTTASTE+-"), can_fwd) {
        m.nav_pos += 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Last Edit Location", "Position der letzten Bearbeitung"), m.strings.tr("CTRL+K CTRL+Q", "STRG+K STRG+Q"), m.last_edit_location.is_some()) {
        controller::go_last_edit_location(m, ctx);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_go_editor", m.strings.tr("Switch Editor", "Editor wechseln"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.tr("No open editors", "Keine offenen Editoren"), "", false);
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
    vs_submenu_item(ui, "sub_go_group", m.strings.tr("Switch Group", "Gruppe wechseln"), |ui| {
        for g_i in 0..m.groups.len().max(1) {
            let label = format!("{} {}", m.strings.tr("Group", "Gruppe"), g_i + 1);
            if menu_item(ui, &label, "") {
                m.active_group = g_i.min(m.groups.len().saturating_sub(1));
            }
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Go to File...", "Gehe zu Datei..."), m.strings.tr("CTRL+P", "STRG+P")) {
        m.command_center_open = true;
        m.command_center_query.clear();
    }
    if menu_item(ui, m.strings.tr("Go to Symbol in Workspace...", "Zu Symbol in Arbeitsbereich wechseln..."), m.strings.tr("CTRL+T", "STRG+T")) {
        m.command_center_open = true;
        m.command_center_query = "#".to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Go to Symbol in Editor...", "Zu Symbol im Editor wechseln..."), m.strings.tr("CTRL+SHIFT+O", "STRG+UMSCHALTTASTE+O")) {
        m.command_center_open = true;
        m.command_center_query = "@".to_string();
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Definition", "Gehe zu Definition"), "F12", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Declaration", "Gehe zu Deklaration"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Type Definition", "Zur Typdefinition wechseln"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Implementations", "Gehe zu Implementierungen"), m.strings.tr("CTRL+F12", "STRG+F12"), has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to References", "Gehe zu Verweisen"), m.strings.tr("SHIFT+F12", "UMSCHALTTASTE+F12"), has_tab) {
        controller::go_to_references(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Go to Line/Column...", "Gehe zu Zeile/Spalte..."), m.strings.tr("CTRL+G", "STRG+G"), has_tab) {
        m.show_goto_line = true;
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Bracket", "Gehe zu Klammer"), "", has_tab) {
        controller::go_to_matching_bracket(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Next Problem", "Nächstes Problem"), "F8") {
        controller::go_to_problem(m, ctx, true);
    }
    if menu_item(ui, m.strings.tr("Previous Problem", "Vorheriges Problem"), m.strings.tr("SHIFT+F8", "UMSCHALTTASTE+F8")) {
        controller::go_to_problem(m, ctx, false);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Next Change", "Nächste Änderung"), "ALT+F3", has_tab) {
        controller::go_to_git_change(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Previous Change", "Vorherige Änderung"), m.strings.tr("SHIFT+ALT+F3", "UMSCHALTTASTE+ALT+F3"), has_tab) {
        controller::go_to_git_change(m, ctx, false);
    }
}

