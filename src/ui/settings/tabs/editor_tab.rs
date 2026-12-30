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
            m.strings.tr("Display Language", "Anzeigesprache"),
            m.strings.tr(
                "Controls the language of the CodeCraft user interface. Changes are applied immediately.",
                "Steuert die Sprache der CodeCraft-Benutzeroberfläche. Änderungen werden sofort angewendet.",
            ),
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
            ThemePreset::HighContrast => m.strings.tr("High Contrast", "Hoher Kontrast"),
            ThemePreset::Light => m.strings.tr("Light", "Hell"),
            ThemePreset::Custom => m.strings.tr("Custom Palette", "Eigene Farbpalette"),
        };
        let mut chosen_preset: Option<ThemePreset> = None;
        shown += setting_card(
            ui,
            "workbench.colorTheme",
            m.strings.tr("Color Theme", "Farbdesign"),
            m.strings.tr(
                "Specifies the color theme used in the workbench and editor.",
                "Legt das Farbdesign für Workbench und Editor fest.",
            ),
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
                                m.strings.tr("High Contrast", "Hoher Kontrast"),
                            ),
                            (ThemePreset::Light, m.strings.tr("Light", "Hell")),
                            (
                                ThemePreset::Custom,
                                m.strings.tr("Custom Palette", "Eigene Farbpalette"),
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
            m.strings.tr("Layout Density", "Layoutdichte"),
            m.strings.tr(
                "Switch between default and compact UI spacing.",
                "Wechselt zwischen Standard- und kompakten Abständen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .selectable_label(
                            m.layout_density == LayoutDensity::Default,
                            m.strings.tr("Default", "Standard"),
                        )
                        .clicked()
                    {
                        chosen_density = Some(LayoutDensity::Default);
                    }
                    if ui
                        .selectable_label(
                            m.layout_density == LayoutDensity::Compact,
                            m.strings.tr("Compact", "Kompakt"),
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
            .tr("Enable autocomplete popup", "Autocomplete-Popup aktivieren");
        shown += setting_card(
            ui,
            "editor.autocompletePopup",
            m.strings.tr("Autocomplete Popup", "Autocomplete-Popup"),
            m.strings.tr(
                "Show inline code completion suggestions while typing.",
                "Zeigt beim Tippen automatisch Code-Vervollständigungen an.",
            ),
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
        let tab_lbl = m.strings.tr("Tab Size:", "Tab-Breite:");
        let font_lbl = m.strings.tr("Font Size:", "Schriftgröße:");
        shown += setting_card(
            ui,
            "editor.tabAndFontSize",
            m.strings
                .tr("Tab Size & Font Size", "Tab-Breite & Schriftgröße"),
            m.strings.tr(
                "Number of spaces per tab and editor font size in pixels.",
                "Anzahl Leerzeichen pro Tab sowie Schriftgröße im Editor in Pixeln.",
            ),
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
            .tr("Auto Closing Brackets", "Klammern automatisch schließen");
        let si_lbl = m.strings.tr("Smart Indent", "Intelligentes Einrücken");
        shown += setting_card(
            ui,
            "editor.autoPairsAndIndent",
            m.strings.tr("Auto Closing Brackets & Smart Indent", "Klammern schließen & Smart Indent"),
            m.strings.tr(
                "Automatically close brackets/quotes and preserve indentation on new lines.",
                "Schließt Klammern/Anführungszeichen automatisch und erhält die Einrückung bei neuen Zeilen.",
            ),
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
