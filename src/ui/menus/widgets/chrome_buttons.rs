use eframe::egui::{self, Pos2, Rect, Rounding, Stroke, Vec2};
use crate::model::CodeCraftModel;



pub(in crate::ui::menus) fn layout_icon(ui: &mut egui::Ui, active: bool, kind: u8, tip: &str) -> bool {
    let size = Vec2::splat(22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    let col = if active || resp.hovered() { crate::ui::theme::current(ui.ctx()).text_bright } else { crate::ui::theme::current(ui.ctx()).text_muted };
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




pub(in crate::ui::menus) fn vs_nav_arrow(ui: &mut egui::Ui, left: bool, enabled: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }
    let col = if enabled { crate::ui::theme::current(ui.ctx()).text_bright } else { let p = crate::ui::theme::current(ui.ctx()); crate::ui::theme::blend(p.text_muted, p.bg_chrome, 0.45) };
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

pub(in crate::ui::menus) fn vs_agent_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }
    let pal = crate::ui::theme::current(ui.ctx());
    let col = if active { pal.accent } else { pal.text_bright };
    let stroke = Stroke::new(1.25_f32, col);
    let p = ui.painter();
    let c = rect.center();
    let bubble = egui::Rect::from_center_size(egui::pos2(c.x - 1.5, c.y - 0.5), egui::vec2(11.0, 8.5));
    p.rect_stroke(bubble, Rounding::same(2.0), stroke);
    p.line_segment([egui::pos2(bubble.left() + 2.5, bubble.bottom()), egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0)], stroke);
    p.line_segment([egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0), egui::pos2(bubble.left() + 5.5, bubble.bottom())], stroke);
    // Kleiner KI-Funke oben rechts
    let sp = egui::pos2(bubble.right() + 1.5, bubble.top() - 1.0);
    let sp_stroke = Stroke::new(1.2_f32, if active { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).text_bright });
    p.line_segment([egui::pos2(sp.x - 2.3, sp.y), egui::pos2(sp.x + 2.3, sp.y)], sp_stroke);
    p.line_segment([egui::pos2(sp.x, sp.y - 2.3), egui::pos2(sp.x, sp.y + 2.3)], sp_stroke);
    resp.on_hover_text(tooltip).clicked()
}

pub(in crate::ui::menus) fn vs_chevron_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }
    let c = rect.center();
    let stroke = Stroke::new(1.3_f32, crate::ui::theme::current(ui.ctx()).text_bright);
    ui.painter().line_segment([egui::pos2(c.x - 3.5, c.y - 1.5), egui::pos2(c.x, c.y + 2.0)], stroke);
    ui.painter().line_segment([egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 3.5, c.y - 1.5)], stroke);
    resp.on_hover_text(tooltip)
}

pub(in crate::ui::menus) fn vs_layout_customize_button(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }
    let col = crate::ui::theme::current(ui.ctx()).text_bright;
    let stroke = Stroke::new(1.2_f32, col);
    let c = rect.center();
    let p = ui.painter();
    // 4-Felder-Icon (Customize Layout wie gewohnt)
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


pub(in crate::ui::menus) fn vs_agent_window_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
    if resp.hovered() || active {
        ui.painter().rect_filled(
            rect,
            Rounding::same(5.0),
            if active { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).hover_bg },
        );
    }
    let pal = crate::ui::theme::current(ui.ctx());
    let col = if active { crate::ui::theme::contrast_on(pal.accent) } else { pal.text_bright };
    let stroke = Stroke::new(1.3_f32, col);
    let c = rect.center();
    let p = ui.painter();
    // Sechseck-Rahmen mit Schrägstrich (Icon für Agenten-Fenster)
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

pub(in crate::ui::menus) fn focus_tab_across_groups(m: &mut CodeCraftModel, t_idx: usize) {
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



