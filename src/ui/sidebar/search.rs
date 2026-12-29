use eframe::egui::{self, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;


#[allow(unused_variables)]
pub(super) fn render_search(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(m.strings.tr("Search", "Suchen")).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_bright).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text(m.strings.tr("Clear search", "Suche leeren")).clicked() {
                                m.search.clear();
                            }
                            if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                m.search.run_workspace(m.workspace_root.as_deref());
                            }
                        });
                    });
                    ui.separator();

                    // Suchen-Zeile mit Aa / ab / .*
                    let panel_w = ui.available_width();
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.0;
                        let toggle = if m.search.show_replace { "⌄" } else { "›" };
                        if ui.small_button(toggle).on_hover_text(m.strings.t("sidebar.search.toggle_replace")).clicked() {
                            m.search.show_replace = !m.search.show_replace;
                        }
                        let resp = ui.add_sized(
                            [(panel_w - 118.0).max(40.0), 22.0],
                            egui::TextEdit::singleline(&mut m.search.query).hint_text(m.strings.tr("Search", "Suchen")),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.match_case, "Aa").on_hover_text(m.strings.tr("Match Case", "Groß-/Kleinschreibung beachten")).clicked() {
                            m.search.match_case = !m.search.match_case;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.whole_word, "ab").on_hover_text("Ganzes Wort").clicked() {
                            m.search.whole_word = !m.search.whole_word;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.use_regex, ".*").on_hover_text(m.strings.tr("Use Regular Expression", "Regulärer Ausdruck")).clicked() {
                            m.search.use_regex = !m.search.use_regex;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                    });

                    // Ersetzen-Zeile
                    if m.search.show_replace {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            ui.add_space(16.0);
                            ui.add_sized(
                                [(panel_w - 58.0).max(40.0), 22.0],
                                egui::TextEdit::singleline(&mut m.search.replace).hint_text(m.strings.t("sidebar.search.replace_hint")),
                            );
                            if ui.small_button("AB").on_hover_text(m.strings.t("editor.toolbar.replace_all")).clicked() {
                                m.search.replace_all_workspace(m.workspace_root.as_deref());
                            }
                        });
                    }

                    // ••• Details für Ein-/Ausschließen
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("•••").on_hover_text("Dateifilter ein-/ausklappen").clicked() {
                                m.search.show_details = !m.search.show_details;
                            }
                        });
                    });
                    if m.search.show_details {
                        ui.label(RichText::new(m.strings.tr("Files to include:", "Dateien einschließen:")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                        let glob_w = (panel_w - 4.0).max(40.0);
                        ui.add_sized(
                            [glob_w, 20.0],
                            egui::TextEdit::singleline(&mut m.search.include_glob).hint_text("z. B. *.rs, *.toml"),
                        );
                        ui.label(RichText::new(m.strings.tr("Files to exclude:", "Dateien ausschließen:")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                        ui.add_sized(
                            [glob_w, 20.0],
                            egui::TextEdit::singleline(&mut m.search.exclude_glob).hint_text("target, node_modules, .git"),
                        );
                    }

                    ui.add_space(4.0);

                    // Hinweis, wenn kein Ordner geöffnet ist (wie in der Referenzansicht)
                    if m.workspace_root.is_none() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    m.strings.tr("You have not opened or specified a folder. Only open files are currently searched.", "Sie haben keinen Ordner geöffnet oder angegeben. Derzeit werden nur geöffnete Dateien durchsucht."),
                                )
                                .size(11.5)
                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            )
                            .wrap(),
                        );
                        if ui.link(m.strings.tr("Open Folder", "Ordner öffnen")).clicked() {
                            controller::execute_command(m, Command::OpenFolder, ctx);
                        }
                    }

                    if !m.search.last_status.is_empty() {
                        ui.label(RichText::new(&m.search.last_status).size(11.0).color(crate::ui::theme::current(ui.ctx()).accent));
                    }

                    ui.separator();

                    // Trefferliste
                    egui::ScrollArea::vertical()
                        .id_salt("search_results_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let hits = m.search.hits.clone();
                            for hit in hits {
                                let label = format!("{}:{}  {}", hit.display_path, hit.line_no, hit.line_text);
                                if ui
                                    .add(
                                        egui::Label::new(RichText::new(label).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright))
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    controller::execute_command(m, Command::OpenFile { path: hit.path.to_string_lossy().to_string() }, ctx);
                                }
                            }
                        });
                
}
