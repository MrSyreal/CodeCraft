use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use super::widgets::*;

#[allow(unused_variables)]
pub(super) fn render_menu_run(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    let has_bps = !m.debug.breakpoints.is_empty();
    let has_disabled_bps = !m.disabled_breakpoints.is_empty();
    let launch_exists = m.workspace_root.as_ref().map(|w| w.join(".vscode/launch.json").exists()).unwrap_or(false);

    if menu_item(ui, m.strings.tr("Start Debugging", "Debugging starten"), "F5") {
        controller::run_start_debugging(m);
    }
    if menu_item(ui, m.strings.tr("Run Without Debugging", "Ohne Debuggen ausführen"), m.strings.tr("CTRL+F5", "STRG+F5")) {
        controller::terminal_run_active_file(m);
    }
    let _ = menu_item_enabled(ui, m.strings.tr("Stop Debugging", "Debugging beenden"), m.strings.tr("SHIFT+F5", "UMSCHALTTASTE+F5"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Restart Debugging", "Debugging erneut starten"), m.strings.tr("CTRL+SHIFT+F5", "STRG+UMSCHALTTASTE+F5"), false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Open Configurations", "Konfigurationen öffnen"), "", launch_exists) {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Add Configuration...", "Konfiguration hinzufügen..."), "") {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Step Over", "Prozedurschritt"), "F10", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Step Into", "Einzelschritt"), "F11", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Step Out", "Rücksprung"), m.strings.tr("SHIFT+F11", "UMSCHALTTASTE+F11"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Continue", "Fortfahren"), "F5", false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Toggle Breakpoint", "Haltepunkt umschalten"), "F9", has_tab) {
        controller::debug_toggle_breakpoint_at_cursor(m, ctx);
    }
    vs_submenu_item(ui, "sub_run_new_bp", m.strings.tr("New Breakpoint", "Neuer Haltepunkt"), |ui| {
        if menu_item_enabled(ui, m.strings.tr("Breakpoint at Current Line", "Haltepunkt an aktueller Zeile"), "F9", has_tab) {
            controller::debug_toggle_breakpoint_at_cursor(m, ctx);
        }
    });
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Enable All Breakpoints", "Alle Haltepunkte aktivieren"), "", has_disabled_bps) {
        controller::debug_enable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Disable All Breakpoints", "Alle Haltepunkte deaktivieren"), "", has_bps) {
        controller::debug_disable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Remove All Breakpoints", "Alle Haltepunkte entfernen"), "", has_bps || has_disabled_bps) {
        controller::debug_remove_all_breakpoints(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Install Additional Debuggers...", "Zusätzliche Debugger installieren..."), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
    }
}

