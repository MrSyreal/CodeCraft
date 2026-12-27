use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;


#[allow(unused_variables)]
pub(super) fn render_messages(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, compact: bool, screen_w: f32) {
                // Zentraler Chat-Verlauf nimmt exakt den restlichen freien Platz ein
                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show_inside(ui, |ui| {
                        let pointer_dragging = ui.ctx().input(|i| i.pointer.any_down());
                        let has_selection = ui.memory(|mem| mem.has_focus(ui.id()))
                            || ui.ctx().input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
                        let stick = !pointer_dragging && !has_selection;
                        let mut copied_msg: Option<String> = None;
                        let mut paste_to_input: Option<String> = None;
                        let mut copy_all_chat = false;

                        egui::ScrollArea::vertical()
                            .id_salt("chat_history_scroll")
                            .auto_shrink([false, false])
                            .stick_to_bottom(stick)
                            .show(ui, |ui| {
                                for (idx, msg) in m.chat_history.iter().enumerate() {
                                    let col = match msg.role.as_str() {
                                        "Du" => crate::ui::theme::current(ui.ctx()).text_bright,
                                        "Fehler" => Color32::from_rgb(244, 135, 113),
                                        "Tool-Ergebnis" => Color32::from_rgb(137, 209, 133),
                                        _ => crate::ui::theme::current(ui.ctx()).accent,
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}:", msg.role))
                                                .size(11.0)
                                                .color(col)
                                                .strong(),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .small_button(m.strings.tr("Copy", "Kopieren"))
                                                .on_hover_text(m.strings.tr("Copy message", "Nachricht kopieren"))
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(msg.text.clone());
                                                copied_msg = Some(
                                                    m.strings
                                                        .tr(
                                                            "Message copied to clipboard.",
                                                            "Nachricht in Zwischenablage kopiert.",
                                                        )
                                                        .to_string(),
                                                );
                                            }
                                        });
                                    });
                                    let is_long_tool = msg.role == "Tool-Ergebnis"
                                        && (msg.text.len() > 240 || msg.text.lines().count() > 5);
                                    if is_long_tool {
                                        let line_count = msg.text.lines().count();
                                        egui::CollapsingHeader::new(
                                            RichText::new(format!(
                                                "{} ({} Zeilen)",
                                                m.strings.tr("Show tool output", "Tool-Ausgabe anzeigen"),
                                                line_count
                                            ))
                                            .size(11.0)
                                            .color(Color32::from_rgb(137, 209, 133)),
                                        )
                                        .id_salt(("tool_out", idx))
                                        .default_open(false)
                                        .show(ui, |ui| {
                                            let lbl_resp = ui.add(
                                                egui::Label::new(
                                                    RichText::new(&msg.text)
                                                        .size(11.5)
                                                        .monospace()
                                                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                )
                                                .selectable(true),
                                            );
                                            lbl_resp.context_menu(|ui| {
                                                if ui.button(m.strings.tr("Copy message", "Nachricht kopieren")).clicked() {
                                                    ui.ctx().copy_text(msg.text.clone());
                                                    copied_msg = Some(m.strings.tr("Message copied to clipboard.", "Nachricht in Zwischenablage kopiert.").to_string());
                                                    ui.close_menu();
                                                }
                                                if ui.button(m.strings.tr("Copy to input", "Als Eingabe übernehmen")).clicked() {
                                                    paste_to_input = Some(msg.text.clone());
                                                    ui.close_menu();
                                                }
                                                ui.separator();
                                                if ui.button(m.strings.tr("Copy full chat", "Kompletten Chat kopieren")).clicked() {
                                                    copy_all_chat = true;
                                                    ui.close_menu();
                                                }
                                            });
                                        });
                                    } else {
                                        let lbl_resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(&msg.text).size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                            )
                                            .selectable(true),
                                        );
                                        lbl_resp.context_menu(|ui| {
                                            if ui.button(m.strings.tr("Copy message", "Nachricht kopieren")).clicked() {
                                                ui.ctx().copy_text(msg.text.clone());
                                                copied_msg = Some(m.strings.tr("Message copied to clipboard.", "Nachricht in Zwischenablage kopiert.").to_string());
                                                ui.close_menu();
                                            }
                                            if ui.button(m.strings.tr("Copy to input", "Als Eingabe übernehmen")).clicked() {
                                                paste_to_input = Some(msg.text.clone());
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button(m.strings.tr("Copy full chat", "Kompletten Chat kopieren")).clicked() {
                                                copy_all_chat = true;
                                                ui.close_menu();
                                            }
                                        });
                                    }
                                    ui.add_space(6.0);
                                }
                                if let Some(txt) = paste_to_input {
                                    m.chat_input = txt;
                                    m.focus_chat_input = true;
                                }
                                if copy_all_chat {
                                    let full_chat = m
                                        .chat_history
                                        .iter()
                                        .map(|entry| format!("{}:\n{}", entry.role, entry.text))
                                        .collect::<Vec<_>>()
                                        .join("\n\n---\n\n");
                                    ui.ctx().copy_text(full_chat);
                                    copied_msg = Some(
                                        m.strings
                                            .tr("Full chat copied to clipboard.", "Kompletter Chat in Zwischenablage kopiert.")
                                            .to_string(),
                                    );
                                }
                                if m.agent_busy {
                                    ui.label(
                                        RichText::new(m.strings.tr("Agent is working...", "Agent arbeitet..."))
                                            .italics()
                                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                    );
                                }
                                if !m.chat_history.is_empty() {
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .small_button(m.strings.tr(
                                                    "📋 Copy full chat",
                                                    "📋 Kompletten Chat kopieren",
                                                ))
                                                .on_hover_text(m.strings.tr(
                                                    "Copy the entire chat history to clipboard",
                                                    m.strings.tr("Copy entire chat history to clipboard", "Den gesamten Chat-Verlauf in die Zwischenablage kopieren"),
                                                ))
                                                .clicked()
                                            {
                                                let full_chat = m
                                                    .chat_history
                                                    .iter()
                                                    .map(|entry| format!("{}:\n{}", entry.role, entry.text))
                                                    .collect::<Vec<_>>()
                                                    .join("\n\n---\n\n");
                                                ui.ctx().copy_text(full_chat);
                                                copied_msg = Some(
                                                    m.strings
                                                        .tr(
                                                            "Full chat copied to clipboard.",
                                                            "Kompletter Chat in Zwischenablage kopiert.",
                                                        )
                                                        .to_string(),
                                                );
                                            }
                                        });
                                    });
                                }
                            });
                        if let Some(note) = copied_msg {
                            m.status_message = note;
                        }
                    });
}
