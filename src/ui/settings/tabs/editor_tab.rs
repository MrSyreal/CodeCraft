use super::widgets::{matches_setting, setting_card};
use crate::controller;
use crate::model::{CodeCraftModel, LayoutDensity, ThemePreset};
use eframe::egui;

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);

    // 1. Display Language (Commonly Used / Search)
    if cat == 0 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "common_ui");
    }
    if (searching || cat == 0)
        && matches_setting(
            q,
            "workbench.language",
            &["language", "sprache", "english", "deutsch"],
        )
    {
        let mut reset = false;
        let locales = crate::i18n::Strings::available_locales();
        let current_label = locales
            .iter()
            .find(|(code, _)| code == &m.strings.locale_code)
            .map(|(code, name)| format!("{name} ({code})"))
            .unwrap_or_else(|| m.strings.locale_code.to_uppercase());
        let mut chosen_code: Option<String> = None;
        shown += setting_card(
            ui,
            "workbench.language",
            m.strings.t("tr.display_language_6823a5"),
            m.strings.t("tr.controls_the_language_of_the_codecraft_user_interf_f3ddf4"),
            false,
            false,
            &mut reset,
            |ui| {
                egui::ComboBox::from_id_salt("settings_window_language")
                    .selected_text(&current_label)
                    .show_ui(ui, |ui| {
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
                    });
            },
        );
        if let Some(code) = chosen_code {
            m.strings.set_locale_code(&code);
        }
    }

    // 2. Color Theme (Commonly Used / Search)
    if (searching || cat == 0)
        && matches_setting(
            q,
            "workbench.colorTheme",
            &["theme", "design", "dark", "light", "midnight", "contrast"],
        )
    {
        let mut reset = false;
        let modified = m.theme_preset != ThemePreset::Dark;
        let current_label = match m.theme_preset {
            ThemePreset::Dark => "CodeCraft Dark",
            ThemePreset::Midnight => "Midnight Blue",
            ThemePreset::HighContrast => m.strings.t("tr.high_contrast_f5afc1"),
            ThemePreset::Light => m.strings.t("tr.light_9914a0"),
            ThemePreset::Custom => m.strings.t("tr.custom_palette_57b182"),
        };
        let mut chosen_preset: Option<ThemePreset> = None;
        shown += setting_card(
            ui,
            "workbench.colorTheme",
            m.strings.t("tr.color_theme_5f0328"),
            m.strings.t("tr.specifies_the_color_theme_used_in_the_workbench_an_68bcaa"),
            modified,
            false,
            &mut reset,
            |ui| {
                egui::ComboBox::from_id_salt("settings_theme_preset")
                    .selected_text(current_label)
                    .show_ui(ui, |ui| {
                        for (preset, label) in [
                            (ThemePreset::Dark, "CodeCraft Dark"),
                            (ThemePreset::Midnight, "Midnight Blue"),
                            (
                                ThemePreset::HighContrast,
                                m.strings.t("tr.high_contrast_f5afc1"),
                            ),
                            (ThemePreset::Light, m.strings.t("tr.light_9914a0")),
                            (
                                ThemePreset::Custom,
                                m.strings.t("tr.custom_palette_57b182"),
                            ),
                        ] {
                            if ui
                                .selectable_label(m.theme_preset == preset, label)
                                .clicked()
                            {
                                chosen_preset = Some(preset);
                            }
                        }
                    });
            },
        );
        if reset {
            controller::apply_theme_preset(m, ctx, ThemePreset::Dark);
        } else if let Some(preset) = chosen_preset {
            controller::apply_theme_preset(m, ctx, preset);
        }
    }

    // 3. Layout Density (Commonly Used / Search)
    if (searching || cat == 0)
        && matches_setting(
            q,
            "workbench.layoutDensity",
            &["density", "layout", "compact", "dichte", "kompakt"],
        )
    {
        let mut reset = false;
        let modified = m.layout_density != LayoutDensity::Default;
        let mut chosen_density: Option<LayoutDensity> = None;
        shown += setting_card(
            ui,
            "workbench.layoutDensity",
            m.strings.t("tr.layout_density_dcf451"),
            m.strings.t("tr.switch_between_default_and_compact_ui_spacing_f58e3f"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            m.layout_density == LayoutDensity::Default,
                            m.strings.t("tr.default_7a1920"),
                        )
                        .clicked()
                    {
                        chosen_density = Some(LayoutDensity::Default);
                    }
                    if ui
                        .selectable_label(
                            m.layout_density == LayoutDensity::Compact,
                            m.strings.t("tr.compact_b1fe2c"),
                        )
                        .clicked()
                    {
                        chosen_density = Some(LayoutDensity::Compact);
                    }
                });
            },
        );
        if reset {
            controller::apply_layout_density(m, ctx, LayoutDensity::Default);
        } else if let Some(density) = chosen_density {
            controller::apply_layout_density(m, ctx, density);
        }
    }

    // 4. Autocomplete (Commonly Used & Text Editor)
    if cat == 0 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "common_editor");
    }
    if matches_setting(
        q,
        "editor.autocompletePopup",
        &["autocomplete", "completion", "intellisense", "vorschläge"],
    ) {
        let mut reset = false;
        let modified = !m.status_autocomplete;
        let lbl = m
            .strings
            .t("tr.enable_autocomplete_popup_5a6116");
        shown += setting_card(
            ui,
            "editor.autocompletePopup",
            m.strings.t("tr.autocomplete_popup_566efd"),
            m.strings.t("tr.show_inline_code_completion_suggestions_while_typi_bfaed5"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.status_autocomplete, lbl);
            },
        );
        if reset {
            m.status_autocomplete = true;
        }
    }

    // 5. Tab Size & Font Size (Text Editor / Commonly Used)
    if matches_setting(
        q,
        "editor.tabAndFontSize",
        &[
            "tab", "indent", "font", "size", "schrift", "größe", "editor",
        ],
    ) {
        let mut reset = false;
        let mut tab_size: usize =
            ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_tab_size"), 4usize));
        let mut font_size: f32 =
            ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_font_size"), 13.5_f32));
        let modified = tab_size != 4 || (font_size - 13.5).abs() > 0.05;
        let tab_lbl = m.strings.t("tr.tab_size_6b7e65");
        let font_lbl = m.strings.t("tr.font_size_d2f526");
        shown += setting_card(
            ui,
            "editor.tabAndFontSize",
            m.strings
                .t("tr.tab_size_font_size_53c1a0"),
            m.strings.t("tr.number_of_spaces_per_tab_and_editor_font_size_in_p_20fbf5"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(tab_lbl);
                    ui.add(egui::Slider::new(&mut tab_size, 2..=8).suffix(" spaces"));
                });
                ui.horizontal(|ui| {
                    ui.label(font_lbl);
                    ui.add(egui::Slider::new(&mut font_size, 10.0..=24.0).suffix(" px"));
                });
            },
        );
        if reset {
            tab_size = 4;
            font_size = 13.5;
        }
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("cc_tab_size"), tab_size);
            super::prefs::set_live_tab_size(tab_size);
            d.insert_temp(egui::Id::new("cc_font_size"), font_size);
        });
    }

    // 6. Auto Closing Brackets & Smart Indent (Text Editor)
    if (searching || cat == 1)
        && matches_setting(
            q,
            "editor.autoPairsAndIndent",
            &["bracket", "pairs", "klammer", "indent", "einrückung"],
        )
    {
        let mut reset = false;
        let mut auto_pairs: bool =
            ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_auto_pairs"), true));
        let mut smart_indent: bool =
            ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_smart_indent"), true));
        let modified = !auto_pairs || !smart_indent;
        let ap_lbl = m
            .strings
            .t("tr.auto_closing_brackets_678588");
        let si_lbl = m.strings.t("tr.smart_indent_30c382");
        shown += setting_card(
            ui,
            "editor.autoPairsAndIndent",
            m.strings.t("tr.auto_closing_brackets_smart_indent_24e77b"),
            m.strings.t("tr.automatically_close_brackets_quotes_and_preserve_i_6cd299"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut auto_pairs, ap_lbl);
                ui.checkbox(&mut smart_indent, si_lbl);
            },
        );
        if reset {
            auto_pairs = true;
            smart_indent = true;
        }
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("cc_auto_pairs"), auto_pairs);
            d.insert_temp(egui::Id::new("cc_smart_indent"), smart_indent);
        });
    }

    shown += super::render_ide_editor_options(ui, ctx, m, q);
    shown
}
