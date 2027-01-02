use super::widgets::{matches_setting, setting_card};
use crate::model::CodeCraftModel;
use eframe::egui;

pub(super) fn apply_ui_zoom(ctx: &egui::Context, level: i32) {
    let clamped = level.clamp(-4, 10);
    let factor = (1.0 + (clamped as f32) * 0.1).clamp(0.6, 2.0);
    ctx.set_pixels_per_point(factor);
}

#[allow(dead_code)]
pub(super) fn render_editor_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "files.autoSave.toggle",
        &["autosave", "auto save", "files.autosave", "speichern"],
    ) {
        let mut reset = false;
        let modified = m.auto_save;
        let lbl = m
            .strings
            .t("tr.enable_auto_save_09083d");
        shown += setting_card(
            ui,
            "files.autoSave.toggle",
            m.strings
                .t("tr.files_auto_save_a68fca"),
            m.strings.t("tr.automatically_save_dirty_files_when_changes_are_ma_e3ac89"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.auto_save, lbl);
            },
        );
        if reset {
            m.auto_save = false;
        }
    }
    shown
}

pub(super) fn render_workbench_flags(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "win_zoom");
    }
    if matches_setting(
        q,
        "window.zoomLevel",
        &["zoom", "window.zoomlevel", "scale", "skalierung"],
    ) {
        let mut reset = false;
        let prev = m.ui_zoom_level;
        let modified = m.ui_zoom_level != 0;
        shown += setting_card(
            ui,
            "window.zoomLevel",
            m.strings.t("tr.window_zoom_level_ffe5d8"),
            m.strings.t("tr.adjust_the_ui_zoom_level_4_to_10_10_per_step_d43e3c"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut m.ui_zoom_level, -4..=10).suffix("x10%"));
                    if ui.small_button("100%").clicked() {
                        m.ui_zoom_level = 0;
                    }
                });
            },
        );
        if reset {
            m.ui_zoom_level = 0;
        }
        if m.ui_zoom_level != prev {
            apply_ui_zoom(ctx, m.ui_zoom_level);
        }
    }
    if matches_setting(
        q,
        "workbench.panelsAndStartup",
        &[
            "sidebar",
            "panels",
            "welcome",
            "seitenleiste",
            "willkommen",
            "chat",
        ],
    ) {
        let mut reset = false;
        let modified = !m.show_left_sidebar || !m.show_right_chat || !m.show_bottom_panel;
        let l1 = m.strings.t("tr.explorer_sidebar_38211b");
        let l2 = m.strings.t("tr.agent_chat_panel_8c89f4");
        let l3 = m.strings.t("tr.bottom_panel_53f204");
        let l4 = m
            .strings
            .t("tr.show_welcome_page_2ce5cc");
        shown += setting_card(
            ui,
            "workbench.panelsAndStartup",
            m.strings.t("tr.panels_startup_abb689"),
            m.strings.t("tr.toggle_primary_workbench_panels_and_welcome_page_v_bd70d2"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut m.show_left_sidebar, l1);
                    ui.checkbox(&mut m.show_right_chat, l2);
                    ui.checkbox(&mut m.show_bottom_panel, l3);
                    ui.checkbox(&mut m.welcome_active, l4);
                });
            },
        );
        if reset {
            m.show_left_sidebar = true;
            m.show_right_chat = true;
            m.show_bottom_panel = true;
        }
    }
    shown
}

