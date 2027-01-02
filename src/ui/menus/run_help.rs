use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use super::widgets::*;

pub(super) fn render_menu_run(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    let has_bps = !m.debug.breakpoints.is_empty();
    let has_disabled_bps = !m.disabled_breakpoints.is_empty();
    let launch_exists = m.workspace_root.as_ref().map(|w| w.join(".vscode/launch.json").exists()).unwrap_or(false);

    if menu_item(ui, m.strings.t("run_help.start_debugging"), "F5") {
        controller::run_start_debugging(m);
    }
    if menu_item(ui, m.strings.t("run_help.run_without_debugging"), m.strings.t("run_help.ctrl_f5")) {
        controller::terminal_run_active_file(m);
    }
    let _ = menu_item_enabled(ui, m.strings.t("run_help.stop_debugging"), m.strings.t("run_help.shift_f5"), false);
    let _ = menu_item_enabled(ui, m.strings.t("run_help.restart_debugging"), m.strings.t("run_help.ctrl_shift_f5"), false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("run_help.open_configurations"), "", launch_exists) {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    if menu_item(ui, m.strings.t("run_help.add_configuration"), "") {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.t("run_help.step_over"), "F10", false);
    let _ = menu_item_enabled(ui, m.strings.t("run_help.step_into"), "F11", false);
    let _ = menu_item_enabled(ui, m.strings.t("run_help.step_out"), m.strings.t("run_help.shift_f11"), false);
    let _ = menu_item_enabled(ui, m.strings.t("run_help.continue"), "F5", false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("run_help.toggle_breakpoint"), "F9", has_tab) {
        controller::debug_toggle_breakpoint_at_cursor(m, ctx);
    }
    vs_submenu_item(ui, "sub_run_new_bp", m.strings.t("run_help.new_breakpoint"), |ui| {
        if menu_item_enabled(ui, m.strings.t("run_help.breakpoint_at_current_line"), "F9", has_tab) {
            controller::debug_toggle_breakpoint_at_cursor(m, ctx);
        }
    });
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("run_help.enable_all_breakpoints"), "", has_disabled_bps) {
        controller::debug_enable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.t("run_help.disable_all_breakpoints"), "", has_bps) {
        controller::debug_disable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.t("run_help.remove_all_breakpoints"), "", has_bps || has_disabled_bps) {
        controller::debug_remove_all_breakpoints(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.install_additional_debuggers"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
    }
}

pub(super) fn render_menu_terminal(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item(ui, m.strings.t("run_help.new_terminal"), m.strings.t("run_help.ctrl_shift")) {
        controller::terminal_new(m);
    }
    if menu_item(ui, m.strings.t("run_help.split_terminal"), m.strings.t("run_help.ctrl_shift_5")) {
        controller::terminal_split(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.run_task"), "") {
        controller::terminal_run_task(m);
    }
    if menu_item(ui, m.strings.t("run_help.run_build_task"), m.strings.t("run_help.ctrl_shift_b")) {
        controller::terminal_run_build_task(m);
    }
    if menu_item_enabled(ui, m.strings.t("run_help.run_active_file"), "", has_tab) {
        controller::terminal_run_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.t("run_help.run_selected_text"), "", has_tab) {
        controller::terminal_run_selected_text(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.configure_tasks"), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
    if menu_item(ui, m.strings.t("run_help.configure_default_build_task"), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
}

pub(super) fn render_menu_help(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.t("run_help.welcome"), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.t("run_help.show_all_commands"), m.strings.t("run_help.ctrl_shift_p")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.t("run_help.documentation"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft#readme");
    }
    if menu_item(ui, m.strings.t("run_help.editor_playground"), "") {
        controller::help_open_playground(m);
    }
    if menu_item(ui, m.strings.t("run_help.open_walkthrough"), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.t("run_help.show_release_notes"), "") {
        controller::help_open_release_notes(m);
    }
    if menu_item(ui, m.strings.t("run_help.get_started_with_accessibility_features"), "") {
        controller::help_open_accessibility(m);
    }
    if menu_item(ui, m.strings.t("run_help.ask_codecraft"), "") {
        m.show_right_chat = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.keyboard_shortcuts_reference"), m.strings.t("run_help.ctrl_k_ctrl_r")) {
        controller::help_open_shortcuts_ref(m);
    }
    if menu_item(ui, m.strings.t("run_help.video_tutorials"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/results?search_query=rust+programming+tutorial");
    }
    if menu_item(ui, m.strings.t("run_help.tips_and_tricks"), "") {
        controller::help_open_tips(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.join_us_on_youtube"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/");
    }
    if menu_item(ui, m.strings.t("run_help.search_feature_requests"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues");
    }
    if menu_item(ui, m.strings.t("run_help.report_issue"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues/new");
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.view_license"), "") {
        controller::help_open_license(m);
    }
    if menu_item(ui, m.strings.t("run_help.privacy_statement"), "") {
        controller::help_open_privacy(m);
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.t("run_help.toggle_developer_tools"), "", controller::is_devtools_enabled(ctx)) {
        controller::help_toggle_devtools(m, ctx);
    }
    if menu_item(ui, m.strings.t("run_help.system_diagnostics_doctor"), "") {
        m.show_doctor = true;
    }
    if menu_item(ui, m.strings.t("run_help.system_self_test_check"), "Strg+Alt+T") {
        crate::model::open_self_test(m);
    }
    if menu_item(ui, m.strings.t("run_help.open_process_explorer"), "") {
        controller::help_open_process_explorer(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.check_for_updates"), "") {
        crate::updater::start_update_check(&mut m.updater);
        m.status_message = m.strings.t("run_help.checking_for_updates").to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.t("run_help.about"), "") {
        m.show_about = true;
        m.status_message = concat!("CodeCraft v", env!("CARGO_PKG_VERSION"), " (MVC / Agent-First)").into();
    }
}

pub(super) fn render_menu_more(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    vs_submenu_item(ui, "sub_more_run", m.strings.t("run_help.run"), |ui| {
        render_menu_run(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_terminal", "Terminal", |ui| {
        render_menu_terminal(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_help", m.strings.t("run_help.help"), |ui| {
        render_menu_help(ui, ctx, m);
    });
}

