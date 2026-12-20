use eframe::egui::{self, Color32, Margin, Pos2, Rect, RichText, Rounding, Stroke, Vec2};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    menu_item_core(ui, label, shortcut, true, false)
}

pub fn menu_item_enabled(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    menu_item_core(ui, label, shortcut, enabled, false)
}

pub fn menu_item_checked(ui: &mut egui::Ui, label: &str, shortcut: &str, checked: bool) -> bool {
    menu_item_core(ui, label, shortcut, true, checked)
}

fn menu_item_core(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool, checked: bool) -> bool {
    let label_font = egui::FontId::proportional(13.0);
    let sc_font = egui::FontId::proportional(12.0);
    let label_measure = ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), TEXT_BRIGHT);
    let sc_measure = ui.painter().layout_no_wrap(shortcut.to_string(), sc_font.clone(), TEXT_MUTED);

    let pad_left = 24.0_f32;
    let pad_right = 12.0_f32;
    let gap = if shortcut.is_empty() { 0.0_f32 } else { 28.0_f32 };
    let min_w = pad_left + pad_right + label_measure.size().x + gap + sc_measure.size().x;
    let w = ui.available_width().max(min_w);
    let h = 26.0_f32;

    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    let hovered = enabled && resp.hovered();

    // Wenn ein normaler Eintrag außerhalb eines offenen Untermenüs gehovert wird, Untermenü schließen
    if resp.hovered() {
        let ptr = ui.ctx().input(|i| i.pointer.hover_pos());
        let in_sub = ui.ctx().data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new("vs_active_submenu_rect"))
                .zip(ptr)
                .map(|(r, p)| r.contains(p))
                .unwrap_or(false)
        });
        if !in_sub {
            ui.ctx().data_mut(|d| {
                d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
                d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
            });
        }
    }

    if hovered {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(50, 52, 56));
    }

    let fg = if !enabled {
        Color32::from_rgb(106, 110, 118)
    } else if hovered {
        Color32::WHITE
    } else {
        Color32::from_rgb(208, 208, 208)
    };
    let sc_fg = if !enabled {
        Color32::from_rgb(96, 100, 108)
    } else if hovered {
        Color32::from_rgb(212, 212, 212)
    } else {
        Color32::from_rgb(150, 154, 162)
    };

    if checked {
        let ck = Stroke::new(1.5_f32, fg);
        let cx = rect.left() + 10.5;
        let cy = rect.center().y;
        ui.painter().line_segment([Pos2::new(cx - 3.5, cy), Pos2::new(cx - 0.8, cy + 3.0)], ck);
        ui.painter().line_segment([Pos2::new(cx - 0.8, cy + 3.0), Pos2::new(cx + 4.0, cy - 3.2)], ck);
    }

    let label_g = ui.painter().layout_no_wrap(label.to_string(), label_font, fg);
    let label_pos = Pos2::new(rect.left() + pad_left, rect.center().y - label_g.size().y * 0.5);
    ui.painter().galley(label_pos, label_g, fg);

    if !shortcut.is_empty() {
        let sc_g = ui.painter().layout_no_wrap(shortcut.to_string(), sc_font, sc_fg);
        let sc_pos = Pos2::new(rect.right() - pad_right - sc_g.size().x, rect.center().y - sc_g.size().y * 0.5);
        ui.painter().galley(sc_pos, sc_g, sc_fg);
    }

    let clicked = enabled && resp.clicked();
    if clicked {
        ui.ctx().data_mut(|d| {
            d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
            d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
        });
        ui.memory_mut(|mem| mem.close_popup());
        ui.close_menu();
    }
    clicked
}

fn vs_submenu_item(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let label_font = egui::FontId::proportional(13.0);
    let label_measure = ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), TEXT_BRIGHT);
    let pad_x = 24.0_f32;
    let min_w = pad_x + 12.0 + label_measure.size().x + 28.0;
    let w = ui.available_width().max(min_w);
    let h = 26.0_f32;

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let sub_key = egui::Id::new("vs_active_submenu_id");
    let rect_key = egui::Id::new("vs_active_submenu_rect");

    if resp.hovered() || resp.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(sub_key, id_salt.to_string()));
    }

    let is_open = ui.ctx().data(|d| {
        d.get_temp::<String>(sub_key).as_deref() == Some(id_salt)
    });

    if resp.hovered() || is_open {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(50, 52, 56));
    }

    let fg = if resp.hovered() || is_open {
        Color32::WHITE
    } else {
        Color32::from_rgb(208, 208, 208)
    };
    let label_g = ui.painter().layout_no_wrap(label.to_string(), label_font, fg);
    let label_pos = Pos2::new(rect.left() + pad_x, rect.center().y - label_g.size().y * 0.5);
    ui.painter().galley(label_pos, label_g, fg);

    // Rechtsbündiger Vektor-Pfeil (>)
    let cx = rect.right() - 12.0;
    let cy = rect.center().y;
    let arrow_col = if resp.hovered() || is_open {
        Color32::from_rgb(220, 224, 230)
    } else {
        Color32::from_rgb(150, 154, 162)
    };
    let st = Stroke::new(1.3_f32, arrow_col);
    ui.painter().line_segment([Pos2::new(cx - 2.5, cy - 4.0), Pos2::new(cx + 2.0, cy)], st);
    ui.painter().line_segment([Pos2::new(cx + 2.0, cy), Pos2::new(cx - 2.5, cy + 4.0)], st);

    if is_open {
        let popup_pos = Pos2::new(rect.right() + 5.0, rect.top() - 5.0);
        let area_resp = egui::Area::new(egui::Id::new(format!("vs_sub_area_{}", id_salt)))
            .fixed_pos(popup_pos)
            .order(egui::Order::Tooltip)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .fill(Color32::from_rgb(31, 31, 31))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::symmetric(5.0, 5.0))
                    .show(ui, |ui| {
                        ui.set_min_width(250.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        add_contents(ui);
                    });
            });
        ui.ctx().data_mut(|d| d.insert_temp(rect_key, area_resp.response.rect.expand(10.0)));
    }
}

fn layout_icon(ui: &mut egui::Ui, active: bool, kind: u8, tip: &str) -> bool {
    let size = Vec2::splat(22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    let col = if active || resp.hovered() { Color32::WHITE } else { TEXT_MUTED };
    let r = rect.shrink(4.0);
    let p = ui.painter();
    p.rect_stroke(r, Rounding::same(1.5), Stroke::new(1.2_f32, col));
    match kind {
        0 => p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.min.x + 5.0, r.max.y)), Rounding::ZERO, col),
        1 => p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.max.y - 4.5), r.max), Rounding::ZERO, col),
        _ => p.rect_filled(Rect::from_min_max(Pos2::new(r.max.x - 5.0, r.min.y), r.max), Rounding::ZERO, col),
    };
    resp.clicked()
}




fn vs_nav_arrow(ui: &mut egui::Ui, left: bool, enabled: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(56, 60, 68));
    }
    let col = if enabled { Color32::from_rgb(204, 208, 214) } else { Color32::from_rgb(86, 92, 102) };
    let stroke = Stroke::new(1.4_f32, col);
    let c = rect.center();
    let p = ui.painter();
    if left {
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x - 5.0, c.y)], stroke);
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x - 1.0, c.y - 4.0)], stroke);
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x - 1.0, c.y + 4.0)], stroke);
    } else {
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)], stroke);
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x + 1.0, c.y - 4.0)], stroke);
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x + 1.0, c.y + 4.0)], stroke);
    }
    resp.on_hover_text(tooltip).clicked() && enabled
}

