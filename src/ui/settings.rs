use eframe::egui::{self, Color32, RichText};
use crate::i18n::Language;
use crate::model::CodeCraftModel;

const TEXT_MUTED: Color32 = Color32::from_rgb(150, 150, 150);

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.show_settings {
        return;
    }

    let mut open = m.show_settings;
    egui::Window::new(format!("⚙ {}", m.strings.tr("Settings", "Einstellungen")))
        .id(egui::Id::new("codecraft_settings_window"))
        .open(&mut open)
        .default_size([920.0, 580.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            // Top search bar
            ui.add(
                egui::TextEdit::singleline(&mut m.settings_search)
                    .desired_width(f32::INFINITY)
                    .hint_text(m.strings.tr("Search settings", "Sucheinstellungen")),
            );
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let _ = ui.selectable_label(true, m.strings.tr("User", "Benutzer"));
            });
            ui.separator();

            let categories = [
                m.strings.tr("Commonly Used", "Am häufigsten verwendet"),
                m.strings.tr("Text Editor", "Text-Editor"),
                m.strings.tr("Workbench", "Workbench"),
                m.strings.tr("Window", "Fenster"),
                m.strings.tr("Chat", "Chat"),
                m.strings.tr("Features", "Features"),
                m.strings.tr("Application", "Anwendung"),
                m.strings.tr("Security", "Sicherheit"),
                m.strings.tr("Extensions", "Erweiterungen"),
            ];

            ui.columns(2, |cols| {
                // Left category tree
                cols[0].set_max_width(210.0);
                egui::ScrollArea::vertical()
                    .id_salt("settings_cats")
                    .show(&mut cols[0], |ui| {
                        for (idx, cat) in categories.iter().enumerate() {
                            if ui.selectable_label(m.settings_category == idx, *cat).clicked() {
                                m.settings_category = idx;
                            }
                        }
                    });

                // Right settings panel
                egui::ScrollArea::vertical()
                    .id_salt("settings_body")
                    .show(&mut cols[1], |ui| {
                        let q = m.settings_search.to_lowercase();
                        ui.heading(categories[m.settings_category]);
                        ui.add_space(10.0);

                        // Language setting (Commonly Used, Workbench, Application or Search)
                        let show_lang = m.settings_category == 0
                            || m.settings_category == 2
                            || m.settings_category == 6
                            || (!q.is_empty() && ("language".contains(&q) || "sprache".contains(&q)));
                        if show_lang {
                            ui.label(
                                RichText::new(m.strings.tr("Display Language", "Anzeigesprache"))
                                    .strong(),
                            );
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Controls the language of the CodeCraft user interface. Changes are applied immediately and saved locally.",
                                    m.strings.tr("Controls the language of the CodeCraft UI. Changes are applied immediately and saved locally.", "Steuert die Sprache der CodeCraft-Benutzeroberfläche. Änderungen werden sofort angewendet und lokal gespeichert."),
                                ))
                                .color(TEXT_MUTED)
                                .size(12.0),
                            );
                            ui.add_space(4.0);
                            let prev = m.strings.lang;
                            egui::ComboBox::from_id_salt("settings_window_language")
                                .selected_text(match m.strings.lang {
                                    Language::En => "English",
                                    Language::De => "Deutsch",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut m.strings.lang, Language::En, "English");
                                    ui.selectable_value(&mut m.strings.lang, Language::De, "Deutsch");
                                });
                            if m.strings.lang != prev {
                                m.strings.set_lang(m.strings.lang);
                            }
                            ui.add_space(16.0);
                        }

                        if m.settings_category == 0 || m.settings_category == 1 {
                            ui.label(RichText::new("Accessibility Page Size").strong());
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Controls the number of lines in the editor that can be read out by a screen reader at once.",
                                    m.strings.tr("Controls the number of lines in the editor that can be read out by a screen reader at once.", "Steuert die Anzahl der Zeilen im Editor, die von einer Sprachausgabe in einem Arbeitsschritt gelesen werden können."),
                                ))
                                .color(TEXT_MUTED)
                                .size(12.0),
                            );
                            ui.add_space(12.0);

                            ui.label(RichText::new("Auto Closing Brackets").strong());
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Controls whether the editor should automatically close brackets after the user adds an opening bracket.",
                                    m.strings.tr("Controls whether the editor should automatically close brackets after the user adds an opening bracket.", "Steuert, ob der Editor automatisch Klammern schließen soll, nachdem eine öffnende Klammer hinzugefügt wurde."),
                                ))
                                .color(TEXT_MUTED)
                                .size(12.0),
                            );
                        } else if !show_lang {
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Additional settings for this category will be added here.",
                                    m.strings.tr("More settings for this category will be added here.", "Weitere Einstellungen für diese Kategorie werden hier ergänzt."),
                                ))
                                .color(TEXT_MUTED),
                            );
                        }
                    });
            });
        });
    m.show_settings = open;
}
