use eframe::egui::{self};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use super::widgets::*;

pub(super) fn render_menu_file(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    if menu_item(ui, m.strings.t("tr.new_text_file_a410ab"), m.strings.t("tr.ctrl_n_b114e3")) {
        controller::execute_command(m, Command::NewTab, ctx);
    }
    if menu_item(ui, m.strings.t("tr.new_file_a5a86c"), m.strings.t("tr.ctrl_alt_super_n_f0445e")) {
        controller::new_file_with_dialog(m, ctx);
    }
    if menu_item(ui, m.strings.t("tr.new_window_7a115f"), m.strings.t("tr.ctrl_shift_n_bf7fdc")) {
        controller::spawn_new_window(m, None);
    }
    vs_submenu_item(ui, "sub_file_profile", m.strings.t("tr.new_window_with_profile_8ded94"), |ui| {
        if menu_item(ui, m.strings.t("tr.default_7a1920"), "") {
            controller::spawn_new_window(m, Some("Default"));
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.t("tr.open_file_f1ffba"), m.strings.t("tr.ctrl_o_f53168")) {
        controller::open_single_file(m, ctx);
    }
    if menu_item(ui, m.strings.t("tr.open_folder_880adc"), m.strings.t("tr.ctrl_k_ctrl_o_dcc5fa")) {
        controller::execute_command(m, Command::OpenFolder, ctx);
    }
    if menu_item(ui, m.strings.t("tr.open_workspace_from_file_7b5f20"), "") {
        controller::open_workspace_from_file(m);
    }
    if menu_item(ui, m.strings.t("tr.open_database_6ee362"), "") {
        crate::ui::sidebar::database::open_db_file_dialog(m);
    }
    vs_submenu_item(ui, "sub_file_recent", m.strings.t("tr.open_recent_612c41"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.t("tr.no_recent_files_47e9cb"), "", false);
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
    if menu_item(ui, m.strings.t("tr.add_folder_to_workspace_875ea4"), "") {
        controller::add_folder_to_workspace(m);
    }
    if menu_item_enabled(ui, m.strings.t("tr.save_workspace_as_90d753"), "", m.workspace_root.is_some()) {
        controller::save_workspace_as(m);
    }
    if menu_item_enabled(ui, m.strings.t("tr.duplicate_workspace_c64467"), "", m.workspace_root.is_some()) {
        controller::duplicate_workspace(m);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.save_c9cc8c"), m.strings.t("tr.ctrl_s_be753f"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::SaveActiveTab, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.save_as_61ac98"), m.strings.t("tr.ctrl_shift_s_eaafe9"), !m.tabs.is_empty()) {
        controller::save_active_tab_as(m);
    }
    if menu_item_enabled(ui, m.strings.t("tr.save_all_273417"), "", !m.tabs.is_empty()) {
        controller::save_all_tabs(m);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_file_share", m.strings.t("tr.share_5a95a4"), |ui| {
        if menu_item_enabled(ui, m.strings.t("tr.copy_workspace_path_6cdcf6"), "", m.workspace_root.is_some()) {
            if let Some(ws) = &m.workspace_root {
                ctx.copy_text(ws.display().to_string());
                m.status_message = m.strings.t("tr.workspace_path_copied_ff2e7a").to_string();
            }
        }
        let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
        if menu_item_enabled(ui, m.strings.t("tr.copy_active_file_path_555f72"), "", active_path.is_some()) {
            if let Some(p) = active_path {
                ctx.copy_text(p.display().to_string());
                m.status_message = m.strings.t("tr.file_path_copied_e6672a").to_string();
            }
        }
    });
    ui.separator();
    if menu_item_checked(ui, m.strings.t("tr.auto_save_7cfaa6"), "", m.auto_save) {
        m.auto_save = !m.auto_save;
        m.status_message = if m.auto_save {
            m.strings.t("tr.auto_save_enabled_6ac639").to_string()
        } else {
            m.strings.t("tr.auto_save_disabled_e460c1").to_string()
        };
    }
    vs_submenu_item(ui, "sub_file_prefs", m.strings.t("tr.preferences_d0834f"), |ui| {
        if menu_item(ui, m.strings.t("tr.reload_agents_json_1bcf02"), "") {
            controller::reload_agents_config(m);
        }
        if menu_item(ui, m.strings.t("tr.extensions_5e2f5f"), m.strings.t("tr.ctrl_shift_x_f7cb12")) {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Extensions;
        }
    });
    ui.separator();
    let has_saved_file = m.tabs.get(m.active_tab).and_then(|t| t.path.as_ref()).is_some();
    if menu_item_enabled(ui, m.strings.t("tr.revert_file_af2cef"), "", has_saved_file) {
        controller::revert_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.t("tr.close_editor_fffcc7"), m.strings.t("tr.ctrl_w_7ad32e"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::CloseActiveTab, ctx);
    }
    if menu_item(ui, m.strings.t("tr.close_window_ad513e"), "ALT+F4") {
        controller::execute_command(m, Command::Quit, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.exit_fef46e"), m.strings.t("tr.ctrl_q_b7e755")) {
        controller::execute_command(m, Command::Quit, ctx);
    }
}

pub(super) fn render_menu_edit(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.t("tr.undo_1cdc07"), m.strings.t("tr.ctrl_z_e56398"), !m.undo_stack.is_empty()) {
        if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.redo_stack.push(tab.content.clone());
            tab.content = prev;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    if menu_item_enabled(ui, m.strings.t("tr.redo_5afeab"), m.strings.t("tr.ctrl_y_342897"), !m.redo_stack.is_empty()) {
        if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.undo_stack.push(tab.content.clone());
            tab.content = next;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.cut_eb334d"), m.strings.t("tr.ctrl_x_7fcde5"), has_tab) {
        controller::edit_cut(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.copy_5fb635"), m.strings.t("tr.ctrl_c_628c46"), has_tab) {
        controller::edit_copy(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.paste_36bb65"), m.strings.t("tr.ctrl_v_be2fa6"), has_tab) {
        controller::edit_paste(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.find_4cfa6c"), m.strings.t("tr.ctrl_f_db9079")) {
        m.show_find_bar = true;
    }
    if menu_item(ui, m.strings.t("tr.replace_0ebe6d"), m.strings.t("tr.ctrl_h_230838")) {
        m.show_find_bar = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.t("tr.find_in_files_dac294"), m.strings.t("tr.ctrl_shift_f_863fa5")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.t("tr.replace_in_files_be5a3a"), m.strings.t("tr.ctrl_shift_h_7675dd")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.toggle_line_comment_ab17cb"), m.strings.t("tr.ctrl_shift_7_437fbe"), has_tab) {
        controller::edit_toggle_line_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.toggle_block_comment_abb2fe"), m.strings.t("tr.ctrl_shift_a_c37402"), has_tab) {
        controller::edit_toggle_block_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.emmet_expand_abbreviation_fb6ea7"), "Tab", has_tab) {
        controller::edit_emmet_expand(m, ctx);
    }
}

pub(super) fn render_menu_selection(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(370.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.t("tr.select_all_45e96c"), m.strings.t("tr.ctrl_a_0fcdcf"), has_tab) {
        controller::selection_select_all(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.expand_selection_6ba9fa"), m.strings.t("tr.shift_alt_rightarrow_495982"), has_tab) {
        controller::selection_expand(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.t("tr.shrink_selection_0dfd7f"), m.strings.t("tr.shift_alt_leftarrow_3cb33b"), has_tab) {
        controller::selection_shrink(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.t("tr.copy_line_up_f7550d"), m.strings.t("tr.ctrl_shift_alt_uparrow_b83563"), has_tab) {
        controller::selection_copy_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.t("tr.copy_line_down_6fd30f"), m.strings.t("tr.ctrl_shift_alt_downarrow_b5bf88"), has_tab) {
        controller::selection_copy_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.t("tr.move_line_up_ccf3ec"), "ALT+UpArrow", has_tab) {
        controller::selection_move_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.t("tr.move_line_down_a615de"), "ALT+DownArrow", has_tab) {
        controller::selection_move_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.t("tr.duplicate_selection_95c3d6"), "", has_tab) {
        controller::selection_duplicate(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.t("tr.add_cursor_above_b21add"), m.strings.t("tr.shift_alt_uparrow_4b2a0f"), false);
    let _ = menu_item_enabled(ui, m.strings.t("tr.add_cursor_below_a2a8d7"), m.strings.t("tr.shift_alt_downarrow_8a1558"), false);
    let _ = menu_item_enabled(ui, m.strings.t("tr.add_cursors_to_line_ends_259c59"), m.strings.t("tr.shift_alt_i_0e5e6f"), false);
    if menu_item_enabled(ui, m.strings.t("tr.add_next_occurrence_1792be"), m.strings.t("tr.ctrl_d_f8e85c"), has_tab) {
        controller::selection_jump_occurrence(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.t("tr.add_previous_occurrence_9ae70c"), "", has_tab) {
        controller::selection_jump_occurrence(m, ctx, false);
    }
    let _ = menu_item_enabled(ui, m.strings.t("tr.select_all_occurrences_ebcdaf"), m.strings.t("tr.ctrl_shift_l_c8cc15"), false);
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.t("tr.switch_to_ctrl_click_for_multi_cursor_874a6a"), "", false);
    let _ = menu_item_enabled(ui, m.strings.t("tr.column_selection_mode_0b2105"), "", false);
}

