use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;

use super::*;

#[allow(unused_variables)]
pub(super) fn render_welcome_bar(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
            // Schlanke Tab-Leiste auch auf der Willkommensseite anzeigen
            egui::Frame::none()
                .fill(BG_CHROME)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if m.show_welcome_tab {
                            let w_frame = egui::Frame::none()
                                .fill(BG_EDITOR)
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(m.strings.tr("Welcome", "Willkommen")).color(Color32::WHITE));
                                        ui.add_space(6.0);
                                        if ui
                                            .add(
                                                egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                    .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text("Willkommen schließen")
                                            .clicked()
                                        {
                                            m.show_welcome_tab = false;
                                            m.welcome_active = false;
                                        }
                                    });
                                });
                            let wr = w_frame.response.rect;
                            ui.painter().line_segment(
                                [egui::pos2(wr.left(), wr.top()), egui::pos2(wr.right(), wr.top())],
                                egui::Stroke::new(2.0_f32, Color32::from_rgb(0, 122, 204)),
                            );
                        }
                        ui.add_space(6.0);
                        ui.menu_button(RichText::new("+").size(15.0).color(TEXT_MUTED), |ui| {
                            if ui.button("Neue unbenannte Textdatei").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                            if ui.button("Neues Markdowndokument").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                if let Some(t) = m.tabs.last_mut() {
                                    t.title = "Unbenannt.md".into();
                                }
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.0);
                            ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                                ui.checkbox(&mut m.auto_save, "Auto-Save");
                                ui.separator();
                                if ui.button(m.strings.close_saved()).clicked() {
                                    m.tabs.retain(|t| t.dirty);
                                    m.ensure_groups();
                                    ui.close_menu();
                                }
                                if ui.button(m.strings.close_all()).clicked() {
                                    m.tabs.clear();
                                    m.active_tab = 0;
                                    m.show_welcome_tab = false;
                                    m.welcome_active = false;
                                    m.ensure_groups();
                                    ui.close_menu();
                                }
                                if ui.button(m.strings.configure_editors()).clicked() {
                                    controller::open_doc_file(m, "agents.json");
                                    ui.close_menu();
                                }
                            });
                            let live_running = m.live_server.is_some();
                                                                        let live_label = if live_running {
                                                                            RichText::new("■ 8080").color(Color32::from_rgb(76, 209, 55))
                                                                        } else {
                                                                            RichText::new(m.strings.tr("▶ Live", "▶ Live")).color(TEXT_MUTED)
                                                                        };
                                                                        if ui
                                                                            .small_button(live_label)
                                                                            .on_hover_text(if live_running {
                                                                                m.strings.tr("Stop Live Server", m.strings.tr("Stop Live Server", "Live-Server stoppen"))
                                                                            } else {
                                                                                m.strings.tr("Start Live Server (PHP/Python) & open in browser", m.strings.tr("Start Live Server (PHP/Python) & open in browser", "Live-Server starten (PHP/Python) & im Browser öffnen"))
                                                                            })
                                                                            .clicked()
                                                                        {
                                                                            let cur_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
                                                                            controller::toggle_live_server(m, cur_path.as_deref());
                                                                        }
                                                                        if ui.small_button("||").on_hover_text("Editor rechts teilen").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                m.welcome_active = false;
                            }
                        });
                    });
                });
            if m.show_welcome_tab {
                crate::ui::welcome::render(ui, m, ctx);
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.28);
                    ui.label(
                        RichText::new("</>")
                            .size(72.0)
                            .strong()
                            .color(Color32::from_rgb(55, 62, 74)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("CodeCraft")
                            .size(22.0)
                            .strong()
                            .color(Color32::from_rgb(90, 98, 112)),
                    );
                    ui.add_space(18.0);
                    ui.label(RichText::new("Neue Datei         Strg + N").monospace().size(12.5).color(TEXT_MUTED));
                    ui.label(RichText::new("Alle Befehle       Strg + Umschalt + P").monospace().size(12.5).color(TEXT_MUTED));
                    ui.label(RichText::new("Chat öffnen        Strg + Alt + I").monospace().size(12.5).color(TEXT_MUTED));
                });
            }
        
}
