#![allow(unused_imports, dead_code)]
use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::model::{BottomTab, CodeCraftModel};


pub(super) const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub(super) fn read_terminal_clipboard() -> Option<String> {
    let cmds: &[(&str, &[&str])] = &[
        ("wl-paste", &["-n"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["-ob"]),
    ];
    for (bin, args) in cmds {
        if let Ok(out) = std::process::Command::new(bin).args(*args).output() {
            if out.status.success() {
                if let Ok(s) = String::from_utf8(out.stdout) {
                    return Some(s);
                }
            }
        }
    }
    None
}

pub(super) fn paint_chevron_down(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if resp.hovered() {
            crate::ui::theme::current(ui.ctx()).text_bright
        } else {
            crate::ui::theme::current(ui.ctx()).text_muted
        };
        if resp.hovered() {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let c = rect.center();
        let stroke = egui::Stroke::new(1.35_f32, col);
        ui.painter().line_segment([egui::pos2(c.x - 3.3, c.y - 1.5), egui::pos2(c.x, c.y + 2.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 3.3, c.y - 1.5)], stroke);
    }
    resp
}

pub(super) fn paint_split_icon(ui: &mut egui::Ui, size: f32, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if active || resp.hovered() {
            crate::ui::theme::current(ui.ctx()).text_bright
        } else {
            crate::ui::theme::current(ui.ctx()).text_muted
        };
        if resp.hovered() || active {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let r = rect.shrink2(egui::vec2(4.0, 5.0));
        let stroke = egui::Stroke::new(1.25_f32, col);
        ui.painter().rect_stroke(r, egui::Rounding::same(1.5), stroke);
        ui.painter().line_segment([egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())], stroke);
    }
    resp
}

pub(super) fn paint_trash_icon(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if resp.hovered() {
            crate::ui::theme::current(ui.ctx()).text_bright
        } else {
            crate::ui::theme::current(ui.ctx()).text_muted
        };
        if resp.hovered() {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let c = rect.center();
        let stroke = egui::Stroke::new(1.2_f32, col);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y - 3.5), egui::pos2(c.x + 4.5, c.y - 3.5)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 2.0, c.y - 5.2), egui::pos2(c.x + 2.0, c.y - 5.2)], stroke);
        ui.painter().rect_stroke(
            egui::Rect::from_min_max(egui::pos2(c.x - 3.3, c.y - 3.5), egui::pos2(c.x + 3.3, c.y + 5.0)),
            egui::Rounding::same(0.8),
            stroke,
        );
    }
    resp
}

