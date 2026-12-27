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
            .on_hover_text(m.strings.tr("Manage", "Verwalten"));
        });
    });
}

fn render_manage_items(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(250.0);

    if menu_item(
        ui,
        m.strings.tr("Command Palette...", "Befehlspalette..."),
        m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P"),
    ) {
        m.show_palette = true;
        m.palette_query.clear();
        ui.close_menu();
    }

    ui.menu_button(m.strings.tr("Profiles", "Profile"), |ui| {
        for (preset, label) in [
            (ProfilePreset::Default, m.strings.tr("Default", "Standard")),
            (ProfilePreset::Focus, m.strings.tr("Focus (Minimal)", "Fokus (Minimal)")),
            (ProfilePreset::AiFirst, m.strings.tr("AI-First", "KI-Fokus")),
        ] {
            if ui.selectable_label(m.active_profile == preset, label).clicked() {
                controller::apply_profile(m, ctx, preset);
                ui.close_menu();
            }
        }
    });

    if menu_item(
        ui,
        m.strings.tr("Settings", "Einstellungen"),
        m.strings.tr("CTRL+,", "STRG+,"),
    ) {
        m.show_settings = true;
        ui.close_menu();
    }

    ui.menu_button(m.strings.tr("Quick Language", "Schnellwahl Sprache"), |ui| {
        ui.label(m.strings.tr("Language:", "Sprache:"));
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
        m.strings.tr("Extensions", "Erweiterungen"),
        m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X"),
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
        m.strings.tr("Keyboard Shortcuts", "Tastenkombinationen"),
        m.strings.tr("CTRL+K CTRL+S", "STRG+K STRG+S"),
    ) {
        controller::help_open_shortcuts_ref(m);
        ui.close_menu();
    }

    if menu_item(ui, m.strings.tr("Snippets", "Codeausschnitte"), "") {
        controller::open_or_create_user_snippets(m, ctx);
        ui.close_menu();
    }

    if menu_item(ui, m.strings.tr("Tasks", "Aufgaben"), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
        ui.close_menu();
    }

    ui.menu_button(m.strings.tr("Themes", "Designs"), |ui| {
        for (preset, label) in [
            (ThemePreset::Dark, m.strings.tr("CodeCraft Dark (Default)", "CodeCraft Dark (Standard)")),
            (ThemePreset::Midnight, "Midnight Blue"),
            (ThemePreset::HighContrast, m.strings.tr("High Contrast", "Hoher Kontrast")),
            (ThemePreset::Light, m.strings.tr("Light", "Hell")),
            (ThemePreset::Custom, m.strings.tr("Custom Palette", "Eigene Farbpalette")),
        ] {
            if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                controller::apply_theme_preset(m, ctx, preset);
                ui.close_menu();
            }
        }
        ui.separator();
        if ui.button(m.strings.tr("🎨 Customize Colors...", "🎨 Farbpalette anpassen...")).clicked() {
            m.show_settings = true;
            m.settings_category = 2;
            m.settings_search.clear();
            ui.close_menu();
        }
    });

    ui.menu_button(m.strings.tr("Layout Density", "Layoutdichte"), |ui| {
        for (density, label) in [
            (LayoutDensity::Default, m.strings.tr("Default", "Standard")),
            (LayoutDensity::Compact, m.strings.tr("Compact", "Kompakt")),
        ] {
            if ui.selectable_label(m.layout_density == density, label).clicked() {
                controller::apply_layout_density(m, ctx, density);
                ui.close_menu();
            }
        }
    });

    ui.separator();

    let sync_label = if m.settings_sync_enabled {
        m.strings.tr("Settings Sync (Active)", "Einstellungssynchronisierung (Aktiv)")
    } else {
        m.strings.tr("Sign in to Settings Sync", "Bei Einstellungssynchronisierung anmelden")
    };
    if menu_item(ui, sync_label, "") {
        m.show_settings_sync = true;
        ui.close_menu();
    }

    ui.separator();

    if menu_item(
        ui,
        m.strings.tr("Check for Updates...", "Nach Aktualisierungen suchen..."),
        "",
    ) {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/releases");
        m.status_message = m
            .strings
            .tr("Current version: CodeCraft v0.1.0", "Aktuelle Version: CodeCraft v0.1.0")
            .to_string();
        ui.close_menu();
    }
}
