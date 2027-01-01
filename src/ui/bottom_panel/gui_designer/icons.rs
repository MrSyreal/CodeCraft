use eframe::egui::{self, Color32, Pos2, Rect, Rounding, Sense, Stroke, Vec2};

#[derive(Clone, Copy)]
pub(super) enum ToolIcon {
    Row, Col, Card, Heading, Label, Button, Input, Checkbox, Slider, Table, Form, Separator, Image,
}

#[derive(Clone, Copy)]
pub(super) enum ActionIcon {
    Undo, Redo, Dup, Up, Down, Delete, Reset, Hide, Detach, Max, Restore,
}

pub(super) fn icon_button(ui: &mut egui::Ui, icon: ToolIcon, hover: &str, accent: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(28.0, 24.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let vis = ui.style().interact(&resp);
        let fill = if resp.hovered() { vis.bg_fill } else { crate::ui::theme::current(ui.ctx()).hover_bg };
        let border = if resp.hovered() { accent } else { vis.bg_stroke.color };
        ui.painter().rect(rect, Rounding::same(4.0), fill, Stroke::new(1.0_f32, border));
        let fg = if resp.hovered() { accent } else { vis.text_color() };
        paint_tool_icon(ui.painter(), rect.shrink2(Vec2::new(6.0, 5.0)), icon, fg);
    }
    resp.on_hover_text(hover)
}

pub(super) fn action_button(
    ui: &mut egui::Ui,
    icon: ActionIcon,
    hover: &str,
    enabled: bool,
    accent: Color32,
) -> egui::Response {
    ui.add_enabled_ui(enabled, |ui| {
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
        if ui.is_rect_visible(rect) {
            let vis = ui.style().interact(&resp);
            let fill = if resp.hovered() && enabled { vis.bg_fill } else { Color32::TRANSPARENT };
            ui.painter().rect(rect, Rounding::same(3.0), fill, Stroke::NONE);
            let fg = if !enabled {
                {
                    let m = crate::ui::theme::current(ui.ctx()).text_muted;
                    Color32::from_rgba_unmultiplied(m.r(), m.g(), m.b(), 90)
                }
            } else if resp.hovered() {
                accent
            } else {
                vis.text_color()
            };
            paint_action_icon(ui.painter(), rect.shrink(5.0), icon, fg);
        }
        resp.on_hover_text(hover)
    })
    .inner
}

/// Akzent-Titelleiste für Baum, Live-Vorschau und Inspector mit optionalen Rechts-Buttons.
pub(super) fn panel_header(
    ui: &mut egui::Ui,
    title: &str,
    accent: Color32,
    on_detach: Option<(&str, &mut bool)>,
    on_hide: Option<(&str, &mut bool)>,
) {
    let bg = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 38);
    egui::Frame::none()
        .fill(bg)
        .rounding(Rounding::same(4.0))
        .inner_margin(egui::Margin::symmetric(8.0, 3.0))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 95)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).strong().size(11.5).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    if let Some((tip, hidden)) = on_hide {
                        if action_button(ui, ActionIcon::Hide, tip, true, crate::ui::theme::current(ui.ctx()).text_bright).clicked() {
                            *hidden = true;
                        }
                    }
                    if let Some((tip, detached)) = on_detach {
                        if action_button(ui, ActionIcon::Detach, tip, true, crate::ui::theme::current(ui.ctx()).text_bright).clicked() {
                            *detached = true;
                        }
                    }
                });
            });
        });
    ui.add_space(3.0);
}