fn vs_agent_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(56, 60, 68));
    }
    let col = if active { Color32::from_rgb(125, 190, 255) } else { Color32::from_rgb(204, 208, 214) };
    let stroke = Stroke::new(1.25_f32, col);
    let p = ui.painter();
    let c = rect.center();
    let bubble = egui::Rect::from_center_size(egui::pos2(c.x - 1.5, c.y - 0.5), egui::vec2(11.0, 8.5));
    p.rect_stroke(bubble, Rounding::same(2.0), stroke);
    p.line_segment([egui::pos2(bubble.left() + 2.5, bubble.bottom()), egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0)], stroke);
    p.line_segment([egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0), egui::pos2(bubble.left() + 5.5, bubble.bottom())], stroke);
    // Kleiner KI-Funke oben rechts
    let sp = egui::pos2(bubble.right() + 1.5, bubble.top() - 1.0);
    let sp_stroke = Stroke::new(1.2_f32, if active { Color32::from_rgb(125, 190, 255) } else { Color32::from_rgb(170, 195, 225) });
    p.line_segment([egui::pos2(sp.x - 2.3, sp.y), egui::pos2(sp.x + 2.3, sp.y)], sp_stroke);
    p.line_segment([egui::pos2(sp.x, sp.y - 2.3), egui::pos2(sp.x, sp.y + 2.3)], sp_stroke);
    resp.on_hover_text(tooltip).clicked()
}

fn vs_chevron_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(56, 60, 68));
    }
    let c = rect.center();
    let stroke = Stroke::new(1.3_f32, Color32::from_rgb(180, 185, 194));
    ui.painter().line_segment([egui::pos2(c.x - 3.5, c.y - 1.5), egui::pos2(c.x, c.y + 2.0)], stroke);
    ui.painter().line_segment([egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 3.5, c.y - 1.5)], stroke);
    resp.on_hover_text(tooltip)
}

fn vs_layout_customize_button(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(56, 60, 68));
    }
    let col = Color32::from_rgb(190, 195, 204);
    let stroke = Stroke::new(1.2_f32, col);
    let c = rect.center();
    let p = ui.painter();
    // 4-Felder-Icon (Customize Layout wie in VS Code)
    let r1 = egui::Rect::from_min_size(egui::pos2(c.x - 6.0, c.y - 5.5), egui::vec2(5.0, 11.0));
    let r2 = egui::Rect::from_min_size(egui::pos2(c.x + 1.0, c.y - 5.5), egui::vec2(5.0, 5.0));
    let r3 = egui::Rect::from_min_size(egui::pos2(c.x + 1.0, c.y + 1.0), egui::vec2(5.0, 4.5));
    p.rect_stroke(r1, Rounding::same(1.0), stroke);
    p.rect_stroke(r2, Rounding::same(1.0), stroke);
    p.rect_stroke(r3, Rounding::same(1.0), stroke);

    let popup_id = ui.make_persistent_id("vs_customize_layout_popup");
    let resp = resp.on_hover_text(m.strings.tr("Customize Layout...", "Layout anpassen..."));
    if resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    egui::popup_below_widget(ui, popup_id, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(210.0);
        ui.checkbox(&mut m.show_left_sidebar, m.strings.tr("Primary Side Bar", "Primäre Seitenleiste"));
        ui.checkbox(&mut m.show_bottom_panel, m.strings.tr("Panel (Terminal / Problems)", "Panel (Terminal / Probleme)"));
        ui.checkbox(&mut m.show_right_chat, m.strings.tr("Secondary Side Bar (AI Chat)", "Sekundäre Seitenleiste (KI-Chat)"));
        ui.separator();
        if ui.button(m.strings.tr("Split Editor Right", "Editor rechts teilen")).clicked() {
            m.split_group_right(m.active_group);
        }
    });
}


fn vs_agent_window_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
    if resp.hovered() || active {
        ui.painter().rect_filled(
            rect,
            Rounding::same(5.0),
            if active { Color32::from_rgb(52, 74, 104) } else { Color32::from_rgb(58, 63, 72) },
        );
    }
    let col = if active { Color32::from_rgb(130, 190, 255) } else { Color32::from_rgb(196, 200, 208) };
    let stroke = Stroke::new(1.3_f32, col);
    let c = rect.center();
    let p = ui.painter();
    // Sechseck-Rahmen mit Schrägstrich (VS-Code-Icon für Agenten-Fenster)
    let pts = vec![
        egui::pos2(c.x - 4.0, c.y - 6.0),
        egui::pos2(c.x + 4.0, c.y - 6.0),
        egui::pos2(c.x + 7.0, c.y),
        egui::pos2(c.x + 4.0, c.y + 6.0),
        egui::pos2(c.x - 4.0, c.y + 6.0),
        egui::pos2(c.x - 7.0, c.y),
    ];
    for i in 0..pts.len() {
        p.line_segment([pts[i], pts[(i + 1) % pts.len()]], stroke);
    }
    p.line_segment([egui::pos2(c.x - 2.0, c.y + 4.0), egui::pos2(c.x + 2.0, c.y - 4.0)], stroke);
    resp.on_hover_text(tooltip).clicked()
}

fn render_agent_window(ctx: &egui::Context, m: &mut CodeCraftModel) {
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

fn focus_tab_across_groups(m: &mut CodeCraftModel, t_idx: usize) {
    if t_idx >= m.tabs.len() {
        return;
    }
    m.active_tab = t_idx;
    m.welcome_active = false;
    m.ensure_groups();
    for (g_i, g) in m.groups.iter_mut().enumerate() {
        if let Some(pos) = g.tabs.iter().position(|&t| t == t_idx) {
            g.active_tab = pos;
            m.active_group = g_i;
            return;
        }
    }
    let g_i = m.active_group.min(m.groups.len().saturating_sub(1));
    let g = &mut m.groups[g_i];
    g.tabs.push(t_idx);
    g.active_tab = g.tabs.len() - 1;
}



fn vs_top_menu_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    any_menu_open: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(13.0),
        TEXT_BRIGHT,
    );
    let pad = egui::vec2(8.0, 3.0);
    let size = egui::vec2(galley.size().x + pad.x * 2.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let popup_id = ui.make_persistent_id(id_salt);
    let is_open = ui.memory(|mem| mem.is_popup_open(popup_id));

    if resp.hovered() || is_open {
        let bg = if is_open {
            Color32::from_rgb(66, 72, 82)
        } else {
            Color32::from_rgb(58, 63, 72)
        };
        ui.painter().rect_filled(rect, Rounding::same(5.0), bg);
    }

    let text_pos = egui::pos2(
        rect.left() + pad.x,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, TEXT_BRIGHT);

    if resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    } else if any_menu_open && resp.hovered() && !is_open {
        ui.ctx().data_mut(|d| {
            d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
            d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
        });
        ui.memory_mut(|mem| mem.open_popup(popup_id));
    }

    egui::popup_below_widget(
        ui,
        popup_id,
        &resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(220.0);
            add_contents(ui);
        },
    );
}

fn vs_overflow_icon(ui: &mut egui::Ui, hamburger: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(5.0), Color32::from_rgb(58, 63, 72));
    }
    let col = Color32::from_rgb(204, 208, 214);
    let c = rect.center();
    let p = ui.painter();
    if hamburger {
        // Drei horizontale Linien (≡) wie in VS Code bei sehr schmalem Fenster
        let stroke = Stroke::new(1.4_f32, col);
        for dy in [-4.5_f32, 0.0_f32, 4.5_f32] {
            p.line_segment([egui::pos2(c.x - 6.0, c.y + dy), egui::pos2(c.x + 6.0, c.y + dy)], stroke);
        }
    } else {
        // Drei Punkte (...)
        for dx in [-4.5_f32, 0.0_f32, 4.5_f32] {
            p.circle_filled(egui::pos2(c.x + dx, c.y), 1.3_f32, col);
        }
    }
    resp.on_hover_text(tooltip)
}