#[allow(unused_variables)]
pub(super) fn render_menu_terminal(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item(ui, m.strings.tr("New Terminal", "Neues Terminal"), m.strings.tr("CTRL+SHIFT+`", "STRG+UMSCHALTTASTE+´")) {
        controller::terminal_new(m);
    }
    if menu_item(ui, m.strings.tr("Split Terminal", "Terminal teilen"), m.strings.tr("CTRL+SHIFT+5", "STRG+UMSCHALTTASTE+5")) {
        controller::terminal_split(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Run Task...", "Aufgabe ausführen..."), "") {
        controller::terminal_run_task(m);
    }
    if menu_item(ui, m.strings.tr("Run Build Task...", "Buildaufgabe ausführen..."), m.strings.tr("CTRL+SHIFT+B", "STRG+UMSCHALTTASTE+B")) {
        controller::terminal_run_build_task(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Run Active File", "Aktive Datei ausführen"), "", has_tab) {
        controller::terminal_run_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Run Selected Text", "Ausgewählten Text ausführen"), "", has_tab) {
        controller::terminal_run_selected_text(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Configure Tasks...", "Aufgaben konfigurieren..."), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Configure Default Build Task...", "Standardbuildaufgabe konfigurieren..."), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
}

#[allow(unused_variables)]
pub(super) fn render_menu_help(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.tr("Welcome", "Willkommen"), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.tr("Show All Commands", "Alle Befehle anzeigen"), m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.tr("Documentation", "Dokumentation"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft#readme");
    }
    if menu_item(ui, m.strings.tr("Editor Playground", "Editor-Playground"), "") {
        controller::help_open_playground(m);
    }
    if menu_item(ui, m.strings.tr("Open Walkthrough...", "Exemplarische Vorgehensweise öffnen..."), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.tr("Show Release Notes", "Versionshinweise anzeigen"), "") {
        controller::help_open_release_notes(m);
    }
    if menu_item(ui, m.strings.tr("Get Started with Accessibility Features", "Erste Schritte mit Barrierefreiheitsfeatures"), "") {
        controller::help_open_accessibility(m);
    }
    if menu_item(ui, m.strings.tr("Ask @codecraft", "@codecraft fragen"), "") {
        m.show_right_chat = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Keyboard Shortcuts Reference", "Referenz für Tastenkombinationen"), m.strings.tr("CTRL+K CTRL+R", "STRG+K STRG+R")) {
        controller::help_open_shortcuts_ref(m);
    }
    if menu_item(ui, m.strings.tr("Video Tutorials", "Videotutorials"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/results?search_query=rust+programming+tutorial");
    }
    if menu_item(ui, m.strings.tr("Tips and Tricks", "Tipps und Tricks"), "") {
        controller::help_open_tips(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Join Us on YouTube", "Folgen Sie uns auf YouTube"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/");
    }
    if menu_item(ui, m.strings.tr("Search Feature Requests", "Featureanforderungen suchen"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues");
    }
    if menu_item(ui, m.strings.tr("Report Issue", "Problem melden"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues/new");
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("View License", "Lizenz anzeigen"), "") {
        controller::help_open_license(m);
    }
    if menu_item(ui, m.strings.tr("Privacy Statement", "Datenschutzbestimmungen"), "") {
        controller::help_open_privacy(m);
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Toggle Developer Tools", "Entwicklungstools umschalten"), "", controller::is_devtools_enabled(ctx)) {
        controller::help_toggle_devtools(m, ctx);
    }
    if menu_item(ui, m.strings.tr("System Diagnostics (Doctor)...", "System-Diagnose (Doctor)..."), "") {
        m.show_doctor = true;
    }
    if menu_item(ui, m.strings.tr("System Self-Test (Check)...", "System-Self-Test (Prüfung)..."), "Strg+Alt+T") {
        crate::model::open_self_test(m);
    }
    #[cfg(feature = "maintainer-qa")]
    if menu_item(ui, m.strings.tr("Sync-Hub (LAN & Internet)...", "Sync-Hub (LAN & Internet)..."), "") {
        m.show_sync_hub = true;
    }
    if menu_item(ui, m.strings.tr("Open Process Explorer", "Prozess-Explorer öffnen"), "") {
        controller::help_open_process_explorer(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Check for Updates...", "Nach Updates suchen..."), "") {
        crate::updater::start_update_check(&mut m.updater);
        m.status_message = m.strings.tr("Checking for updates...", "Suche nach Updates...").to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("About", "Info"), "") {
        m.show_about = true;
        m.status_message = concat!("CodeCraft v", env!("CARGO_PKG_VERSION"), " (MVC / Agent-First)").into();
    }
}

#[allow(unused_variables)]
pub(super) fn render_menu_more(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    vs_submenu_item(ui, "sub_more_run", m.strings.tr("Run", "Ausführen"), |ui| {
        render_menu_run(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_terminal", "Terminal", |ui| {
        render_menu_terminal(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_help", m.strings.tr("Help", "Hilfe"), |ui| {
        render_menu_help(ui, ctx, m);
    });
}

