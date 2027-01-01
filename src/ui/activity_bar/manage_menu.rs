use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use crate::controller;
use crate::model::{CodeCraftModel, LayoutDensity, ProfilePreset, SidebarMode, ThemePreset};
use crate::ui::menus::menu_item;

pub(super) fn render_gear_button(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
        ui.add_space(4.0);
        let pal = crate::ui::theme::current(ctx);
        ui.scope(|ui| {
            let v = &mut ui.style_mut().visuals.widgets;
            v.inactive.weak_bg_fill = Color32::TRANSPARENT;
            v.inactive.bg_fill = Color32::TRANSPARENT;
            v.inactive.bg_stroke = Stroke::NONE;
            v.inactive.rounding = Rounding::same(4.0);

            v.hovered.weak_bg_fill = pal.hover_bg;
            v.hovered.bg_fill = pal.hover_bg;
            v.hovered.bg_stroke = Stroke::NONE;
            v.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_bright);
            v.hovered.rounding = Rounding::same(4.0);

            v.open.weak_bg_fill = pal.hover_bg;
            v.open.bg_fill = pal.hover_bg;
            v.open.bg_stroke = Stroke::NONE;
            v.open.fg_stroke = Stroke::new(1.0_f32, pal.text_bright);
            v.open.rounding = Rounding::same(4.0);

            ui.spacing_mut().button_padding = Vec2::new(8.0, 6.0);

            ui.menu_button(
                RichText::new("⚙").size(19.0).color(pal.text_muted),
                |ui| render_manage_items(ui, ctx, m),
            )
            .response
            .on_hover_text(m.strings.t("tr.manage_34e34c"));
        });
    });
}

fn render_manage_items(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(250.0);

    if menu_item(
        ui,
        m.strings.t("tr.command_palette_3fad3a"),
        m.strings.t("tr.ctrl_shift_p_7703be"),
    ) {
        m.show_palette = true;
        m.palette_query.clear();
        ui.close_menu();
    }

    ui.menu_button(m.strings.t("tr.profiles_d0f251"), |ui| {
        for (preset, label) in [
            (ProfilePreset::Default, m.strings.t("tr.default_7a1920")),
            (ProfilePreset::Focus, m.strings.t("tr.focus_minimal_1be9d0")),
            (ProfilePreset::AiFirst, m.strings.t("tr.ai_first_5dcec1")),
        ] {
            if ui.selectable_label(m.active_profile == preset, label).clicked() {
                controller::apply_profile(m, ctx, preset);
                ui.close_menu();
            }
        }
    });

    if menu_item(
        ui,
        m.strings.t("tr.settings_f4f707"),
        m.strings.t("tr.ctrl_30ec8d"),
    ) {
        m.show_settings = true;
        ui.close_menu();
    }

    ui.menu_button(m.strings.t("tr.quick_language_783409"), |ui| {
        ui.label(m.strings.t("tr.language_0885f0"));
        let locales = crate::i18n::Strings::available_locales();
        let mut chosen_code: Option<String> = None;
        for (code, name) in &locales {
            let selected = m.strings.locale_code == *code;
            if ui
                .selectable_label(selected, format!("{name} ({code})"))
                .clicked()
                && !selected
            {
                chosen_code = Some(code.clone());
            }
        }
        if let Some(code) = chosen_code {
            m.strings.set_locale_code(&code);
        }
    });

    if menu_item(
        ui,
        m.strings.t("tr.extensions_5e2f5f"),
        m.strings.t("tr.ctrl_shift_x_f7cb12"),
    ) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
        if !m.ext_initial_loaded {
            m.ext_initial_loaded = true;
            controller::search_openvsx(m);
        }
        ui.close_menu();
    }

    if menu_item(
        ui,
        m.strings.t("tr.keyboard_shortcuts_5f405e"),
        m.strings.t("tr.ctrl_k_ctrl_s_30bd33"),
    ) {
        controller::help_open_shortcuts_ref(m);
        ui.close_menu();
    }

    if menu_item(ui, m.strings.t("tr.snippets_b2accf"), "") {
        controller::open_or_create_user_snippets(m, ctx);
        ui.close_menu();
    }

    if menu_item(ui, m.strings.t("tr.tasks_ef6155"), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
        ui.close_menu();
    }

    ui.menu_button(m.strings.t("tr.themes_83915d"), |ui| {
        for (preset, label) in [
            (ThemePreset::Dark, m.strings.t("tr.codecraft_dark_default_9d43c3")),
            (ThemePreset::Midnight, "Midnight Blue"),
            (ThemePreset::HighContrast, m.strings.t("tr.high_contrast_f5afc1")),
            (ThemePreset::Light, m.strings.t("tr.light_9914a0")),
            (ThemePreset::Custom, m.strings.t("tr.custom_palette_57b182")),
        ] {
            if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                controller::apply_theme_preset(m, ctx, preset);
                ui.close_menu();
            }
        }
        ui.separator();
        if ui.button(m.strings.t("tr.customize_colors_aecbdf")).clicked() {
            m.show_settings = true;
            m.settings_category = 2;
            m.settings_search.clear();
            ui.close_menu();
        }
    });

    ui.menu_button(m.strings.t("tr.layout_density_dcf451"), |ui| {
        for (density, label) in [
            (LayoutDensity::Default, m.strings.t("tr.default_7a1920")),
            (LayoutDensity::Compact, m.strings.t("tr.compact_b1fe2c")),
        ] {
            if ui.selectable_label(m.layout_density == density, label).clicked() {
                controller::apply_layout_density(m, ctx, density);
                ui.close_menu();
            }
        }
    });

    ui.separator();

    let sync_label = if m.settings_sync_enabled {
        m.strings.t("tr.settings_sync_active_ae0cca")
    } else {
        m.strings.t("tr.sign_in_to_settings_sync_5b05bf")
    };
    if menu_item(ui, sync_label, "") {
        m.show_settings_sync = true;
        ui.close_menu();
    }

    ui.separator();

    if menu_item(
        ui,
        m.strings.t("tr.check_for_updates_68876d"),
        "",
    ) {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/releases");
        m.status_message = m
            .strings
            .t("tr.current_version_codecraft_v0_1_0_945c62")
            .to_string();
        ui.close_menu();
    }
}