#[allow(unused_variables)]
fn render_menu_file(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    if menu_item(ui, m.strings.tr("New Text File", "Neue Textdatei"), m.strings.tr("CTRL+N", "STRG+N")) {
        controller::execute_command(m, Command::NewTab, ctx);
    }
    if menu_item(ui, m.strings.tr("New File...", "Neue Datei..."), m.strings.tr("CTRL+ALT+Super+N", "STRG+ALT+Super+N")) {
        controller::new_file_with_dialog(m, ctx);
    }
    if menu_item(ui, m.strings.tr("New Window", "Neues Fenster"), m.strings.tr("CTRL+SHIFT+N", "STRG+UMSCHALTTASTE+N")) {
        controller::spawn_new_window(m, None);
    }
    vs_submenu_item(ui, "sub_file_profile", m.strings.tr("New Window with Profile", "Neues Fenster mit Profil"), |ui| {
        if menu_item(ui, m.strings.tr("Default", "Standard"), "") {
            controller::spawn_new_window(m, Some("Default"));
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Open File...", "Datei öffnen..."), m.strings.tr("CTRL+O", "STRG+O")) {
        controller::open_single_file(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Open Folder...", "Ordner öffnen..."), m.strings.tr("CTRL+K CTRL+O", "STRG+K STRG+O")) {
        controller::execute_command(m, Command::OpenFolder, ctx);
    }
    if menu_item(ui, m.strings.tr("Open Workspace from File...", "Arbeitsbereich aus Datei öffnen..."), "") {
        controller::open_workspace_from_file(m);
    }
    vs_submenu_item(ui, "sub_file_recent", m.strings.tr("Open Recent", "Zuletzt verwendete Dateien öffnen"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.tr("No recent files", "Keine zuletzt verwendeten Dateien"), "", false);
        } else {
            let mut pick: Option<usize> = None;
            for (idx, t) in m.tabs.iter().enumerate() {
                let name = t.path.as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t.title.clone());
                if menu_item(ui, &name, "") {
                    pick = Some(idx);
                }
            }
            if let Some(idx) = pick {
                focus_tab_across_groups(m, idx);
            }
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Add Folder to Workspace...", "Ordner zu Arbeitsbereich hinzufügen..."), "") {
        controller::add_folder_to_workspace(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Save Workspace As...", "Arbeitsbereich speichern unter..."), "", m.workspace_root.is_some()) {
        controller::save_workspace_as(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Duplicate Workspace", "Arbeitsbereich duplizieren"), "", m.workspace_root.is_some()) {
        controller::duplicate_workspace(m);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Save", "Speichern"), m.strings.tr("CTRL+S", "STRG+S"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::SaveActiveTab, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Save As...", "Speichern unter..."), m.strings.tr("CTRL+SHIFT+S", "STRG+UMSCHALTTASTE+S"), !m.tabs.is_empty()) {
        controller::save_active_tab_as(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Save All", "Alles speichern"), "", !m.tabs.is_empty()) {
        controller::save_all_tabs(m);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_file_share", m.strings.tr("Share", "Freigeben"), |ui| {
        if menu_item_enabled(ui, m.strings.tr("Copy Workspace Path", "Arbeitsbereichspfad kopieren"), "", m.workspace_root.is_some()) {
            if let Some(ws) = &m.workspace_root {
                ctx.copy_text(ws.display().to_string());
                m.status_message = m.strings.tr("Workspace path copied.", "Arbeitsbereichspfad kopiert.").to_string();
            }
        }
        let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
        if menu_item_enabled(ui, m.strings.tr("Copy Active File Path", "Pfad der aktiven Datei kopieren"), "", active_path.is_some()) {
            if let Some(p) = active_path {
                ctx.copy_text(p.display().to_string());
                m.status_message = m.strings.tr("File path copied.", "Dateipfad kopiert.").to_string();
            }
        }
    });
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Auto Save", "Automatisch speichern"), "", m.auto_save) {
        m.auto_save = !m.auto_save;
        m.status_message = if m.auto_save {
            m.strings.tr("Auto Save enabled.", "Automatisch speichern aktiviert.").to_string()
        } else {
            m.strings.tr("Auto Save disabled.", "Automatisch speichern deaktiviert.").to_string()
        };
    }
    vs_submenu_item(ui, "sub_file_prefs", m.strings.tr("Preferences", "Einstellungen"), |ui| {
        if menu_item(ui, m.strings.tr("Reload agents.json", "agents.json neu laden"), "") {
            controller::reload_agents_config(m);
        }
        if menu_item(ui, m.strings.tr("Extensions", "Erweiterungen"), m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X")) {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Extensions;
        }
    });
    ui.separator();
    let has_saved_file = m.tabs.get(m.active_tab).and_then(|t| t.path.as_ref()).is_some();
    if menu_item_enabled(ui, m.strings.tr("Revert File", "Datei wiederherstellen"), "", has_saved_file) {
        controller::revert_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Close Editor", "Editor schließen"), m.strings.tr("CTRL+W", "STRG+W"), !m.tabs.is_empty()) {
        controller::execute_command(m, Command::CloseActiveTab, ctx);
    }
    if menu_item(ui, m.strings.tr("Close Window", "Fenster schließen"), "ALT+F4") {
        controller::execute_command(m, Command::Quit, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Exit", "Beenden"), m.strings.tr("CTRL+Q", "STRG+Q")) {
        controller::execute_command(m, Command::Quit, ctx);
    }
}

#[allow(unused_variables)]
fn render_menu_edit(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.tr("Undo", "Rückgängig"), m.strings.tr("CTRL+Z", "STRG+Z"), !m.undo_stack.is_empty()) {
        if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.redo_stack.push(tab.content.clone());
            tab.content = prev;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Redo", "Wiederholen"), m.strings.tr("CTRL+Y", "STRG+Y"), !m.redo_stack.is_empty()) {
        if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.undo_stack.push(tab.content.clone());
            tab.content = next;
            tab.dirty = true;
            tab.sync_rope();
        }
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Cut", "Ausschneiden"), m.strings.tr("CTRL+X", "STRG+X"), has_tab) {
        controller::edit_cut(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Copy", "Kopieren"), m.strings.tr("CTRL+C", "STRG+C"), has_tab) {
        controller::edit_copy(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Paste", "Einfügen"), m.strings.tr("CTRL+V", "STRG+V"), has_tab) {
        controller::edit_paste(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Find", "Suchen"), m.strings.tr("CTRL+F", "STRG+F")) {
        m.show_find_bar = true;
    }
    if menu_item(ui, m.strings.tr("Replace", "Ersetzen"), m.strings.tr("CTRL+H", "STRG+H")) {
        m.show_find_bar = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Find in Files", "In Dateien suchen"), m.strings.tr("CTRL+SHIFT+F", "STRG+UMSCHALTTASTE+F")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.tr("Replace in Files", "In Dateien ersetzen"), m.strings.tr("CTRL+SHIFT+H", "STRG+UMSCHALTTASTE+H")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Toggle Line Comment", "Zeilenkommentar umschalten"), m.strings.tr("CTRL+SHIFT+7", "STRG+UMSCHALTTASTE+7"), has_tab) {
        controller::edit_toggle_line_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Toggle Block Comment", "Blockkommentar umschalten"), m.strings.tr("CTRL+SHIFT+A", "STRG+UMSCHALTTASTE+A"), has_tab) {
        controller::edit_toggle_block_comment(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Emmet: Expand Abbreviation", "Emmet: Abkürzung erweitern"), "Tab", has_tab) {
        controller::edit_emmet_expand(m, ctx);
    }
}

#[allow(unused_variables)]
fn render_menu_selection(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(370.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item_enabled(ui, m.strings.tr("Select All", "Alles auswählen"), m.strings.tr("CTRL+A", "STRG+A"), has_tab) {
        controller::selection_select_all(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Expand Selection", "Auswahl erweitern"), m.strings.tr("SHIFT+ALT+RightArrow", "UMSCHALTTASTE+ALT+RightArrow"), has_tab) {
        controller::selection_expand(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Shrink Selection", "Auswahl verkleinern"), m.strings.tr("SHIFT+ALT+LeftArrow", "UMSCHALTTASTE+ALT+LeftArrow"), has_tab) {
        controller::selection_shrink(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Copy Line Up", "Zeile nach oben kopieren"), m.strings.tr("CTRL+SHIFT+ALT+UpArrow", "STRG+UMSCHALTTASTE+ALT+UpArrow"), has_tab) {
        controller::selection_copy_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Copy Line Down", "Zeile nach unten kopieren"), m.strings.tr("CTRL+SHIFT+ALT+DownArrow", "STRG+UMSCHALTTASTE+ALT+DownArrow"), has_tab) {
        controller::selection_copy_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.tr("Move Line Up", "Zeile nach oben verschieben"), "ALT+UpArrow", has_tab) {
        controller::selection_move_line(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Move Line Down", "Zeile nach unten verschieben"), "ALT+DownArrow", has_tab) {
        controller::selection_move_line(m, ctx, false);
    }
    if menu_item_enabled(ui, m.strings.tr("Duplicate Selection", "Auswahl duplizieren"), "", has_tab) {
        controller::selection_duplicate(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursor Above", "Cursor oberhalb hinzufügen"), m.strings.tr("SHIFT+ALT+UpArrow", "UMSCHALTTASTE+ALT+UpArrow"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursor Below", "Cursor unterhalb hinzufügen"), m.strings.tr("SHIFT+ALT+DownArrow", "UMSCHALTTASTE+ALT+DownArrow"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Add Cursors to Line Ends", "Cursor an Zeilenenden hinzufügen"), m.strings.tr("SHIFT+ALT+I", "UMSCHALTTASTE+ALT+I"), false);
    if menu_item_enabled(ui, m.strings.tr("Add Next Occurrence", "Nächstes Vorkommen hinzufügen"), m.strings.tr("CTRL+D", "STRG+D"), has_tab) {
        controller::selection_jump_occurrence(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Add Previous Occurrence", "Vorheriges Vorkommen hinzufügen"), "", has_tab) {
        controller::selection_jump_occurrence(m, ctx, false);
    }
    let _ = menu_item_enabled(ui, m.strings.tr("Select All Occurrences", "Alle Vorkommen auswählen"), m.strings.tr("CTRL+SHIFT+L", "STRG+UMSCHALTTASTE+L"), false);
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Switch to Ctrl+Click for Multi-Cursor", "Für Multi-Cursor zu STRG+Mausklick wechseln"), "", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Column Selection Mode", "Modus für Spaltenauswahl"), "", false);
}

#[allow(unused_variables)]
fn render_menu_view(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.tr("Command Palette...", "Befehlspalette..."), m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.tr("Open View...", "Ansicht öffnen..."), "") {
        m.command_center_open = true;
        m.command_center_query = ">".to_string();
    }
    ui.separator();
    vs_submenu_item(ui, "sub_view_appearance", m.strings.tr("Appearance", "Darstellung"), |ui| {
        if menu_item_checked(ui, m.strings.tr("Primary Side Bar", "Primäre Seitenleiste"), m.strings.tr("CTRL+B", "STRG+B"), m.show_left_sidebar) {
            m.show_left_sidebar = !m.show_left_sidebar;
        }
        if menu_item_checked(ui, m.strings.tr("Panel", "Panel"), m.strings.tr("CTRL+J", "STRG+J"), m.show_bottom_panel) {
            m.show_bottom_panel = !m.show_bottom_panel;
        }
        if menu_item_checked(ui, m.strings.tr("Secondary Side Bar (Chat)", "Sekundäre Seitenleiste (Chat)"), m.strings.tr("CTRL+ALT+B", "STRG+ALT+B"), m.show_right_chat) {
            m.show_right_chat = !m.show_right_chat;
        }
    });
    vs_submenu_item(ui, "sub_view_layout", m.strings.tr("Editor Layout", "Editorlayout"), |ui| {
        if menu_item(ui, m.strings.tr("Split Right", "Rechts teilen"), "") {
            m.split_group_right(m.active_group);
        }
    });
    ui.separator();
    if menu_item(ui, "Explorer", m.strings.tr("CTRL+SHIFT+E", "STRG+UMSCHALTTASTE+E")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Explorer;
    }
    if menu_item(ui, m.strings.tr("Search", "Suchen"), m.strings.tr("CTRL+SHIFT+F", "STRG+UMSCHALTTASTE+F")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    if menu_item(ui, m.strings.tr("Source Control", "Quellcode verwaltung"), m.strings.tr("CTRL+SHIFT+G", "STRG+UMSCHALTTASTE+G")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Git;
    }
    if menu_item(ui, m.strings.tr("Run", "Ausführen"), m.strings.tr("CTRL+SHIFT+D", "STRG+UMSCHALTTASTE+D")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Debug;
    }
    if menu_item(ui, m.strings.tr("Extensions", "Erweiterungen"), m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X")) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
        if !m.ext_initial_loaded {
            m.ext_initial_loaded = true;
            controller::search_openvsx(m);
        }
    }
    if menu_item(ui, m.strings.tr("Testing", "Testen"), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Testing;
    }
    ui.separator();
    if menu_item(ui, "Chat", m.strings.tr("CTRL+ALT+I", "STRG+ALT+I")) {
        m.show_right_chat = !m.show_right_chat;
    }
    if menu_item(ui, "Browser", m.strings.tr("CTRL+SHIFT+ALT+7", "STRG+UMSCHALTTASTE+ALT+7")) {
        controller::open_view_browser(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Problems", "Probleme"), m.strings.tr("CTRL+SHIFT+M", "STRG+UMSCHALTTASTE+M")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Problems;
    }
    if menu_item(ui, m.strings.tr("Output", "Ausgabe"), m.strings.tr("CTRL+K CTRL+H", "STRG+K STRG+H")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Output;
    }
    if menu_item(ui, m.strings.tr("Debug Console", "Debugging-Konsole"), m.strings.tr("CTRL+SHIFT+Y", "STRG+UMSCHALTTASTE+Y")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::DebugConsole;
    }
    if menu_item(ui, "Terminal", m.strings.tr("CTRL+SHIFT+`", "STRG+UMSCHALTTASTE+´")) {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Terminal;
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Word Wrap", "Zeilenumbruch"), "ALT+Z", m.word_wrap) {
        m.word_wrap = !m.word_wrap;
        m.status_message = if m.word_wrap {
            m.strings.tr("Word Wrap enabled.", "Zeilenumbruch aktiviert.").to_string()
        } else {
            m.strings.tr("Word Wrap disabled.", "Zeilenumbruch deaktiviert.").to_string()
        };
    }
}

#[allow(unused_variables)]
fn render_menu_go(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(360.0);
    let has_tab = !m.tabs.is_empty();
    let can_back = m.nav_pos > 0 && !m.nav_history.is_empty();
    let can_fwd = m.nav_pos + 1 < m.nav_history.len();
    if menu_item_enabled(ui, m.strings.tr("Back", "Zurück"), m.strings.tr("CTRL+ALT+-", "STRG+ALT+-"), can_back) {
        m.nav_pos -= 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Forward", "Weiterleiten"), m.strings.tr("CTRL+SHIFT+-", "STRG+UMSCHALTTASTE+-"), can_fwd) {
        m.nav_pos += 1;
        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
            focus_tab_across_groups(m, t_idx);
        }
    }
    if menu_item_enabled(ui, m.strings.tr("Last Edit Location", "Position der letzten Bearbeitung"), m.strings.tr("CTRL+K CTRL+Q", "STRG+K STRG+Q"), m.last_edit_location.is_some()) {
        controller::go_last_edit_location(m, ctx);
    }
    ui.separator();
    vs_submenu_item(ui, "sub_go_editor", m.strings.tr("Switch Editor", "Editor wechseln"), |ui| {
        if m.tabs.is_empty() {
            let _ = menu_item_enabled(ui, m.strings.tr("No open editors", "Keine offenen Editoren"), "", false);
        } else {
            let mut pick: Option<usize> = None;
            for (idx, t) in m.tabs.iter().enumerate() {
                let name = t.path.as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t.title.clone());
                if menu_item(ui, &name, "") {
                    pick = Some(idx);
                }
            }
            if let Some(idx) = pick {
                focus_tab_across_groups(m, idx);
            }
        }
    });
    vs_submenu_item(ui, "sub_go_group", m.strings.tr("Switch Group", "Gruppe wechseln"), |ui| {
        for g_i in 0..m.groups.len().max(1) {
            let label = format!("{} {}", m.strings.tr("Group", "Gruppe"), g_i + 1);
            if menu_item(ui, &label, "") {
                m.active_group = g_i.min(m.groups.len().saturating_sub(1));
            }
        }
    });
    ui.separator();
    if menu_item(ui, m.strings.tr("Go to File...", "Gehe zu Datei..."), m.strings.tr("CTRL+P", "STRG+P")) {
        m.command_center_open = true;
        m.command_center_query.clear();
    }
    if menu_item(ui, m.strings.tr("Go to Symbol in Workspace...", "Zu Symbol in Arbeitsbereich wechseln..."), m.strings.tr("CTRL+T", "STRG+T")) {
        m.command_center_open = true;
        m.command_center_query = "#".to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Go to Symbol in Editor...", "Zu Symbol im Editor wechseln..."), m.strings.tr("CTRL+SHIFT+O", "STRG+UMSCHALTTASTE+O")) {
        m.command_center_open = true;
        m.command_center_query = "@".to_string();
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Definition", "Gehe zu Definition"), "F12", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Declaration", "Gehe zu Deklaration"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Type Definition", "Zur Typdefinition wechseln"), "", has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Implementations", "Gehe zu Implementierungen"), m.strings.tr("CTRL+F12", "STRG+F12"), has_tab) {
        controller::go_to_definition(m, ctx);
    }
    if menu_item_enabled(ui, m.strings.tr("Go to References", "Gehe zu Verweisen"), m.strings.tr("SHIFT+F12", "UMSCHALTTASTE+F12"), has_tab) {
        controller::go_to_references(m, ctx);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Go to Line/Column...", "Gehe zu Zeile/Spalte..."), m.strings.tr("CTRL+G", "STRG+G"), has_tab) {
        m.show_goto_line = true;
    }
    if menu_item_enabled(ui, m.strings.tr("Go to Bracket", "Gehe zu Klammer"), "", has_tab) {
        controller::go_to_matching_bracket(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Next Problem", "Nächstes Problem"), "F8") {
        controller::go_to_problem(m, ctx, true);
    }
    if menu_item(ui, m.strings.tr("Previous Problem", "Vorheriges Problem"), m.strings.tr("SHIFT+F8", "UMSCHALTTASTE+F8")) {
        controller::go_to_problem(m, ctx, false);
    }
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Next Change", "Nächste Änderung"), "ALT+F3", has_tab) {
        controller::go_to_git_change(m, ctx, true);
    }
    if menu_item_enabled(ui, m.strings.tr("Previous Change", "Vorherige Änderung"), m.strings.tr("SHIFT+ALT+F3", "UMSCHALTTASTE+ALT+F3"), has_tab) {
        controller::go_to_git_change(m, ctx, false);
    }
}

#[allow(unused_variables)]
fn render_menu_run(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    let has_bps = !m.debug.breakpoints.is_empty();
    let has_disabled_bps = !m.disabled_breakpoints.is_empty();
    let launch_exists = m.workspace_root.as_ref().map(|w| w.join(".vscode/launch.json").exists()).unwrap_or(false);

    if menu_item(ui, m.strings.tr("Start Debugging", "Debugging starten"), "F5") {
        controller::run_start_debugging(m);
    }
    if menu_item(ui, m.strings.tr("Run Without Debugging", "Ohne Debuggen ausführen"), m.strings.tr("CTRL+F5", "STRG+F5")) {
        controller::terminal_run_active_file(m);
    }
    let _ = menu_item_enabled(ui, m.strings.tr("Stop Debugging", "Debugging beenden"), m.strings.tr("SHIFT+F5", "UMSCHALTTASTE+F5"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Restart Debugging", "Debugging erneut starten"), m.strings.tr("CTRL+SHIFT+F5", "STRG+UMSCHALTTASTE+F5"), false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Open Configurations", "Konfigurationen öffnen"), "", launch_exists) {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Add Configuration...", "Konfiguration hinzufügen..."), "") {
        controller::run_open_or_create_launch_json(m, ctx);
    }
    ui.separator();
    let _ = menu_item_enabled(ui, m.strings.tr("Step Over", "Prozedurschritt"), "F10", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Step Into", "Einzelschritt"), "F11", false);
    let _ = menu_item_enabled(ui, m.strings.tr("Step Out", "Rücksprung"), m.strings.tr("SHIFT+F11", "UMSCHALTTASTE+F11"), false);
    let _ = menu_item_enabled(ui, m.strings.tr("Continue", "Fortfahren"), "F5", false);
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Toggle Breakpoint", "Haltepunkt umschalten"), "F9", has_tab) {
        controller::debug_toggle_breakpoint_at_cursor(m, ctx);
    }
    vs_submenu_item(ui, "sub_run_new_bp", m.strings.tr("New Breakpoint", "Neuer Haltepunkt"), |ui| {
        if menu_item_enabled(ui, m.strings.tr("Breakpoint at Current Line", "Haltepunkt an aktueller Zeile"), "F9", has_tab) {
            controller::debug_toggle_breakpoint_at_cursor(m, ctx);
        }
    });
    ui.separator();
    if menu_item_enabled(ui, m.strings.tr("Enable All Breakpoints", "Alle Haltepunkte aktivieren"), "", has_disabled_bps) {
        controller::debug_enable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Disable All Breakpoints", "Alle Haltepunkte deaktivieren"), "", has_bps) {
        controller::debug_disable_all_breakpoints(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Remove All Breakpoints", "Alle Haltepunkte entfernen"), "", has_bps || has_disabled_bps) {
        controller::debug_remove_all_breakpoints(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Install Additional Debuggers...", "Zusätzliche Debugger installieren..."), "") {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Extensions;
    }
}

#[allow(unused_variables)]
fn render_menu_terminal(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(340.0);
    let has_tab = !m.tabs.is_empty();
    if menu_item(ui, m.strings.tr("New Terminal", "Neues Terminal"), m.strings.tr("CTRL+SHIFT+`", "STRG+UMSCHALTTASTE+´")) {
        controller::terminal_new(m);
    }
    if menu_item(ui, m.strings.tr("Split Terminal", "Terminal teilen"), m.strings.tr("CTRL+SHIFT+5", "STRG+UMSCHALTTASTE+5")) {
        controller::terminal_split(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Run Task...", "Aufgabe ausführen..."), "") {
        controller::terminal_run_task(m);
    }
    if menu_item(ui, m.strings.tr("Run Build Task...", "Buildaufgabe ausführen..."), m.strings.tr("CTRL+SHIFT+B", "STRG+UMSCHALTTASTE+B")) {
        controller::terminal_run_build_task(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Run Active File", "Aktive Datei ausführen"), "", has_tab) {
        controller::terminal_run_active_file(m);
    }
    if menu_item_enabled(ui, m.strings.tr("Run Selected Text", "Ausgewählten Text ausführen"), "", has_tab) {
        controller::terminal_run_selected_text(m, ctx);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Configure Tasks...", "Aufgaben konfigurieren..."), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Configure Default Build Task...", "Standardbuildaufgabe konfigurieren..."), "") {
        controller::terminal_open_or_create_tasks_json(m, ctx);
    }
}

#[allow(unused_variables)]
fn render_menu_help(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_min_width(350.0);
    if menu_item(ui, m.strings.tr("Welcome", "Willkommen"), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.tr("Show All Commands", "Alle Befehle anzeigen"), m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P")) {
        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if menu_item(ui, m.strings.tr("Documentation", "Dokumentation"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft#readme");
    }
    if menu_item(ui, m.strings.tr("Editor Playground", "Editor-Playground"), "") {
        controller::help_open_playground(m);
    }
    if menu_item(ui, m.strings.tr("Open Walkthrough...", "Exemplarische Vorgehensweise öffnen..."), "") {
        m.welcome_active = true;
    }
    if menu_item(ui, m.strings.tr("Show Release Notes", "Versionshinweise anzeigen"), "") {
        controller::help_open_release_notes(m);
    }
    if menu_item(ui, m.strings.tr("Get Started with Accessibility Features", "Erste Schritte mit Barrierefreiheitsfeatures"), "") {
        controller::help_open_accessibility(m);
    }
    if menu_item(ui, m.strings.tr("Ask @codecraft", "@codecraft fragen"), "") {
        m.show_right_chat = true;
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Keyboard Shortcuts Reference", "Referenz für Tastenkombinationen"), m.strings.tr("CTRL+K CTRL+R", "STRG+K STRG+R")) {
        controller::help_open_shortcuts_ref(m);
    }
    if menu_item(ui, m.strings.tr("Video Tutorials", "Videotutorials"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/results?search_query=rust+programming+tutorial");
    }
    if menu_item(ui, m.strings.tr("Tips and Tricks", "Tipps und Tricks"), "") {
        controller::help_open_tips(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Join Us on YouTube", "Folgen Sie uns auf YouTube"), "") {
        controller::open_url_in_browser(m, "https://www.youtube.com/");
    }
    if menu_item(ui, m.strings.tr("Search Feature Requests", "Featureanforderungen suchen"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues");
    }
    if menu_item(ui, m.strings.tr("Report Issue", "Problem melden"), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues/new");
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("View License", "Lizenz anzeigen"), "") {
        controller::help_open_license(m);
    }
    if menu_item(ui, m.strings.tr("Privacy Statement", "Datenschutzbestimmungen"), "") {
        controller::help_open_privacy(m);
    }
    ui.separator();
    if menu_item_checked(ui, m.strings.tr("Toggle Developer Tools", "Entwicklungstools umschalten"), "", controller::is_devtools_enabled(ctx)) {
        controller::help_toggle_devtools(m, ctx);
    }
    if menu_item(ui, m.strings.tr("Open Process Explorer", "Prozess-Explorer öffnen"), "") {
        controller::help_open_process_explorer(m);
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("Check for Updates...", "Nach Updates suchen..."), "") {
        controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/releases");
        m.status_message = m.strings.tr("Current version: CodeCraft v0.1.0", "Aktuelle Version: CodeCraft v0.1.0").to_string();
    }
    ui.separator();
    if menu_item(ui, m.strings.tr("About", "Info"), "") {
        m.show_about = true;
        m.status_message = "CodeCraft v0.1.0 (MVC / Agent-First)".into();
    }
}

#[allow(unused_variables)]
fn render_menu_more(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    vs_submenu_item(ui, "sub_more_run", m.strings.tr("Run", "Ausführen"), |ui| {
        render_menu_run(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_terminal", "Terminal", |ui| {
        render_menu_terminal(ui, ctx, m);
    });
    vs_submenu_item(ui, "sub_more_help", m.strings.tr("Help", "Hilfe"), |ui| {
        render_menu_help(ui, ctx, m);
    });
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Z)) {
        m.word_wrap = !m.word_wrap;
    }
    if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::B)) {
        controller::terminal_run_build_task(m);
    }
    if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F5)) {
        controller::terminal_run_active_file(m);
    } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::F5)) {
        controller::run_start_debugging(m);
    }
    if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::F9)) {
        controller::debug_toggle_breakpoint_at_cursor(m, ctx);
    }
    egui::TopBottomPanel::top("top_bar")
        .exact_height(34.0)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(8.0, 4.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            // VS-Code-Optik: rahmenlose Menü-Buttons mit abgerundetem Hover-Effekt
            ui.spacing_mut().button_padding = egui::vec2(7.0, 3.0);
            ui.visuals_mut().button_frame = false;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 63, 72);
            ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgb(58, 63, 72);
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
            ui.visuals_mut().widgets.hovered.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.active.weak_bg_fill = Color32::from_rgb(68, 74, 84);
            ui.visuals_mut().widgets.active.bg_fill = Color32::from_rgb(68, 74, 84);
            ui.visuals_mut().widgets.active.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.open.weak_bg_fill = Color32::from_rgb(62, 68, 78);
            ui.visuals_mut().widgets.open.bg_fill = Color32::from_rgb(62, 68, 78);
            ui.visuals_mut().widgets.open.rounding = Rounding::same(5.0);
            ui.scope(|ui| {
                let row_rect = ui.max_rect();
                let total_w = row_rect.width();
                let right_w = 118.0_f32;
                let center_w = (total_w * 0.46)
                    .clamp(250.0, 580.0)
                    .min((total_w - right_w - 72.0).max(180.0));
                let ideal_cx = (total_w - center_w) * 0.5;
                let min_cx = 64.0_f32;
                let max_cx = (total_w - right_w - center_w - 8.0).max(min_cx);
                let center_x = ideal_cx.clamp(min_cx, max_cx);

                let left_rect = egui::Rect::from_min_max(
                    row_rect.min,
                    egui::pos2(row_rect.min.x + (center_x - 8.0).max(56.0), row_rect.max.y),
                );
                let center_rect = egui::Rect::from_min_max(
                    egui::pos2(row_rect.min.x + center_x, row_rect.min.y),
                    egui::pos2(row_rect.min.x + center_x + center_w, row_rect.max.y),
                );
                let right_rect = egui::Rect::from_min_max(
                    egui::pos2(row_rect.max.x - right_w, row_rect.min.y),
                    row_rect.max,
                );
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    if let Some(tex) = &m.icon_tex {
                        ui.image((tex.id(), Vec2::splat(20.0)));
                        ui.add_space(6.0);
                    }
                    // DATEI
                    let menu_defs: [(&str, fn(&mut egui::Ui, &egui::Context, &mut CodeCraftModel)); 5] = [
                        (m.strings.tr("File", "Datei"), render_menu_file),
                        (m.strings.tr("Edit", "Bearbeiten"), render_menu_edit),
                        (m.strings.tr("Selection", "Auswahl"), render_menu_selection),
                        (m.strings.tr("View", "Anzeigen"), render_menu_view),
                        (m.strings.tr("Go", "Gehe zu"), render_menu_go),
                    ];

                    // Verfügbaren Platz in cols[0] abzüglich Overflow-Icon (`...` / `≡`) berechnen
                    let avail = (ui.available_width() - 32.0).max(0.0);
                    let mut used = 0.0_f32;
                    let mut visible_count = 0usize;
                    for (label, _) in &menu_defs {
                        let est_w = (label.chars().count() as f32) * 7.2 + 18.0;
                        if used + est_w <= avail {
                            used += est_w;
                            visible_count += 1;
                        } else {
                            break;
                        }
                    }

                    let overflow_popup_id = ui.make_persistent_id("vs_overflow_menu_popup");
                    let any_top_menu_open = ui.memory(|mem| {
                        (0..menu_defs.len()).any(|i| {
                            mem.is_popup_open(ui.make_persistent_id(format!("vs_top_menu_{}", i)))
                        }) || mem.is_popup_open(overflow_popup_id)
                    });

                    // Sichtbare Menüs direkt in der Leiste anzeigen (Hover-Wechsel wenn ein Menü offen ist)
                    for (idx, (label, render_fn)) in menu_defs[..visible_count].iter().enumerate() {
                        let id_salt = format!("vs_top_menu_{}", idx);
                        vs_top_menu_button(ui, &id_salt, label, any_top_menu_open, |ui| {
                            render_fn(ui, ctx, m);
                        });
                    }

                    // Overflow-Button: `...` solange mind. 1 Menü sichtbar ist, sonst `≡` (3 Linien)
                    let is_hamburger = visible_count == 0;
                    let overflow_tip = if is_hamburger {
                        m.strings.tr("Application Menu", "Anwendungsmenü")
                    } else {
                        m.strings.tr("More...", "Mehr...")
                    };
                    let overflow_resp = vs_overflow_icon(ui, is_hamburger, overflow_tip);
                    let overflow_open = ui.memory(|mem| mem.is_popup_open(overflow_popup_id));
                    if overflow_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(overflow_popup_id));
                    } else if any_top_menu_open && overflow_resp.hovered() && !overflow_open {
                        ui.memory_mut(|mem| mem.open_popup(overflow_popup_id));
                    }
                    egui::popup_below_widget(
                        ui,
                        overflow_popup_id,
                        &overflow_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                        ui.set_min_width(180.0);
                        if visible_count < menu_defs.len() {
                            for (o_idx, (label, render_fn)) in menu_defs[visible_count..].iter().enumerate() {
                                let sid = format!("sub_overflow_{}", o_idx);
                                vs_submenu_item(ui, &sid, label, |ui| {
                                    render_fn(ui, ctx, m);
                                });
                            }
                            ui.separator();
                        }
                        render_menu_more(ui, ctx, m);
                    });
                });

                // --- VS Code Command Center (Zurück/Vor + Pill-Suchleiste + Agent-Button) ---
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(center_rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    // Geschlossene Tabs aus der Navigations-Historie bereinigen
                    let tab_len = m.tabs.len();
                    m.nav_history.retain(|&idx| idx < tab_len);
                    if !m.nav_history.is_empty() && m.nav_pos >= m.nav_history.len() {
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let current_tab = m.groups
                        .get(m.active_group)
                        .and_then(|g| g.tabs.get(g.active_tab).copied())
                        .filter(|&i| i < tab_len)
                        .unwrap_or_else(|| m.active_tab.min(tab_len.saturating_sub(1)));

                    if tab_len > 0 && m.nav_history.get(m.nav_pos) != Some(&current_tab) {
                        if !m.nav_history.is_empty() && m.nav_pos + 1 < m.nav_history.len() {
                            m.nav_history.truncate(m.nav_pos + 1);
                        }
                        m.nav_history.push(current_tab);
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let can_back = m.nav_pos > 0 && !m.nav_history.is_empty();
                    let can_fwd = m.nav_pos + 1 < m.nav_history.len();

                    let key_back = can_back && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft));
                    let key_fwd = can_fwd && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight));

                    if vs_nav_arrow(ui, true, can_back, m.strings.tr("Go Back (Alt+Left)", "Zurück (Alt+Links)")) || key_back {
                        m.nav_pos -= 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }
                    if vs_nav_arrow(ui, false, can_fwd, m.strings.tr("Go Forward (Alt+Right)", "Vorwärts (Alt+Rechts)")) || key_fwd {
                        m.nav_pos += 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }

                    ui.add_space(4.0);

                    // Einheitlicher VS-Code-Pill-Container (Suchfeld + | + Agent-Icon + Chevron)
                    let pill_w = (ui.available_width() - 36.0).max(170.0);
                    let mut search_rect = egui::Rect::NOTHING;

                    egui::Frame::none()
                        .fill(Color32::from_rgb(34, 37, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 71, 80)))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 1.5))
                        .show(ui, |ui| {
                            ui.set_width(pill_w);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                let text_w = (pill_w - 64.0).max(110.0);
                                let ws_hint = m.workspace_root
                                    .as_ref()
                                    .and_then(|p| p.file_name())
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| {
                                        m.strings.tr(
                                            "Search files (: line, @ symbol, > cmd)",
                                            "Dateien suchen (: Zeile, @ Symbol, > Befehl)",
                                        ).to_string()
                                    });

                                let search_resp = ui.add_sized(
                                    [text_w, 20.0],
                                    egui::TextEdit::singleline(&mut m.command_center_query)
                                        .frame(false)
                                        .hint_text(ws_hint),
                                );
                                search_rect = search_resp.rect;

                                if search_resp.gained_focus() || search_resp.changed() {
                                    m.command_center_open = true;
                                }

                                // Vertikaler Trennstrich wie in VS Code
                                let (div_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 16.0), egui::Sense::hover());
                                ui.painter().line_segment(
                                    [egui::pos2(div_rect.center().x, div_rect.top() + 1.0), egui::pos2(div_rect.center().x, div_rect.bottom() - 1.0)],
                                    Stroke::new(1.0_f32, Color32::from_rgb(72, 77, 86)),
                                );

                                // KI-Agenten-Toggle (Vektor-Icon)
                                if vs_agent_button(
                                    ui,
                                    m.show_right_chat,
                                    m.strings.tr("Toggle AI Agent Chat", "KI-Agenten-Chat umschalten"),
                                ) {
                                    m.show_right_chat = !m.show_right_chat;
                                }

                                // Vektor-Chevron mit Dropdown-Menü
                                let chev_resp = vs_chevron_button(
                                    ui,
                                    m.strings.tr("Agent & Quick Actions", "Agent & Schnellaktionen"),
                                );
                                let chev_popup = ui.make_persistent_id("vs_agent_chevron_popup");
                                if chev_resp.clicked() {
                                    ui.memory_mut(|mem| mem.toggle_popup(chev_popup));
                                }
                                egui::popup_below_widget(ui, chev_popup, &chev_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                                    ui.set_min_width(190.0);
                                    if ui.button(m.strings.tr("Open Agent Chat", "Agenten-Chat öffnen")).clicked() {
                                        m.show_right_chat = true;
                                    }
                                    if ui.button(m.strings.tr("Command Palette (>)", "Befehlspalette (>)")).clicked() {
                                        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                                    }
                                    if ui.button(m.strings.tr("Search in Workspace (%)", "Im Workspace suchen (%)")).clicked() {
                                        m.show_left_sidebar = true;
                                        m.sidebar_mode = SidebarMode::Search;
                                    }
                                });
                            });
                        });

                    ui.add_space(4.0);
                    let agent_hotkey = ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::A));
                    if vs_agent_window_button(
                        ui,
                        m.agent_window_open,
                        m.strings.tr(
                            "Open in Agent Window (Ctrl+Shift+Alt+A)",
                            "Im Agenten-Fenster öffnen (STRG+UMSCHALTTASTE+ALT+A)",
                        ),
                    ) || agent_hotkey
                    {
                        m.agent_window_open = !m.agent_window_open;
                    }

                    // VS-Code Quick-Pick Dropdown direkt unter der Pill-Suchleiste
                    if m.command_center_open {
                        let popup_pos = egui::pos2(search_rect.left() - 8.0, search_rect.bottom() + 6.0);
                        egui::Area::new(egui::Id::new("command_center_popup"))
                            .fixed_pos(popup_pos)
                            .order(egui::Order::Foreground)
                            .show(ctx, |ui| {
                                egui::Frame::popup(ui.style())
                                    .fill(Color32::from_rgb(31, 34, 39))
                                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 71, 80)))
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(Margin::same(6.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(pill_w.max(420.0));
                                        let q = m.command_center_query.trim().to_string();

                                        // Modus "@": Symbole im aktuellen Editor auflisten
                                        if let Some(sym_filter) = q.strip_prefix('@') {
                                            ui.label(RichText::new(m.strings.tr("Symbols in Active Editor", "Symbole im aktiven Editor")).size(10.5).color(TEXT_MUTED));
                                            if let Some(tab) = m.tabs.get(current_tab) {
                                                let sf = sym_filter.trim().to_lowercase();
                                                let mut found = 0usize;
                                                for (idx, line) in tab.content.lines().enumerate() {
                                                    let t = line.trim();
                                                    let is_sym = t.starts_with("pub fn ")
                                                        || t.starts_with("fn ")
                                                        || t.starts_with("pub struct ")
                                                        || t.starts_with("struct ")
                                                        || t.starts_with("enum ")
                                                        || t.starts_with("def ")
                                                        || t.starts_with("class ")
                                                        || t.starts_with("function ");
                                                    if is_sym && (sf.is_empty() || t.to_lowercase().contains(&sf)) {
                                                        found += 1;
                                                        let label = format!("{}:{}  {}", m.strings.tr("Line", "Zeile"), idx + 1, t);
                                                        if ui.selectable_label(false, label).clicked() {
                                                            m.status_message = format!("{} {}", m.strings.tr("Symbol at line", "Symbol in Zeile"), idx + 1);
                                                            m.command_center_open = false;
                                                        }
                                                        if found >= 15 {
                                                            break;
                                                        }
                                                    }
                                                }
                                                if found == 0 {
                                                    ui.label(RichText::new(m.strings.tr("No matching symbols", "Keine passenden Symbole")).size(11.0).color(TEXT_MUTED));
                                                }
                                            }
                                        } else {
                                            let items: Vec<(&str, &str, &str)> = vec![
                                                (m.strings.tr("Go to File", "Zu Datei wechseln"), "Ctrl+P", "file"),
                                                (m.strings.tr("Show and Run Commands  >", "Befehle anzeigen und ausführen  >"), "Ctrl+Shift+P", "cmd"),
                                                (m.strings.tr("Search for Text  %", "Nach Text suchen  %"), "", "text"),
                                                (m.strings.tr("Open Quick Chat", "Schnellchat öffnen"), "Ctrl+Shift+Alt+L", "chat"),
                                                (m.strings.tr("Go to Symbol in Editor  @", "Gehe zu Symbol im Editor  @"), "Ctrl+Shift+O", "symbol"),
                                                (m.strings.tr("Start Debugging  debug", "Debuggen starten  debug"), "F5", "debug"),
                                                (m.strings.tr("Close Menu", "Schließen"), "Esc", "close"),
                                            ];

                                            for (label, shortcut, action) in items {
                                                if !q.is_empty() && !q.starts_with('>') && !q.starts_with('%') {
                                                    if !label.to_lowercase().contains(&q.to_lowercase()) && action != "close" {
                                                        continue;
                                                    }
                                                }
                                                ui.horizontal(|ui| {
                                                    if ui.selectable_label(false, label).clicked() {
                                                        match action {
                                                            "cmd" => controller::execute_command(m, Command::ToggleCommandPalette, ctx),
                                                            "text" => {
                                                                m.show_left_sidebar = true;
                                                                m.sidebar_mode = SidebarMode::Search;
                                                            }
                                                            "chat" => m.show_right_chat = true,
                                                            "symbol" => {
                                                                m.command_center_query = "@".to_string();
                                                                return;
                                                            }
                                                            "debug" => {
                                                                m.show_bottom_panel = true;
                                                                m.bottom_tab = BottomTab::Terminal;
                                                            }
                                                            "file" => m.command_center_query.clear(),
                                                            _ => {}
                                                        }
                                                        m.command_center_open = false;
                                                    }
                                                    if !shortcut.is_empty() {
                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                            ui.label(RichText::new(shortcut).size(10.5).color(TEXT_MUTED));
                                                        });
                                                    }
                                                });
                                            }

                                            if !m.tabs.is_empty() {
                                                ui.separator();
                                                ui.label(RichText::new(m.strings.tr("Recently Opened", "Zuletzt geöffnet")).size(10.5).color(TEXT_MUTED));
                                                let ql = q.to_lowercase();
                                                let mut pick_tab: Option<usize> = None;
                                                for (idx, t) in m.tabs.iter().enumerate() {
                                                    let name = t.path.as_ref()
                                                        .and_then(|p| p.file_name())
                                                        .map(|n| n.to_string_lossy().to_string())
                                                        .unwrap_or_else(|| t.title.clone());
                                                    if !ql.is_empty() && !name.to_lowercase().contains(&ql) {
                                                        continue;
                                                    }
                                                    if ui.selectable_label(idx == current_tab, name).clicked() {
                                                        pick_tab = Some(idx);
                                                    }
                                                }
                                                if let Some(idx) = pick_tab {
                                                    focus_tab_across_groups(m, idx);
                                                    m.command_center_open = false;
                                                }
                                            }
                                        }
                                    });
                            });

                        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                            m.command_center_open = false;
                        }
                    }
                });
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_rect).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
                    if layout_icon(ui, m.show_right_chat, 2, m.strings.tr("Agent Chat (Ctrl+Alt+I)", "Agent-Chat (Strg+Alt+I)")) {
                        m.show_right_chat = !m.show_right_chat;
                    }
                    if layout_icon(ui, m.show_bottom_panel, 1, m.strings.tr("Toggle Panel (Ctrl+J)", "Panel umschalten (Strg+J)")) {
                        m.show_bottom_panel = !m.show_bottom_panel;
                    }
                    if layout_icon(ui, m.show_left_sidebar, 0, m.strings.tr("Toggle Primary Side Bar (Ctrl+B)", "Linke Seitenleiste (Strg+B)")) {
                        m.show_left_sidebar = !m.show_left_sidebar;
                    }
                                    vs_layout_customize_button(ui, m);
                });
            });
        });

    // 2. STATUSLEISTE
    render_agent_window(ctx, m);
}
