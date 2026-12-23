use eframe::egui::{self, Color32, RichText, Rounding, Vec2};
use crate::controller;
use crate::model::{CodeCraftModel, ThemePreset};
use crate::ui::theme::ThemePalette;
use super::{matches_query, setting_header};

pub(super) fn render_custom_palette(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    if !(!q.is_empty() || cat == 2)
        || !matches_query(q, &["theme", "design", "color", "farbe", "palette", "custom", "hell", "dark"])
    {
        return 0;
    }

    // 1. Basis-Design wählen
    setting_header(
        ui,
        m.strings.tr("1. Choose Base Theme", "1. Basis-Design wählen"),
        m.strings.tr(
            "Switch instantly between built-in themes or activate your custom palette.",
            "Wechsle sofort zwischen den eingebauten Designs oder aktiviere deine eigene Farbpalette.",
        ),
    );
    ui.horizontal_wrapped(|ui| {
        for (preset, label) in [
            (ThemePreset::Dark, "🌙 CodeCraft Dark"),
            (ThemePreset::Midnight, "🌌 Midnight Blue"),
            (ThemePreset::HighContrast, "⚡ High Contrast"),
            (ThemePreset::Light, m.strings.tr("☀ Light", "☀ Hell")),
            (ThemePreset::Custom, m.strings.tr("🎨 Custom", "🎨 Eigenes Design")),
        ] {
            if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                controller::apply_theme_preset(m, ctx, preset);
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(m.strings.tr(
                "Use current theme as starting point for Custom",
                "Aktuelles Design als Vorlage für Eigenes Design übernehmen",
            ))
            .clicked()
        {
            let pal = ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
            m.custom_theme = pal.to_custom_colors();
            controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
        }
        if ui
            .button(m.strings.tr("Reset to Dark Default", "Auf Standard zurücksetzen"))
            .clicked()
        {
            m.custom_theme = crate::model::CustomThemeColors::default();
            controller::apply_theme_preset(m, ctx, ThemePreset::Dark);
        }
    });

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);

    // 2. Schnellwahl Akzentfarbe
    setting_header(
        ui,
        m.strings.tr("2. Quick Accent Color", "2. Schnellwahl Akzentfarbe"),
        m.strings.tr(
            "Click a swatch to immediately update buttons, active tabs, and highlights.",
            "Klicke auf einen Farbtupfer, um Buttons, aktive Tabs und Hervorhebungen sofort anzupassen.",
        ),
    );
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        for (name, rgb) in [
            ("Blau", [0u8, 120, 212]),
            ("Cyan", [0, 155, 195]),
            ("Smaragd", [16, 150, 96]),
            ("Violett", [124, 77, 255]),
            ("Bernstein", [214, 130, 18]),
            ("Koralle", [215, 72, 92]),
        ] {
            let btn = egui::Button::new(RichText::new(name).color(Color32::WHITE).size(11.5))
                .fill(Color32::from_rgb(rgb[0], rgb[1], rgb[2]))
                .rounding(Rounding::same(4.0))
                .min_size(Vec2::new(72.0, 24.0));
            if ui.add(btn).clicked() {
                if m.theme_preset != ThemePreset::Custom {
                    let pal = ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
                    m.custom_theme = pal.to_custom_colors();
                }
                m.custom_theme.accent = rgb;
                changed = true;
            }
        }
    });

    ui.add_space(14.0);
    ui.separator();
    ui.add_space(8.0);

    // 3. Bereiche einzeln anpassen
    setting_header(
        ui,
        m.strings.tr("3. Customize Areas", "3. Einzelne Bereiche anpassen"),
        m.strings.tr(
            "Fine-tune backgrounds, borders, and text colors. Changes apply live.",
            "Passe Hintergründe, Rahmen und Textfarben fein an. Änderungen werden live sichtbar.",
        ),
    );

    egui::Grid::new("custom_theme_areas_grid")
        .num_columns(2)
        .spacing([18.0, 8.0])
        .show(ui, |ui| {
            ui.label(m.strings.tr("Sidebars, Menus & Top Bar", "Sidebars, Menüs & Kopfleiste"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.bg_chrome).changed();
            ui.end_row();

            ui.label(m.strings.tr("Editor & Terminal Background", "Editor- & Terminal-Hintergrund"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.bg_editor).changed();
            ui.end_row();

            ui.label(m.strings.tr("Inputs & Buttons", "Eingabefelder & Buttons"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.bg_input).changed();
            ui.end_row();

            ui.label(m.strings.tr("Hover Highlight (Menus & Lists)", "Hover-Farbe (Menüs & Listen)"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.hover_bg).changed();
            ui.end_row();

            ui.label(m.strings.tr("Borders & Dividers", "Rahmen & Trennlinien"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.border).changed();
            ui.end_row();

            ui.label(m.strings.tr("Primary Text", "Haupttext"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.text_bright).changed();
            ui.end_row();

            ui.label(m.strings.tr("Secondary / Muted Text", "Sekundärer / Gedimmter Text"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.text_muted).changed();
            ui.end_row();

            ui.label(m.strings.tr("Accent Color", "Akzentfarbe"));
            changed |= ui.color_edit_button_srgb(&mut m.custom_theme.accent).changed();
            ui.end_row();
        });

    ui.add_space(6.0);
    changed |= ui
        .checkbox(
            &mut m.custom_theme.is_light,
            m.strings.tr("Light base mode (black text & light popups)", "Helles Basis-Design (schwarze Schrift & helle Menüs)"),
        )
        .changed();

    if changed {
        controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
    }

    ui.add_space(14.0);
    if super::matches_query(q, &["logo", "farbe", "color", "willkommen", "welcome", "akzent", "accent"]) {
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        super::setting_header(
            ui,
            m.strings.tr("4. Welcome Logo Color", "4. Logo-Farbe (Willkommensseite)"),
            m.strings.tr(
                "Keep the original CodeCraft blue, match your theme accent, or pick a custom color for the logo.",
                "Originales CodeCraft-Blau behalten, die Theme-Akzentfarbe übernehmen oder eine eigene Farbe wählen.",
            ),
        );
        let mut logo_changed = false;
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (crate::model::LogoColorMode::Original, m.strings.tr("Original", "Original")),
                (crate::model::LogoColorMode::Accent, m.strings.tr("Match Accent", "Akzentfarbe")),
                (crate::model::LogoColorMode::Custom, m.strings.tr("Custom Color", "Eigene Farbe")),
            ] {
                if ui.selectable_label(m.logo_color_mode == mode, label).clicked() {
                    m.logo_color_mode = mode;
                    logo_changed = true;
                }
            }
        });
        if m.logo_color_mode == crate::model::LogoColorMode::Custom {
            ui.add_space(6.0);
            egui::Grid::new("logo_custom_colors_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(m.strings.tr(
                        "Logo Primary (Spider, \"Code\" & Subtitle):",
                        "Logo-Hauptfarbe (Spinne, „Code“ & Untertitel):",
                    ));
                    if ui.color_edit_button_srgb(&mut m.logo_secondary_color).changed() {
                        logo_changed = true;
                    }
                    ui.end_row();
                    ui.label(m.strings.tr(
                        "Logo Accent (\"Craft\"):",
                        "Logo-Akzentfarbe („Craft“):",
                    ));
                    if ui.color_edit_button_srgb(&mut m.logo_custom_color).changed() {
                        logo_changed = true;
                    }
                    ui.end_row();
                });
        }
        if logo_changed {
            controller::rebuild_logo_textures(m, ctx);
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        super::setting_header(
            ui,
            m.strings.tr("5. App Icon Color (Title Bar)", "5. App-Icon-Farbe (Titelleiste)"),
            m.strings.tr(
                "Keep the original icon colors, match your theme accent, or pick custom colors.",
                "Originale Icon-Farben behalten, die Theme-Akzentfarbe übernehmen oder eigene Farben wählen.",
            ),
        );
        let mut icon_changed = false;
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (crate::model::LogoColorMode::Original, m.strings.tr("Original", "Original")),
                (crate::model::LogoColorMode::Accent, m.strings.tr("Match Accent", "Akzentfarbe")),
                (crate::model::LogoColorMode::Custom, m.strings.tr("Custom Color", "Eigene Farbe")),
            ] {
                if ui.selectable_label(m.icon_color_mode == mode, label).clicked() {
                    m.icon_color_mode = mode;
                    icon_changed = true;
                }
            }
        });
        if m.icon_color_mode == crate::model::LogoColorMode::Custom {
            ui.add_space(6.0);
            egui::Grid::new("icon_custom_colors_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(m.strings.tr("Icon Accent (Main Color):", "Icon-Akzentfarbe (Hauptfarbe):"));
                    if ui.color_edit_button_srgb(&mut m.icon_custom_color).changed() {
                        icon_changed = true;
                    }
                    ui.end_row();
                    ui.label(m.strings.tr("Icon Primary (Outline & Details):", "Icon-Grundfarbe (Kontur & Details):"));
                    if ui.color_edit_button_srgb(&mut m.icon_secondary_color).changed() {
                        icon_changed = true;
                    }
                    ui.end_row();
                });
        }
        if icon_changed {
            controller::rebuild_icon_texture(m, ctx);
        }
    }

    1
}