fn paint_action_icon(p: &egui::Painter, r: Rect, icon: ActionIcon, fg: Color32) {
    let s = Stroke::new(1.4_f32, fg);
    let c = r.center();
    match icon {
        ActionIcon::Undo => {
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y), Pos2::new(r.max.x - 1.0, c.y)], s);
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y), Pos2::new(r.min.x + 4.5, c.y - 3.5)], s);
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y), Pos2::new(r.min.x + 4.5, c.y + 3.5)], s);
        }
        ActionIcon::Redo => {
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y), Pos2::new(r.max.x - 1.0, c.y)], s);
            p.line_segment([Pos2::new(r.max.x - 1.0, c.y), Pos2::new(r.max.x - 4.5, c.y - 3.5)], s);
            p.line_segment([Pos2::new(r.max.x - 1.0, c.y), Pos2::new(r.max.x - 4.5, c.y + 3.5)], s);
        }
        ActionIcon::Dup => {
            let sz = Vec2::new(r.width() - 3.0, r.height() - 3.0);
            p.rect_stroke(Rect::from_min_size(r.min, sz), 1.0, s);
            p.rect_stroke(Rect::from_min_size(r.min + Vec2::splat(3.0), sz), 1.0, s);
        }
        ActionIcon::Up => {
            p.line_segment([Pos2::new(c.x, r.min.y + 1.0), Pos2::new(c.x, r.max.y - 1.0)], s);
            p.line_segment([Pos2::new(c.x, r.min.y + 1.0), Pos2::new(c.x - 3.5, r.min.y + 4.5)], s);
            p.line_segment([Pos2::new(c.x, r.min.y + 1.0), Pos2::new(c.x + 3.5, r.min.y + 4.5)], s);
        }
        ActionIcon::Down => {
            p.line_segment([Pos2::new(c.x, r.min.y + 1.0), Pos2::new(c.x, r.max.y - 1.0)], s);
            p.line_segment([Pos2::new(c.x, r.max.y - 1.0), Pos2::new(c.x - 3.5, r.max.y - 4.5)], s);
            p.line_segment([Pos2::new(c.x, r.max.y - 1.0), Pos2::new(c.x + 3.5, r.max.y - 4.5)], s);
        }
        ActionIcon::Delete => {
            p.line_segment([r.min + Vec2::splat(1.5), r.max - Vec2::splat(1.5)], s);
            p.line_segment([Pos2::new(r.max.x - 1.5, r.min.y + 1.5), Pos2::new(r.min.x + 1.5, r.max.y - 1.5)], s);
        }
        ActionIcon::Reset => {
            p.circle_stroke(c, r.width().min(r.height()) * 0.42, s);
            p.line_segment([Pos2::new(c.x, r.min.y), Pos2::new(c.x + 3.5, r.min.y + 2.5)], s);
        }
        ActionIcon::Hide => {
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y), Pos2::new(r.max.x - 1.0, c.y)], s);
        }
        ActionIcon::Detach => {
            p.rect_stroke(r.shrink(1.0), 1.0, s);
            p.line_segment([Pos2::new(c.x, c.y), Pos2::new(r.max.x, r.min.y)], s);
            p.line_segment([Pos2::new(r.max.x - 4.0, r.min.y), Pos2::new(r.max.x, r.min.y)], s);
            p.line_segment([Pos2::new(r.max.x, r.min.y), Pos2::new(r.max.x, r.min.y + 4.0)], s);
        }
        ActionIcon::Max => {
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y + 2.0), Pos2::new(c.x, r.min.y + 2.0)], s);
            p.line_segment([Pos2::new(c.x, r.min.y + 2.0), Pos2::new(r.max.x - 1.0, c.y + 2.0)], s);
        }
        ActionIcon::Restore => {
            p.line_segment([Pos2::new(r.min.x + 1.0, c.y - 2.0), Pos2::new(c.x, r.max.y - 2.0)], s);
            p.line_segment([Pos2::new(c.x, r.max.y - 2.0), Pos2::new(r.max.x - 1.0, c.y - 2.0)], s);
        }
    }
}

