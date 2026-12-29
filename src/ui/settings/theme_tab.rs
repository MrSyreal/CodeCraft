use super::widgets::{matches_setting, setting_card};
use crate::controller;
use crate::model::{CodeCraftModel, CustomThemeColors, LogoColorMode, ThemePreset};
use crate::ui::theme::ThemePalette;
use eframe::egui::{self, Color32, RichText, Rounding, Vec2};

pub(super) fn render_custom_palette(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);
    if !searching && cat != 2 {
        return 0;
    }
    let mut shown = 0usize;

    // 1. Basis-Design wählen
    if cat == 2 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "theme_preset");
    }
    if matches_setting(
        q,
        "theme.basePreset",
        &[
            "theme", "design", "dark", "light", "midnight", "contrast", "hell", "palette",
        ],
    ) {
        let mut reset = false;
        let mut chosen_preset: Option<ThemePreset> = None;
        let mut copy_to_custom = false;
        let mut reset_dark = false;
        let modified = m.theme_preset != ThemePreset::Dark;
        shown += setting_card(
            ui,
            "theme.basePreset",
            m.strings.tr("1. Choose Base Theme", "1. Basis-Design wählen"),
            m.strings.tr(
                "Switch instantly between built-in themes or activate your custom palette.",
                "Wechsle sofort zwischen den eingebauten Designs oder aktiviere deine eigene Farbpalette.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (preset, label) in [
                        (ThemePreset::Dark, "🌙 CodeCraft Dark"),
                        (ThemePreset::Midnight, "🌌 Midnight Blue"),
                        (ThemePreset::HighContrast, "⚡ High Contrast"),
                        (ThemePreset::Light, m.strings.tr("☀ Light", "☀ Hell")),
                        (ThemePreset::Custom, m.strings.tr("🎨 Custom", "🎨 Eigenes Design")),
                    ] {
                        if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                            chosen_preset = Some(preset);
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
                        copy_to_custom = true;
                    }
                    if ui
                        .button(m.strings.tr("Reset to Dark Default", "Auf Standard zurücksetzen"))
                        .clicked()
                    {
                        reset_dark = true;
                    }
                });
            },
        );
        if reset || reset_dark {
            m.custom_theme = CustomThemeColors::default();
            controller::apply_theme_preset(m, ctx, ThemePreset::Dark);
        } else if copy_to_custom {
            let pal = ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
            m.custom_theme = pal.to_custom_colors();
            controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
        } else if let Some(preset) = chosen_preset {
            controller::apply_theme_preset(m, ctx, preset);
        }
    }

    // 2. Schnellwahl Akzentfarbe
    if cat == 2 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "theme_accent");
    }
    if matches_setting(
        q,
        "theme.quickAccent",
        &["accent", "akzent", "color", "farbe", "theme", "design"],
    ) {
        let mut reset = false;
        let mut picked_accent: Option<[u8; 3]> = None;
        let def_accent = CustomThemeColors::default().accent;
        let modified = m.theme_preset == ThemePreset::Custom && m.custom_theme.accent != def_accent;
        shown += setting_card(
            ui,
            "theme.quickAccent",
            m.strings.tr("2. Quick Accent Color", "2. Schnellwahl Akzentfarbe"),
            m.strings.tr(
                "Click a swatch to immediately update buttons, active tabs, and highlights.",
                "Klicke auf einen Farbtupfer, um Buttons, aktive Tabs und Hervorhebungen sofort anzupassen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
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
                            picked_accent = Some(rgb);
                        }
                    }
                });
            },
        );
        if reset {
            m.custom_theme.accent = def_accent;
            controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
        } else if let Some(rgb) = picked_accent {
            if m.theme_preset != ThemePreset::Custom {
                let pal = ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
                m.custom_theme = pal.to_custom_colors();
            }
            m.custom_theme.accent = rgb;
            controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
        }
    }

    // 3. Bereiche einzeln anpassen
    if cat == 2 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "theme_areas");
    }
    if matches_setting(
        q,
        "theme.customAreas",
        &[
            "theme",
            "design",
            "color",
            "farbe",
            "palette",
            "custom",
            "background",
            "border",
        ],
    ) {
        let mut reset = false;
        let mut ct = m.custom_theme;
        let mut changed = false;
        let modified = ct != CustomThemeColors::default();
        shown += setting_card(
            ui,
            "theme.customAreas",
            m.strings.tr("3. Customize Areas", "3. Einzelne Bereiche anpassen"),
            m.strings.tr(
                "Fine-tune backgrounds, borders, and text colors. Changes apply live.",
                "Passe Hintergründe, Rahmen und Textfarben fein an. Änderungen werden live sichtbar.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                egui::Grid::new("custom_theme_areas_grid")
                    .num_columns(2)
                    .spacing([18.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(m.strings.tr("Sidebars, Menus & Top Bar", "Sidebars, Menüs & Kopfleiste"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_chrome).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Editor & Terminal Background", "Editor- & Terminal-Hintergrund"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_editor).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Inputs & Buttons", "Eingabefelder & Buttons"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_input).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Hover Highlight (Menus & Lists)", "Hover-Farbe (Menüs & Listen)"));
                        changed |= ui.color_edit_button_srgb(&mut ct.hover_bg).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Borders & Dividers", "Rahmen & Trennlinien"));
                        changed |= ui.color_edit_button_srgb(&mut ct.border).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Primary Text", "Haupttext"));
                        changed |= ui.color_edit_button_srgb(&mut ct.text_bright).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Secondary / Muted Text", "Sekundärer / Gedimmter Text"));
                        changed |= ui.color_edit_button_srgb(&mut ct.text_muted).changed();
                        ui.end_row();

                        ui.label(m.strings.tr("Accent Color", "Akzentfarbe"));
                        changed |= ui.color_edit_button_srgb(&mut ct.accent).changed();
                        ui.end_row();
                    });
                ui.add_space(6.0);
                changed |= ui
                    .checkbox(
                        &mut ct.is_light,
                        m.strings.tr(
                            "Light base mode (black text & light popups)",
                            "Helles Basis-Design (schwarze Schrift & helle Menüs)",
                        ),
                    )
                    .changed();
            },
        );
        if reset {
            m.custom_theme = CustomThemeColors::default();
            controller::apply_theme_preset(m, ctx, ThemePreset::Dark);
        } else if changed {
            m.custom_theme = ct;
            controller::apply_theme_preset(m, ctx, ThemePreset::Custom);
        }
    }

    // 4. Logo-Farbe (Willkommensseite)
    if cat == 2 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "theme_branding");
    }
    if matches_setting(
        q,
        "theme.welcomeLogoColor",
        &[
            "logo",
            "farbe",
            "color",
            "willkommen",
            "welcome",
            "akzent",
            "accent",
        ],
    ) {
        let mut reset = false;
        let mut mode_cur = m.logo_color_mode;
        let mut sec_col = m.logo_secondary_color;
        let mut acc_col = m.logo_custom_color;
        let mut logo_changed = false;
        let modified = mode_cur != LogoColorMode::Original;
        shown += setting_card(
            ui,
            "theme.welcomeLogoColor",
            m.strings.tr("4. Welcome Logo Color", "4. Logo-Farbe (Willkommensseite)"),
            m.strings.tr(
                "Keep the original CodeCraft blue, match your theme accent, or pick a custom color for the logo.",
                "Originales CodeCraft-Blau behalten, die Theme-Akzentfarbe übernehmen oder eine eigene Farbe wählen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (LogoColorMode::Original, m.strings.tr("Original", "Original")),
                        (LogoColorMode::Accent, m.strings.tr("Match Accent", "Akzentfarbe")),
                        (LogoColorMode::Custom, m.strings.tr("Custom Color", "Eigene Farbe")),
                    ] {
                        if ui.selectable_label(mode_cur == mode, label).clicked() {
                            mode_cur = mode;
                            logo_changed = true;
                        }
                    }
                });
                if mode_cur == LogoColorMode::Custom {
                    ui.add_space(6.0);
                    egui::Grid::new("logo_custom_colors_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(m.strings.tr(
                                "Logo Primary (Spider, \"Code\" & Subtitle):",
                                "Logo-Hauptfarbe (Spinne, „Code“ & Untertitel):",
                            ));
                            logo_changed |= ui.color_edit_button_srgb(&mut sec_col).changed();
                            ui.end_row();
                            ui.label(m.strings.tr("Logo Accent (\"Craft\"):", "Logo-Akzentfarbe („Craft“):"));
                            logo_changed |= ui.color_edit_button_srgb(&mut acc_col).changed();
                            ui.end_row();
                        });
                }
            },
        );
        if reset {
            m.logo_color_mode = LogoColorMode::Original;
            controller::rebuild_logo_textures(m, ctx);
        } else if logo_changed {
            m.logo_color_mode = mode_cur;
            m.logo_secondary_color = sec_col;
            m.logo_custom_color = acc_col;
            controller::rebuild_logo_textures(m, ctx);
        }
    }

    // 5. App-Icon-Farbe (Titelleiste)
    if matches_setting(
        q,
        "theme.appIconColor",
        &[
            "icon", "logo", "farbe", "color", "titel", "title", "akzent", "accent",
        ],
    ) {
        let mut reset = false;
        let mut mode_cur = m.icon_color_mode;
        let mut acc_col = m.icon_custom_color;
        let mut sec_col = m.icon_secondary_color;
        let mut icon_changed = false;
        let modified = mode_cur != LogoColorMode::Original;
        shown += setting_card(
            ui,
            "theme.appIconColor",
            m.strings.tr("5. App Icon Color (Title Bar)", "5. App-Icon-Farbe (Titelleiste)"),
            m.strings.tr(
                "Keep the original icon colors, match your theme accent, or pick custom colors.",
                "Originale Icon-Farben behalten, die Theme-Akzentfarbe übernehmen oder eigene Farben wählen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (LogoColorMode::Original, m.strings.tr("Original", "Original")),
                        (LogoColorMode::Accent, m.strings.tr("Match Accent", "Akzentfarbe")),
                        (LogoColorMode::Custom, m.strings.tr("Custom Color", "Eigene Farbe")),
                    ] {
                        if ui.selectable_label(mode_cur == mode, label).clicked() {
                            mode_cur = mode;
                            icon_changed = true;
                        }
                    }
                });
                if mode_cur == LogoColorMode::Custom {
                    ui.add_space(6.0);
                    egui::Grid::new("icon_custom_colors_grid")
                        .num_columns(2)
                        .spacing([12.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(m.strings.tr("Icon Accent (Main Color):", "Icon-Akzentfarbe (Hauptfarbe):"));
                            icon_changed |= ui.color_edit_button_srgb(&mut acc_col).changed();
                            ui.end_row();
                            ui.label(m.strings.tr("Icon Primary (Outline & Details):", "Icon-Grundfarbe (Kontur & Details):"));
                            icon_changed |= ui.color_edit_button_srgb(&mut sec_col).changed();
                            ui.end_row();
                        });
                }
            },
        );
        if reset {
            m.icon_color_mode = LogoColorMode::Original;
            controller::rebuild_icon_texture(m, ctx);
        } else if icon_changed {
            m.icon_color_mode = mode_cur;
            m.icon_custom_color = acc_col;
            m.icon_secondary_color = sec_col;
            controller::rebuild_icon_texture(m, ctx);
        }
    }

    shown
}
