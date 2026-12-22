use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;

use super::widgets::*;

pub(super) fn render_agent_window(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.agent_window_open {
        return;
    }
    let mut open = m.agent_window_open;
    let sidebar_id = egui::Id::new("vs_agent_window_sidebar_open");
    let mut show_sidebar = ctx.data_mut(|d| d.get_temp::<bool>(sidebar_id).unwrap_or(true));

    let frame = egui::Frame::none()
        .fill(Color32::from_rgb(24, 26, 30))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 61, 70)))
        .rounding(Rounding::same(8.0))
        .shadow(egui::epaint::Shadow {
            offset: egui::vec2(0.0, 8.0),
            blur: 24.0,
            spread: 2.0,
            color: Color32::from_black_alpha(150),
        });

    egui::Window::new(m.strings.tr("Agent Window", "Agenten-Fenster"))
        .id(egui::Id::new("codecraft_vs_agent_window"))
        .title_bar(false)
        .frame(frame)
        .default_size(egui::vec2(920.0, 560.0))
        .min_size(egui::vec2(520.0, 340.0))
        .resizable(true)
        .movable(true)
        .collapsible(false)
        .show(ctx, |ui| {
            let full_size = ui.available_size();
            ui.set_min_size(full_size);
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

            // --- Obere VS-Code-Fensterleiste ---
            egui::Frame::none()
                .fill(Color32::from_rgb(28, 30, 34))
                .inner_margin(Margin::symmetric(10.0, 5.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;

                        // Seitenleiste ein-/ausblenden
                        let (sb_rect, sb_resp) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
                        if sb_resp.hovered() {
                            ui.painter().rect_filled(sb_rect, Rounding::same(4.0), Color32::from_rgb(54, 59, 68));
                        }
                        let sb_st = Stroke::new(1.2_f32, Color32::from_rgb(190, 195, 204));
                        let box_r = egui::Rect::from_center_size(sb_rect.center(), egui::vec2(13.0, 10.0));
                        ui.painter().rect_stroke(box_r, Rounding::same(1.5), sb_st);
                        ui.painter().line_segment(
                            [egui::pos2(box_r.left() + 4.5, box_r.top()), egui::pos2(box_r.left() + 4.5, box_r.bottom())],
                            sb_st,
                        );
                        if sb_resp.on_hover_text(m.strings.tr("Toggle Sessions Sidebar", "Sitzungs-Seitenleiste umschalten")).clicked() {
                            show_sidebar = !show_sidebar;
                        }

                        // Mittlere Workspace-Pill
                        let pill_w = (ui.available_width() - 96.0).clamp(160.0, 360.0);
                        ui.add_space(((ui.available_width() - pill_w - 36.0) * 0.5).max(8.0));
                        let ws_label = m.workspace_root
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| m.strings.tr("No Workspace", "Kein Arbeitsbereich").to_string());
                        egui::Frame::none()
                            .fill(Color32::from_rgb(36, 39, 45))
                            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(60, 65, 74)))
                            .rounding(Rounding::same(5.0))
                            .inner_margin(Margin::symmetric(10.0, 2.5))
                            .show(ui, |ui| {
                                ui.set_width(pill_w);
                                ui.label(RichText::new(ws_label).size(11.5).color(Color32::from_rgb(168, 174, 184)));
                            });

                        // Schließen-Button rechts (Vektor-X)
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (cl_rect, cl_resp) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
                            if cl_resp.hovered() {
                                ui.painter().rect_filled(cl_rect, Rounding::same(4.0), Color32::from_rgb(180, 52, 52));
                            }
                            let c = cl_rect.center();
                            let x_st = Stroke::new(1.4_f32, Color32::from_rgb(215, 220, 226));
                            ui.painter().line_segment([egui::pos2(c.x - 4.0, c.y - 4.0), egui::pos2(c.x + 4.0, c.y + 4.0)], x_st);
                            ui.painter().line_segment([egui::pos2(c.x + 4.0, c.y - 4.0), egui::pos2(c.x - 4.0, c.y + 4.0)], x_st);
                            if cl_resp.on_hover_text(m.strings.tr("Close", "Schließen")).clicked() {
                                open = false;
                            }
                        });
                    });
                });

            // Trennlinie unter Titelleiste
            let (sep_r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
            ui.painter().rect_filled(sep_r, Rounding::ZERO, Color32::from_rgb(46, 50, 58));

            // --- Hauptbereich: Linke Seitenleiste + Zentrierter Agent-Workspace (skaliert voll mit) ---
            let body_h = ui.available_height().max(200.0);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), body_h),
                egui::Layout::left_to_right(egui::Align::Min),
                |ui| {
                    if show_sidebar {
                        let sb_w = 210.0_f32;
                        egui::Frame::none()
                            .fill(Color32::from_rgb(20, 22, 26))
                            .inner_margin(Margin::symmetric(10.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_min_size(egui::vec2(sb_w - 20.0, body_h - 20.0));
                                ui.set_max_size(egui::vec2(sb_w - 20.0, body_h - 20.0));
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    ui.horizontal(|ui| {
                                        if ui.selectable_label(false, RichText::new(m.strings.tr("+ New Session", "+ Neue Sitzung")).size(12.5).color(TEXT_BRIGHT)).clicked() {
                                            m.agent_window_prompt.clear();
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(RichText::new(m.strings.tr("CTRL+N", "STRG+N")).size(10.0).color(TEXT_MUTED));
                                        });
                                    });
                                    let _ = ui.selectable_label(false, RichText::new(m.strings.tr("Automations", "Automatisierungen")).size(12.0).color(Color32::from_rgb(185, 190, 198)));
                                    let _ = ui.selectable_label(false, RichText::new(m.strings.tr("Customizations", "Anpassungen")).size(12.0).color(Color32::from_rgb(185, 190, 198)));
                                    ui.add_space(10.0);
                                    ui.label(RichText::new(m.strings.tr("Sessions", "Sitzungen")).size(11.5).strong().color(Color32::from_rgb(160, 166, 176)));
                                    ui.add_space(2.0);
                                    if ui.selectable_label(true, RichText::new(m.strings.tr("Chats", "Chats")).size(12.0)).clicked() {
                                        m.show_right_chat = true;
                                    }
                                    let _ = ui.selectable_label(false, RichText::new(m.strings.tr("Done", "Fertig")).size(12.0).color(Color32::from_rgb(160, 166, 176)));
                                });
                            });
                        let (vsep, _) = ui.allocate_exact_size(egui::vec2(1.0, body_h), egui::Sense::hover());
                        ui.painter().rect_filled(vsep, Rounding::ZERO, Color32::from_rgb(44, 48, 56));
                    }

                    // Rechter Hauptbereich (skaliert dynamisch mit Breite & Höhe)
                    let main_w = ui.available_width().max(260.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(main_w, body_h),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            let top_pad = ((body_h - 190.0) * 0.42).max(24.0);
                            ui.add_space(top_pad);

                            ui.label(
                                RichText::new(m.strings.tr("What are you working on?", "Woran möchtest du arbeiten?"))
                                    .size(22.0)
                                    .strong()
                                    .color(TEXT_BRIGHT),
                            );
                            ui.add_space(22.0);

                            let box_w = (main_w - 64.0).clamp(280.0, 600.0);

                            // Container linksbündig ausgerichtet auf Box-Breite
                            ui.allocate_ui_with_layout(
                                egui::vec2(box_w, 130.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    // Aufgesetzter Kontext-Tab ("Dieser Computer | Chat >")
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(30, 33, 38))
                                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(58, 63, 72)))
                                        .rounding(Rounding { nw: 6.0, ne: 6.0, sw: 0.0, se: 0.0 })
                                        .inner_margin(Margin::symmetric(10.0, 4.0))
                                        .show(ui, |ui| {
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 10.0;
                                                ui.label(RichText::new(m.strings.tr("This Computer", "Dieser Computer")).size(11.5).color(Color32::from_rgb(185, 190, 198)));
                                                ui.label(RichText::new(m.strings.tr("Chat  >", "Chat  >")).size(11.5).color(Color32::from_rgb(185, 190, 198)));
                                            });
                                        });

                                    // Haupt-Eingabebox mit VS-Code-Blau-Rahmen
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(30, 33, 38))
                                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(44, 120, 182)))
                                        .rounding(Rounding { nw: 0.0, ne: 8.0, sw: 8.0, se: 8.0 })
                                        .inner_margin(Margin::symmetric(12.0, 10.0))
                                        .show(ui, |ui| {
                                            ui.set_width(box_w - 24.0);
                                            let edit_resp = ui.add_sized(
                                                [box_w - 24.0, 52.0],
                                                egui::TextEdit::multiline(&mut m.agent_window_prompt)
                                                    .frame(false)
                                                    .hint_text(m.strings.tr("Describe your idea...", "Stellen Sie Ihre Idee vor...")),
                                            );

                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 10.0;
                                                ui.label(RichText::new("+").size(13.0).color(TEXT_MUTED));
                                                ui.label(RichText::new(m.strings.tr("Interactive", "Interaktiv")).size(11.5).color(Color32::from_rgb(175, 180, 190)));
                                                ui.label(RichText::new(m.strings.tr("Manual Permissions", "Manuelle Berechtigungen")).size(11.5).color(TEXT_MUTED));

                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    let send_clicked = ui
                                                        .button(RichText::new(m.strings.tr("Send", "Senden")).size(11.5).color(Color32::from_rgb(130, 195, 255)))
                                                        .clicked();
                                                    let ctrl_enter = edit_resp.has_focus()
                                                        && ui.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Enter));
                                                    if send_clicked || ctrl_enter {
                                                        m.show_right_chat = true;
                                                        m.status_message = m.strings.tr("Opened in AI Agent Chat.", "Im KI-Agenten-Chat geöffnet.").to_string();
                                                    }
                                                });
                                            });
                                        });
                                },
                            );
                        },
                    );
                },
            );
        });

    ctx.data_mut(|d| d.insert_temp(sidebar_id, show_sidebar));
    m.agent_window_open = open;
}