#[allow(dead_code)]
pub(super) fn render_chat_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "chat.agent.quickFlags",
        &[
            "autocomplete",
            "context",
            "autopilot",
            "agent",
            "ki",
            "rollen",
        ],
    ) {
        let mut reset = false;
        let modified = !m.status_autocomplete || !m.attach_active_tab || m.auto_pilot;
        let l1 = m
            .strings
            .t("tr.status_bar_autocomplete_99153a");
        let l2 = m.strings.t("tr.attach_active_file_to_chat_76b56f");
        let l3 = m.strings.t("tr.agent_autopilot_auto_approve_525a60");
        shown += setting_card(
            ui,
            "chat.agent.quickFlags",
            m.strings
                .t("tr.chat_agent_behavior_7fbb02"),
            m.strings.t("tr.control_completion_popups_context_attachment_and_a_9f12d1"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.status_autocomplete, l1);
                ui.checkbox(&mut m.attach_active_tab, l2);
                if ui.checkbox(&mut m.auto_pilot, l3).changed() {
                    m.agent_mode = if m.auto_pilot { 2 } else { 1 };
                }
            },
        );
        if reset {
            m.status_autocomplete = true;
            m.attach_active_tab = true;
            m.auto_pilot = false;
            m.agent_mode = 1;
        }
    }
    shown
}

pub(super) fn render_ide_editor_options(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "editor.formattingAndView",
        &[
            "wordwrap",
            "word wrap",
            "wrap",
            "whitespace",
            "minimap",
            "format",
            "umbruch",
            "formatieren",
        ],
    ) {
        let mut reset = false;
        let mut word_wrap = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_word_wrap"))
                .unwrap_or(true)
        });
        let mut render_ws = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_render_whitespace"))
                .unwrap_or(false)
        });
        let mut minimap = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_minimap"))
                .unwrap_or(true)
        });
        let mut format_on_save = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_format_on_save"))
                .unwrap_or(false)
        });
        let modified = !word_wrap || render_ws || !minimap || format_on_save;
        let mut changed = false;
        let l1 = m.strings.t("tr.word_wrap_9a9f56");
        let l2 = m.strings.t("tr.render_whitespace_f1c764");
        let l3 = m.strings.t("tr.minimap_de15ff");
        let l4 = m.strings.t("tr.format_on_save_c9f000");
        shown += setting_card(
            ui,
            "editor.formattingAndView",
            m.strings.t("tr.editor_formatting_view_901cd1"),
            m.strings.t("tr.editor_preferences_persisted_in_settings_json_4aa045"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    changed |= ui.checkbox(&mut word_wrap, l1).changed();
                    changed |= ui.checkbox(&mut render_ws, l2).changed();
                    changed |= ui.checkbox(&mut minimap, l3).changed();
                    changed |= ui.checkbox(&mut format_on_save, l4).changed();
                });
            },
        );
        if reset {
            word_wrap = true;
            render_ws = false;
            minimap = true;
            format_on_save = false;
            changed = true;
        }
        if changed {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("cc_word_wrap"), word_wrap);
                m.word_wrap = word_wrap;
                d.insert_temp(egui::Id::new("cc_render_whitespace"), render_ws);
                d.insert_temp(egui::Id::new("cc_minimap"), minimap);
                d.insert_temp(egui::Id::new("cc_format_on_save"), format_on_save);
            });
        }
    }
    shown
}

#[allow(dead_code)]
pub(super) fn render_ide_terminal_options(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "terminal.integrated.fontSize",
        &["terminal", "font", "schrift", "shell"],
    ) {
        let mut reset = false;
        let mut term_font = ctx.data(|d| {
            d.get_temp::<f32>(egui::Id::new("cc_term_font_size"))
                .unwrap_or(13.0)
        });
        let modified = (term_font - 13.0).abs() > 0.05;
        let mut changed = false;
        shown += setting_card(
            ui,
            "terminal.integrated.fontSize",
            m.strings
                .t("tr.terminal_font_size_4f93e9"),
            m.strings.t("tr.integrated_terminal_font_size_in_pixels_fe56be"),
            modified,
            false,
            &mut reset,
            |ui| {
                changed = ui
                    .add(egui::Slider::new(&mut term_font, 10.0..=22.0).suffix(" px"))
                    .changed();
            },
        );
        if reset {
            term_font = 13.0;
            changed = true;
        }
        if changed {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_term_font_size"), term_font));
        }
    }
    shown
}
