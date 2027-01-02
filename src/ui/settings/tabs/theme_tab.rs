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
            m.strings.t("tr.1_choose_base_theme_61f7e4"),
            m.strings.t("tr.switch_instantly_between_built_in_themes_or_activa_024741"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (preset, label) in [
                        (ThemePreset::Dark, "🌙 CodeCraft Dark"),
                        (ThemePreset::Midnight, "🌌 Midnight Blue"),
                        (ThemePreset::HighContrast, "⚡ High Contrast"),
                        (ThemePreset::Light, m.strings.t("tr.light_2eb756")),
                        (ThemePreset::Custom, m.strings.t("tr.custom_78bb47")),
                    ] {
                        if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                            chosen_preset = Some(preset);
                        }
                    }
                });
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(m.strings.t("tr.use_current_theme_as_starting_point_for_custom_e75cb2"))
                        .clicked()
                    {
                        copy_to_custom = true;
                    }
                    if ui
                        .button(m.strings.t("tr.reset_to_dark_default_ae0cf3"))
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
            m.strings.t("tr.2_quick_accent_color_a13bda"),
            m.strings.t("tr.click_a_swatch_to_immediately_update_buttons_activ_e65fa5"),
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
            m.strings.t("tr.3_customize_areas_f61628"),
            m.strings.t("tr.fine_tune_backgrounds_borders_and_text_colors_chan_bb44ef"),
            modified,
            false,
            &mut reset,
            |ui| {
                egui::Grid::new("custom_theme_areas_grid")
                    .num_columns(2)
                    .spacing([18.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(m.strings.t("tr.sidebars_menus_top_bar_f08454"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_chrome).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.editor_terminal_background_7a3575"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_editor).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.inputs_buttons_538538"));
                        changed |= ui.color_edit_button_srgb(&mut ct.bg_input).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.hover_highlight_menus_lists_7c149a"));
                        changed |= ui.color_edit_button_srgb(&mut ct.hover_bg).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.borders_dividers_a662a8"));
                        changed |= ui.color_edit_button_srgb(&mut ct.border).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.primary_text_ca8ca8"));
                        changed |= ui.color_edit_button_srgb(&mut ct.text_bright).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.secondary_muted_text_c93b06"));
                        changed |= ui.color_edit_button_srgb(&mut ct.text_muted).changed();
                        ui.end_row();

                        ui.label(m.strings.t("tr.accent_color_c2dff2"));
                        changed |= ui.color_edit_button_srgb(&mut ct.accent).changed();
                        ui.end_row();
                    });
                ui.add_space(6.0);
                changed |= ui
                    .checkbox(
                        &mut ct.is_light,
                        m.strings.t("tr.light_base_mode_black_text_light_popups_390227"),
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
            m.strings.t("tr.4_welcome_logo_color_2b3b72"),
            m.strings.t("tr.keep_the_original_codecraft_blue_match_your_theme__8dfe3b"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (LogoColorMode::Original, m.strings.t("tr.original_0a52da")),
                        (LogoColorMode::Accent, m.strings.t("tr.match_accent_bf4e3e")),
                        (LogoColorMode::Custom, m.strings.t("tr.custom_color_fc18f1")),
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
                            ui.label(m.strings.t("tr.logo_primary_spider_code_subtitle_475584"));
                            logo_changed |= ui.color_edit_button_srgb(&mut sec_col).changed();
                            ui.end_row();
                            ui.label(m.strings.t("tr.logo_accent_craft_8ef2e7"));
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
            m.strings.t("tr.5_app_icon_color_title_bar_2bc86f"),
            m.strings.t("tr.keep_the_original_icon_colors_match_your_theme_acc_e7209e"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (mode, label) in [
                        (LogoColorMode::Original, m.strings.t("tr.original_0a52da")),
                        (LogoColorMode::Accent, m.strings.t("tr.match_accent_bf4e3e")),
                        (LogoColorMode::Custom, m.strings.t("tr.custom_color_fc18f1")),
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
                            ui.label(m.strings.t("tr.icon_accent_main_color_3d69e6"));
                            icon_changed |= ui.color_edit_button_srgb(&mut acc_col).changed();
                            ui.end_row();
                            ui.label(m.strings.t("tr.icon_primary_outline_details_1598bb"));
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