fn paint_tool_icon(p: &egui::Painter, r: Rect, icon: ToolIcon, fg: Color32) {
    let s = Stroke::new(1.3_f32, fg);
    let c = r.center();
    match icon {
        ToolIcon::Row => {
            let w = (r.width() - 2.0) * 0.5;
            p.rect_stroke(Rect::from_min_size(r.min, Vec2::new(w, r.height())), 1.5, s);
            p.rect_stroke(Rect::from_min_size(Pos2::new(r.min.x + w + 2.0, r.min.y), Vec2::new(w, r.height())), 1.5, s);
        }
        ToolIcon::Col => {
            let h = (r.height() - 2.0) * 0.5;
            p.rect_stroke(Rect::from_min_size(r.min, Vec2::new(r.width(), h)), 1.5, s);
            p.rect_stroke(Rect::from_min_size(Pos2::new(r.min.x, r.min.y + h + 2.0), Vec2::new(r.width(), h)), 1.5, s);
        }
        ToolIcon::Card => {
            p.rect_stroke(r, 2.5, s);
            p.line_segment([Pos2::new(r.min.x, r.min.y + 4.5), Pos2::new(r.max.x, r.min.y + 4.5)], s);
        }
        ToolIcon::Heading => {
            p.line_segment([Pos2::new(r.min.x + 2.0, r.min.y + 1.0), Pos2::new(r.min.x + 2.0, r.max.y - 1.0)], s);
            p.line_segment([Pos2::new(r.max.x - 2.0, r.min.y + 1.0), Pos2::new(r.max.x - 2.0, r.max.y - 1.0)], s);
            p.line_segment([Pos2::new(r.min.x + 2.0, c.y), Pos2::new(r.max.x - 2.0, c.y)], s);
        }
        ToolIcon::Label => {
            p.line_segment([Pos2::new(r.min.x + 1.0, r.min.y + 2.0), Pos2::new(r.max.x - 1.0, r.min.y + 2.0)], s);
            p.line_segment([Pos2::new(c.x, r.min.y + 2.0), Pos2::new(c.x, r.max.y - 1.0)], s);
        }
        ToolIcon::Button => {
            let br = Rect::from_center_size(c, Vec2::new(r.width(), 9.0));
            p.rect_stroke(br, 3.0, s);
            p.line_segment([Pos2::new(br.min.x + 3.5, c.y), Pos2::new(br.max.x - 3.5, c.y)], s);
        }
        ToolIcon::Input => {
            let br = Rect::from_center_size(c, Vec2::new(r.width(), 9.0));
            p.rect_stroke(br, 1.5, s);
            p.line_segment([Pos2::new(br.min.x + 3.0, br.min.y + 2.0), Pos2::new(br.min.x + 3.0, br.max.y - 2.0)], s);
        }
        ToolIcon::Checkbox => {
            let box_r = Rect::from_center_size(c, Vec2::splat(11.0));
            p.rect_stroke(box_r, 2.0, s);
            p.line_segment([Pos2::new(box_r.min.x + 2.5, c.y), Pos2::new(c.x - 0.5, box_r.max.y - 2.5)], s);
            p.line_segment([Pos2::new(c.x - 0.5, box_r.max.y - 2.5), Pos2::new(box_r.max.x - 2.0, box_r.min.y + 3.0)], s);
        }
        ToolIcon::Slider => {
            p.line_segment([Pos2::new(r.min.x, c.y), Pos2::new(r.max.x, c.y)], s);
            p.circle_filled(Pos2::new(c.x + 2.0, c.y), 3.0, fg);
        }
        ToolIcon::Table => {
            p.rect_stroke(r, 1.0, s);
            p.line_segment([Pos2::new(r.min.x, c.y), Pos2::new(r.max.x, c.y)], s);
            p.line_segment([Pos2::new(c.x, r.min.y), Pos2::new(c.x, r.max.y)], s);
        }
        ToolIcon::Form => {
            p.rect_stroke(r, 1.5, s);
            p.line_segment([Pos2::new(r.min.x + 2.5, r.min.y + 4.0), Pos2::new(r.max.x - 2.5, r.min.y + 4.0)], s);
            p.line_segment([Pos2::new(r.min.x + 2.5, r.max.y - 4.0), Pos2::new(r.max.x - 2.5, r.max.y - 4.0)], s);
        }
        ToolIcon::Separator => {
            p.line_segment([Pos2::new(r.min.x, c.y), Pos2::new(r.max.x, c.y)], Stroke::new(1.8_f32, fg));
        }
        ToolIcon::Image => {
            p.rect_stroke(r, 1.5, s);
            p.line_segment([Pos2::new(r.min.x + 2.0, r.max.y - 2.0), Pos2::new(c.x - 1.0, c.y)], s);
            p.line_segment([Pos2::new(c.x - 1.0, c.y), Pos2::new(r.max.x - 2.0, r.max.y - 2.0)], s);
            p.circle_filled(Pos2::new(r.max.x - 4.0, r.min.y + 4.0), 1.5, fg);
        }
    }
}
