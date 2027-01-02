use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

use super::widgets::*;

pub(super) fn render_menu_view(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.t("tr.command_palette_3fad3a"), m.strings.t("tr.ctrl_shift_p_7703be")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.t("tr.open_view_592b00"), "") {
        m.command_center_open = true;
        m.command_center_query = ">".to_string();
    }
    ui.separator();
    vs_submenu_item(ui, "sub_view_appearance", m.strings.t("tr.appearance_a1c58e"), |ui| {
        if menu_item_checked(ui, m.strings.t("tr.primary_side_bar_154971"), m.strings.t("tr.ctrl_b_cad8ce"), m.show_left_sidebar) {
            m.show_left_sidebar = !m.show_left_sidebar;
        }
        if menu_item_checked(ui, m.strings.t("tr.panel_b8da6d"), m.strings.t("tr.ctrl_j_809545"), m.show_bottom_panel) {
            m.show_bottom_panel = !m.show_bottom_panel;
        }
        if menu_item_checked(ui, m.strings.t("tr.secondary_side_bar_chat_b76be7"), m.strings.t("tr.ctrl_alt_b_d5c1fd"), m.show_right_chat) {
            m.show_right_chat = !m.show_right_chat;
        }
    });
    vs_submenu_item(ui, "sub_view_layout", m.strings.t("tr.editor_layout_b7973b"), |ui| {
        if menu_item(ui, m.strings.t("tr.split_right_704da7"), "") {
            m.split_group_right(m.active_group);
        }
    });
    ui.separator();
    if menu_item(ui, "Explorer", m.strings.t("tr.ctrl_shift_e_f358f4")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Explorer;
    }
    if menu_item(ui, m.strings.t("tr.search_133484"), m.strings.t("tr.ctrl_shift_f_863fa5")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.t("tr.source_control_a99938"), m.strings.t("tr.ctrl_shift_g_36eb63")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Git;
    }
    if menu_item(ui, m.strings.t("tr.run_c53016"), m.strings.t("tr.ctrl_shift_d_11854b")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Debug;
    }
    if menu_item(ui, m.strings.t("tr.extensions_5e2f5f"), m.strings.t("tr.ctrl_shift_x_f7cb12")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
        if !m.ext_initial_loaded {
            m.ext_initial_loaded = true;
            controller::search_openvsx(m);
        }
    }
    if menu_item(ui, m.strings.t("tr.testing_fa6a5a"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Testing;
    }
    if menu_item(ui, m.strings.t("tr.databases_ea2ef9"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Database;
    }
    ui.separator();
    if menu_item(ui, "Chat", m.strings.t("tr.ctrl_alt_i_9b6236")) {
        m.show_right_chat = !m.show_right_chat;
    }
    if menu_item(ui, "Browser", m.strings.t("tr.ctrl_shift_alt_7_d78277")) {
        controller::open_view_browser(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.problems_2d9d49"), m.strings.t("tr.ctrl_shift_m_2a7c8b")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Problems;
    }
    if menu_item(ui, m.strings.t("tr.output_29c2c0"), m.strings.t("tr.ctrl_k_ctrl_h_ae8899")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Output;
    }
    if menu_item(ui, m.strings.t("tr.debug_console_7d331d"), m.strings.t("tr.ctrl_shift_y_91bc74")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::DebugConsole;
    }
    if menu_item(ui, "Terminal", m.strings.t("tr.ctrl_shift_7a17c3")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Terminal;
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.t("tr.word_wrap_9a9f56"), "ALT+Z", m.word_wrap) {
        m.word_wrap = !m.word_wrap;
        m.status_message = if m.word_wrap {
            m.strings.t("tr.word_wrap_enabled_d6c706").to_string()
        } else {
            m.strings.t("tr.word_wrap_disabled_d23271").to_string()
        };
    }
}

pub(super) fn render_menu_go(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(360.0);
    let has_tab = !m.tabs.is_empty();
    let can_back = m.nav_pos > 0 && !m.nav_history.is_empty();
    let can_fwd = m.nav_pos + 1 < m.nav_history.len();
    if menu_item_enabled(ui, m.strings.t("tr.back_0557fa"), m.strings.t("tr.ctrl_alt_ab685b"), can_back) {
        m.nav_pos -= 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.t("tr.forward_67d2f6"), m.strings.t("tr.ctrl_shift_cb012f"), can_fwd) {
        m.nav_pos += 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.t("tr.last_edit_location_651f60"), m.strings.t("tr.ctrl_k_ctrl_q_13c059"), m.last_edit_location.is_some()) {
        controller::go_last_edit_location(m, ctx);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_go_editor", m.strings.t("tr.switch_editor_cab77f"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.t("tr.no_open_editors_82ff99"), "", false);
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
    vs_submenu_item(ui, "sub_go_group", m.strings.t("tr.switch_group_9ed851"), |ui| {
        for g_i in 0..m.groups.len().max(1) {
            let label = format!("{} {}", m.strings.t("tr.group_039371"), g_i + 1);
            if menu_item(ui, &label, "") {
                m.active_group = g_i.min(m.groups.len().saturating_sub(1));
            }
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.t("tr.go_to_file_e80550"), m.strings.t("tr.ctrl_p_b15660")) {
        m.command_center_open = true;
        m.command_center_query.clear();
    }
    if menu_item(ui, m.strings.t("tr.go_to_symbol_in_workspace_8aa953"), m.strings.t("tr.ctrl_t_dfb5cc")) {
        m.command_center_open = true;
        m.command_center_query = "#".to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.go_to_symbol_in_editor_695769"), m.strings.t("tr.ctrl_shift_o_415548")) {
        m.command_center_open = true;
        m.command_center_query = "@".to_string();
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_definition_96c827"), "F12", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_declaration_8adb99"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_type_definition_b4716b"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_implementations_fc6181"), m.strings.t("tr.ctrl_f12_1b2318"), has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_references_2362f4"), m.strings.t("tr.shift_f12_54eb2f"), has_tab) {
        controller::go_to_references(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.go_to_line_column_18338c"), m.strings.t("tr.ctrl_g_74ab7d"), has_tab) {
        m.show_goto_line = true;
    }
    if menu_item_enabled(ui, m.strings.t("tr.go_to_bracket_634f00"), "", has_tab) {
        controller::go_to_matching_bracket(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.next_problem_129d04"), "F8") {
        controller::go_to_problem(m, ctx, true);
    }
    if menu_item(ui, m.strings.t("tr.previous_problem_5fdf51"), m.strings.t("tr.shift_f8_59c088")) {
        controller::go_to_problem(m, ctx, false);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.next_change_d236a5"), "ALT+F3", has_tab) {
        controller::go_to_git_change(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.t("tr.previous_change_0a4f19"), m.strings.t("tr.shift_alt_f3_9973f2"), has_tab) {
        controller::go_to_git_change(m, ctx, false);
    }
}

