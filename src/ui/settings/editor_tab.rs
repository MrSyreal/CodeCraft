use eframe::egui;
use crate::controller;
use crate::model::{CodeCraftModel, LayoutDensity, ThemePreset};
use super::{matches_query, setting_header};

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;

    // 1. Display Language (Commonly Used / Search)
    if (!q.is_empty() || cat == 0) && matches_query(q, &["language", "sprache", "english", "deutsch"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Display Language", "Anzeigesprache"),
            m.strings.tr(
                "Controls the language of the CodeCraft user interface. Changes are applied immediately.",
                "Steuert die Sprache der CodeCraft-Benutzeroberfläche. Änderungen werden sofort angewendet.",
            ),
        );
        let locales = crate::i18n::Strings::available_locales();
        let current_label = locales
            .iter()
            .find(|(code, _)| code == &m.strings.locale_code)
            .map(|(code, name)| format!("{name} ({code})"))
            .unwrap_or_else(|| m.strings.locale_code.to_uppercase());
        let mut chosen_code: Option<String> = None;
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
        if let Some(code) = chosen_code {
            m.strings.set_locale_code(&code);
        }
        ui.add_space(14.0);
    }

    // 2. Color Theme (Commonly Used / Search)
    if (!q.is_empty() || cat == 0) && matches_query(q, &["theme", "design", "dark", "light", "midnight", "contrast"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Color Theme", "Farbdesign"),
            m.strings.tr(
                "Specifies the color theme used in the workbench and editor.",
                "Legt das Farbdesign für Workbench und Editor fest.",
            ),
        );
        let current_label = match m.theme_preset {
            ThemePreset::Dark => "CodeCraft Dark",
            ThemePreset::Midnight => "Midnight Blue",
            ThemePreset::HighContrast => m.strings.tr("High Contrast", "Hoher Kontrast"),
            ThemePreset::Light => m.strings.tr("Light", "Hell"),
            ThemePreset::Custom => m.strings.tr("Custom Palette", "Eigene Farbpalette"),
        };
        egui::ComboBox::from_id_salt("settings_theme_preset")
            .selected_text(current_label)
            .show_ui(ui, |ui| {
                for (preset, label) in [
                    (ThemePreset::Dark, "CodeCraft Dark"),
                    (ThemePreset::Midnight, "Midnight Blue"),
                    (ThemePreset::HighContrast, m.strings.tr("High Contrast", "Hoher Kontrast")),
                    (ThemePreset::Light, m.strings.tr("Light", "Hell")),
                    (ThemePreset::Custom, m.strings.tr("Custom Palette", "Eigene Farbpalette")),
                ] {
                    if ui.selectable_label(m.theme_preset == preset, label).clicked() {
                        controller::apply_theme_preset(m, ctx, preset);
                    }
                }
            });
        ui.add_space(14.0);
    }

    // 3. Layout Density (Commonly Used / Search)
    if (!q.is_empty() || cat == 0) && matches_query(q, &["density", "layout", "compact", "dichte", "kompakt"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Layout Density", "Layoutdichte"),
            m.strings.tr(
                "Switch between default and compact UI spacing.",
                "Wechselt zwischen Standard- und kompakten Abständen.",
            ),
        );
        ui.horizontal(|ui| {
            if ui.selectable_label(m.layout_density == LayoutDensity::Default, m.strings.tr("Default", "Standard")).clicked() {
                controller::apply_layout_density(m, ctx, LayoutDensity::Default);
            }
            if ui.selectable_label(m.layout_density == LayoutDensity::Compact, m.strings.tr("Compact", "Kompakt")).clicked() {
                controller::apply_layout_density(m, ctx, LayoutDensity::Compact);
            }
        });
        ui.add_space(14.0);
    }

    // 4. Autocomplete (Commonly Used & Text Editor)
    if matches_query(q, &["autocomplete", "completion", "intellisense", "vorschläge"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Autocomplete Popup", "Autocomplete-Popup"),
            m.strings.tr(
                "Show inline code completion suggestions while typing.",
                "Zeigt beim Tippen automatisch Code-Vervollständigungen an.",
            ),
        );
        ui.checkbox(
            &mut m.status_autocomplete,
            m.strings.tr("Enable autocomplete popup", "Autocomplete-Popup aktivieren"),
        );
        ui.add_space(14.0);
    }

    // 5. Tab Size & Font Size (Text Editor / Commonly Used)
    if matches_query(q, &["tab", "indent", "font", "size", "schrift", "größe", "editor"]) {
        shown += 1;
        let mut tab_size: usize = ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_tab_size"), 4usize));
        let mut font_size: f32 = ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_font_size"), 13.5_f32));

        setting_header(
            ui,
            m.strings.tr("Tab Size & Font Size", "Tab-Breite & Schriftgröße"),
            m.strings.tr(
                "Number of spaces per tab and editor font size in pixels.",
                "Anzahl Leerzeichen pro Tab sowie Schriftgröße im Editor in Pixeln.",
            ),
        );
        ui.horizontal(|ui| {
            ui.label(m.strings.tr("Tab Size:", "Tab-Breite:"));
            ui.add(egui::Slider::new(&mut tab_size, 2..=8).suffix(" spaces"));
        });
        ui.horizontal(|ui| {
            ui.label(m.strings.tr("Font Size:", "Schriftgröße:"));
            ui.add(egui::Slider::new(&mut font_size, 10.0..=24.0).suffix(" px"));
        });
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("cc_tab_size"), tab_size);
            super::prefs::set_live_tab_size(tab_size);
            d.insert_temp(egui::Id::new("cc_font_size"), font_size);
        });
        ui.add_space(14.0);
    }

    // 6. Auto Closing Brackets & Smart Indent (Text Editor)
    if (!q.is_empty() || cat == 1) && matches_query(q, &["bracket", "pairs", "klammer", "indent", "einrückung"]) {
        shown += 1;
        let mut auto_pairs: bool = ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_auto_pairs"), true));
        let mut smart_indent: bool = ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_smart_indent"), true));

        setting_header(
            ui,
            m.strings.tr("Auto Closing Brackets & Smart Indent", "Klammern schließen & Smart Indent"),
            m.strings.tr(
                "Automatically close brackets/quotes and preserve indentation on new lines.",
                "Schließt Klammern/Anführungszeichen automatisch und erhält die Einrückung bei neuen Zeilen.",
            ),
        );
        ui.checkbox(&mut auto_pairs, m.strings.tr("Auto Closing Brackets", "Klammern automatisch schließen"));
        ui.checkbox(&mut smart_indent, m.strings.tr("Smart Indent", "Intelligentes Einrücken"));
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("cc_auto_pairs"), auto_pairs);
            d.insert_temp(egui::Id::new("cc_smart_indent"), smart_indent);
        });
        ui.add_space(14.0);
    }

    shown += super::render_editor_flags(ui, m, q);

    shown += super::render_ide_editor_options(ui, ctx, m, q);

    shown
}
