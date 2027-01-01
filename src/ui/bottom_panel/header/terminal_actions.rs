use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;

#[allow(unused_imports)]
use super::super::widgets::*;

pub(super) fn render_terminal_actions(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, term_stage: usize) {
    m.ensure_terminal_session();
    let active_idx = m.active_terminal;
    let active_title = m.terminals[active_idx].title.clone();

    let vs_menu_item = |ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool| -> bool {
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(350.0, 26.0),
            if enabled { egui::Sense::click() } else { egui::Sense::hover() },
        );
        if ui.is_rect_visible(rect) {
            let hovered = enabled && resp.hovered();
            if hovered {
                ui.painter().rect_filled(
                    rect.shrink2(egui::vec2(4.0, 1.0)),
                    egui::Rounding::same(4.0),
                    Color32::from_rgb(4, 57, 94),
                );
            }
            let fg = if !enabled {
                Color32::from_rgb(110, 110, 110)
            } else if hovered {
                Color32::WHITE
            } else {
                Color32::from_rgb(204, 204, 204)
            };
            ui.painter().text(
                egui::pos2(rect.left() + 14.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::proportional(12.5),
                fg,
            );
            if !shortcut.is_empty() {
                ui.painter().text(
                    egui::pos2(rect.right() - 14.0, rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    shortcut,
                    egui::FontId::proportional(11.0),
                    Color32::from_rgb(140, 140, 140),
                );
            }
        }
        enabled && resp.clicked()
    };

    // ••• oder ☰ Menü (enthält zusätzlich alle eingeklappten Terminal-Buttons)
    let is_term_hamburger = term_stage == 0;
    let more_id = ui.make_persistent_id("vs_term_more_overflow");
    let more_tip = if is_term_hamburger {
        m.strings.t("tr.terminal_menu_cf14aa")
    } else {
        m.strings.t("tr.more_terminal_actions_3323a9")
    };
    let more_resp = crate::ui::menus::vs_overflow_icon(ui, is_term_hamburger, more_tip);
    if more_resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(more_id));
    }
    egui::popup::popup_below_widget(
        ui,
        more_id,
        &more_resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui: &mut egui::Ui| {
            ui.set_min_width(356.0);

            if term_stage < 4 {
                if term_stage < 2 {
                    if vs_menu_item(ui, m.strings.t("tr.new_terminal_de2694"), "", true) {
                        let prof = m.default_shell_profile.clone();
                        m.add_terminal_session_with_shell(Some(&prof), None);
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                    ui.menu_button(m.strings.t("tr.launch_profile_e5020d"), |ui| {
                        for &(label, bin) in crate::platform::shell_profiles() {
                            if ui.button(label).clicked() {
                                m.add_terminal_session_with_shell(Some(label), Some(bin));
                                ui.close_menu();
                            }
                        }
                    });
                }
                if term_stage < 3 {
                    if vs_menu_item(ui, m.strings.t("tr.split_terminal_010d02"), "", true) {
                        crate::controller::terminal_split(m);
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                    if vs_menu_item(ui, m.strings.t("tr.kill_terminal_7baadc"), "Del", true) {
                        m.close_terminal_session(active_idx);
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
                if m.terminals.len() > 1 {
                    let sw_lbl = format!(
                        "{} ({}/{})",
                        m.strings.t("tr.switch_terminal_8fdf37"),
                        active_idx + 1,
                        m.terminals.len()
                    );
                    if vs_menu_item(ui, &sw_lbl, "", true) {
                        m.active_terminal = (active_idx + 1) % m.terminals.len();
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
                if term_stage == 0
                    && vs_menu_item(ui, m.strings.t("tr.close_panel_bd5205"), "STRG+J", true)
                {
                    m.show_bottom_panel = false;
                    ui.memory_mut(|mem| mem.close_popup());
                }
                ui.separator();
            }

            if active_idx < m.terminals.len() {
                if vs_menu_item(ui, m.strings.t("tr.scroll_to_previous_command_76a374"), "STRG+UpArrow", true) {
                    m.terminals[active_idx].pty.scroll_to_prev_prompt();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if vs_menu_item(ui, m.strings.t("tr.scroll_to_next_command_736475"), "STRG+DownArrow", true) {
                    m.terminals[active_idx].pty.scroll_to_next_prompt();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if vs_menu_item(ui, m.strings.t("tr.clear_terminal_5ab22f"), "", true) {
                    m.terminals[active_idx].pty.clear_screen();
                    ui.memory_mut(|mem| mem.close_popup());
                }
            }
            if vs_menu_item(ui, m.strings.t("tr.run_active_file_80dbdb"), "", true) {
                crate::controller::terminal_run_active_file(m);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.run_selected_text_f50f5f"), "", true) {
                crate::controller::terminal_run_selection(m, ctx);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.start_dictation_0cf1d7"), "", false) {
                ui.memory_mut(|mem| mem.close_popup());
            }
            ui.separator();
            if vs_menu_item(ui, m.strings.t("tr.change_to_current_directory_18b442"), "STRG+G", true) {
                crate::controller::terminal_cd_workspace(m);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.run_recently_used_command_afadb5"), "STRG+ALT+R", true) {
                crate::controller::terminal_run_last_command(m);
                ui.memory_mut(|mem| mem.close_popup());
            }
        },
    );

    // 🗑 Aktives Terminal beenden (sichtbar ab Stufe 3)
    if term_stage >= 3
        && paint_trash_icon(ui, 20.0)
            .on_hover_text(m.strings.t("tr.kill_terminal_7baadc"))
            .clicked()
    {
        m.close_terminal_session(active_idx);
    }

    // | Terminal teilen (sichtbar ab Stufe 3)
    if term_stage >= 3 {
        let is_split = m.split_terminal.is_some();
        if paint_split_icon(ui, 20.0, is_split)
            .on_hover_text(m.strings.t("tr.split_terminal_010d02"))
            .clicked()
        {
            crate::controller::terminal_split(m);
        }
    }

    // ⌄ Dropdown-Menü direkt neben + (sichtbar ab Stufe 2)
    if term_stage >= 2 {
        let chev_id = ui.make_persistent_id("vs_term_profile_menu");
        let chev_resp = paint_chevron_down(ui, 20.0)
            .on_hover_text(m.strings.t("tr.launch_profile_e5020d"));
        if chev_resp.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(chev_id));
        }
        egui::popup::popup_below_widget(ui, chev_id, &chev_resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui: &mut egui::Ui| {
            ui.set_min_width(356.0);
            if vs_menu_item(ui, m.strings.t("tr.new_terminal_da59a0"), "", true) {
                let prof = m.default_shell_profile.clone();
                m.add_terminal_session_with_shell(Some(&prof), None);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.new_terminal_window_a1d5cc"), "", true) {
                crate::controller::terminal_open_new_window(m);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.duplicate_terminal_8b03b8"), "STRG+UMSCHALTTASTE+5", true) {
                let prof = m.default_shell_profile.clone();
                m.add_terminal_session_with_shell(Some(&prof), None);
                ui.memory_mut(|mem| mem.close_popup());
            }
            ui.separator();
            if vs_menu_item(ui, "CodeCraft Agent CLI", "", true) {
                m.show_right_chat = true;
                ui.memory_mut(|mem| mem.close_popup());
            }
            ui.separator();
            for &(label, bin) in crate::platform::shell_profiles() {
                if vs_menu_item(ui, label, "", true) {
                    m.add_terminal_session_with_shell(Some(label), Some(bin));
                    ui.memory_mut(|mem| mem.close_popup());
                }
            }
            ui.menu_button(m.strings.t("tr.split_terminal_with_profile_06ab16"), |ui| {
                for &(label, bin) in crate::platform::split_shell_profiles() {
                    if ui.button(label).clicked() {
                        m.split_active_terminal_with_shell(Some(label), Some(bin));
                        ui.close_menu();
                    }
                }
            });
            ui.separator();
            if vs_menu_item(ui, m.strings.t("tr.select_default_profile_56c2d8"), "", true) {
                m.show_settings = true;
                m.settings_search = "terminal".to_string();
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.configure_terminal_settings_27114a"), "", true) {
                m.show_settings = true;
                m.settings_search = "terminal".to_string();
                ui.memory_mut(|mem| mem.close_popup());
            }
            ui.separator();
            if vs_menu_item(ui, m.strings.t("tr.run_task_8bf511"), "", true) {
                crate::controller::terminal_run_active_file(m);
                ui.memory_mut(|mem| mem.close_popup());
            }
            if vs_menu_item(ui, m.strings.t("tr.configure_tasks_e0c02d"), "", true) {
                m.show_settings = true;
                m.settings_search = "tasks".to_string();
                ui.memory_mut(|mem| mem.close_popup());
            }
        });

        // + Neues Terminal
        if ui.small_button("+").on_hover_text(m.strings.t("tr.new_terminal_da59a0")).clicked() {
            let prof = m.default_shell_profile.clone();
            m.add_terminal_session_with_shell(Some(&prof), None);
        }
    }

    // >_ bash Badge (sichtbar ab Stufe 4 = Voll)
    if term_stage >= 4 && active_idx < m.terminals.len() {
        let badge_icon = m.terminals[active_idx].pty.tab_icon.clone();
        let badge_col = m.terminals[active_idx]
            .pty
            .tab_color
            .unwrap_or(crate::ui::theme::current(ui.ctx()).text_muted);
        let badge_label = if m.terminals.len() > 1 {
            format!("{} {} ({}/{})", badge_icon, active_title, active_idx + 1, m.terminals.len())
        } else {
            format!("{} {}", badge_icon, active_title)
        };
        let badge_resp = ui
            .add(
                egui::Label::new(RichText::new(badge_label).size(11.5).color(badge_col))
                    .sense(egui::Sense::click()),
            )
            .on_hover_text(m.strings.t("tr.click_to_switch_terminal_right_click_for_options_17e1b9"));

        if badge_resp.clicked() && m.terminals.len() > 1 {
            m.active_terminal = (active_idx + 1) % m.terminals.len();
        }

        badge_resp.context_menu(|ui| {
            ui.set_min_width(310.0);
            if vs_menu_item(ui, m.strings.t("tr.duplicate_terminal_8b03b8"), "STRG+UMSCHALTTASTE+5", true) {
                let prof = m.default_shell_profile.clone();
                m.add_terminal_session_with_shell(Some(&prof), None);
                ui.close_menu();
            }
            if vs_menu_item(ui, m.strings.t("tr.move_terminal_into_editor_area_f4099a"), "", true) {
                crate::controller::terminal_split(m);
                ui.close_menu();
            }
            if vs_menu_item(ui, m.strings.t("tr.move_terminal_into_new_window_9bd97c"), "", true) {
                crate::controller::terminal_open_new_window(m);
                ui.close_menu();
            }
            ui.separator();
            ui.menu_button(m.strings.t("tr.change_color_636df2"), |ui| {
                for (name, col) in [
                    ("Standard", None),
                    ("Blau", Some(Color32::from_rgb(79, 193, 255))),
                    (m.strings.t("terminal.color_green"), Some(Color32::from_rgb(78, 201, 176))),
                    ("Gelb", Some(Color32::from_rgb(220, 220, 170))),
                    ("Rot", Some(Color32::from_rgb(244, 135, 113))),
                    ("Lila", Some(Color32::from_rgb(197, 134, 192))),
                ] {
                    if ui.button(name).clicked() {
                        m.terminals[active_idx].pty.tab_color = col;
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button(m.strings.t("tr.change_icon_12bd28"), |ui| {
                for ic in [">_", "$", "#", "λ", "⚡"] {
                    if ui.button(ic).clicked() {
                        m.terminals[active_idx].pty.tab_icon = ic.to_string();
                        ui.close_menu();
                    }
                }
            });
            if vs_menu_item(ui, m.strings.t("tr.toggle_size_to_content_width_723881"), "ALT+Z", true) {
                m.terminals[active_idx].pty.word_wrap = !m.terminals[active_idx].pty.word_wrap;
                ui.close_menu();
            }
            ui.menu_button(m.strings.t("tr.rename_f2_fd9031"), |ui| {
                ui.horizontal(|ui| {
                    let r = ui.text_edit_singleline(&mut m.terminals[active_idx].title);
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        ui.close_menu();
                    }
                });
            });
            ui.separator();
            if vs_menu_item(ui, m.strings.t("tr.kill_terminal_7baadc"), "Del", true) {
                m.close_terminal_session(active_idx);
                ui.close_menu();
            }
        });
    }
}
