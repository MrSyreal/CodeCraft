mod manage_menu;

use eframe::egui::{self, Margin, Rect, Rounding, Stroke, Vec2};
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};


fn activity_icon(ui: &mut egui::Ui, mode: SidebarMode, active: bool, tip: &str) -> bool {
    let pal = crate::ui::theme::current(ui.ctx());
    let size = Vec2::splat(38.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    if active {
        ui.painter().line_segment(
            [rect.left_top() + Vec2::new(1.0, 4.0), rect.left_bottom() + Vec2::new(1.0, -4.0)],
            Stroke::new(2.0_f32, pal.accent),
        );
    }
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), pal.hover_bg);
    }
    let c = rect.center();
    let col = if active || resp.hovered() { pal.text_bright } else { pal.text_muted };
    let stroke = Stroke::new(1.6_f32, col);
    let p = ui.painter();
    match mode {
        SidebarMode::Explorer => {
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-2.0, -2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), stroke);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(2.0, 2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), pal.bg_chrome);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(2.0, 2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), stroke);
        }
        SidebarMode::Search => {
            p.circle_stroke(c + Vec2::new(-2.0, -2.0), 6.5, stroke);
            p.line_segment([c + Vec2::new(3.0, 3.0), c + Vec2::new(8.0, 8.0)], stroke);
        }
        SidebarMode::Git => {
            p.circle_stroke(c + Vec2::new(-5.0, -6.0), 2.5, stroke);
            p.circle_stroke(c + Vec2::new(-5.0, 6.0), 2.5, stroke);
            p.circle_stroke(c + Vec2::new(5.0, -1.0), 2.5, stroke);
            p.line_segment([c + Vec2::new(-5.0, -3.5), c + Vec2::new(-5.0, 3.5)], stroke);
            p.line_segment([c + Vec2::new(-5.0, 3.5), c + Vec2::new(5.0, 1.5)], stroke);
        }
        SidebarMode::Debug => {
            let pts = vec![c + Vec2::new(-5.0, -7.0), c + Vec2::new(7.0, 0.0), c + Vec2::new(-5.0, 7.0)];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        SidebarMode::Extensions => {
            let b = Vec2::splat(6.5);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-4.5, -4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-4.5, 4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(4.5, 4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(5.5, -5.5), b), Rounding::same(1.0), stroke);
        }
        SidebarMode::Testing => {
            let pts = vec![
                c + Vec2::new(-3.0, -7.0),
                c + Vec2::new(3.0, -7.0),
                c + Vec2::new(3.0, -2.0),
                c + Vec2::new(7.5, 7.0),
                c + Vec2::new(-7.5, 7.0),
                c + Vec2::new(-3.0, -2.0),
            ];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        SidebarMode::Database => {
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(0.0, -5.0), Vec2::new(13.0, 4.5)), Rounding::same(2.2), stroke);
            p.line_segment([c + Vec2::new(-6.5, -5.0), c + Vec2::new(-6.5, 5.5)], stroke);
            p.line_segment([c + Vec2::new(6.5, -5.0), c + Vec2::new(6.5, 5.5)], stroke);
            p.line_segment([c + Vec2::new(-6.5, 0.5), c + Vec2::new(6.5, 0.5)], stroke);
            p.line_segment([c + Vec2::new(-6.5, 5.5), c + Vec2::new(6.5, 5.5)], stroke);
        }
        SidebarMode::Extension(_) => {}
    }
    resp.clicked()
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    crate::ui::panel_dock::render_floating_extensions_window(ctx, m);
    egui::SidePanel::left("activity_bar")
        .exact_width(48.0)
        .resizable(false)
        .frame(
            egui::Frame::none()
                .fill(crate::ui::theme::current(ctx).bg_chrome)
                .inner_margin(Margin::symmetric(0.0, 6.0))
                .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border)),
        )
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for (mode, tip) in [
                    (SidebarMode::Explorer, m.strings.tr("Explorer", "Explorer")),
                    (SidebarMode::Search, m.strings.tr("Search", "Suchen")),
                    (SidebarMode::Git, "Git"),
                    (SidebarMode::Debug, m.strings.tr("Debug", "Debuggen")),
                    (SidebarMode::Extensions, m.strings.tr("Extensions (Open VSX)", "Erweiterungen (Open VSX)")),
                    (SidebarMode::Testing, m.strings.tr("Testing", "Testen")),
                    (SidebarMode::Database, m.strings.tr("Databases", "Datenbanken")),
                ] {
                    let active = m.show_left_sidebar && m.sidebar_mode == mode;
                    if activity_icon(ui, mode, active, tip) {
                        if active {
                            m.show_left_sidebar = false;
                        } else {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = mode;
                            if mode == SidebarMode::Extensions && !m.ext_initial_loaded {
                                m.ext_initial_loaded = true;
                                controller::search_openvsx(m);
                            }
                        }
                    }
                    ui.add_space(2.0);
                }
            });

            // Zahnrad-Menü (Manage / Verwalten) ganz unten links
            manage_menu::render_gear_button(ui, ctx, m);
        });

    // 4. RECHTE SIDEBAR: AGENT-STEUERUNG
    if m.show_right_chat {
        crate::ui::chat::render(ctx, m);
    }
}
