#![allow(unused_imports, dead_code)]
use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::completions::ALL_LANGUAGES;
use crate::model::{BottomTab, CodeCraftModel, StatusQuickPickMode};


pub(super) const BG_STATUS: Color32 = Color32::from_rgb(24, 24, 24);
pub(super) const BG_POPUP: Color32 = Color32::from_rgb(31, 31, 31);
#[allow(dead_code)]
pub(super) const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
pub(super) const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const ZOOM_BLUE: Color32 = Color32::from_rgb(44, 138, 189);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(150, 150, 150);
pub(super) const GREEN_OK: Color32 = Color32::from_rgb(78, 201, 176);


pub(super) const ALL_ENCODINGS: &[(&str, &str)] = &[
    ("UTF-8", "Standard (empfohlen)"),
    ("UTF-8 with BOM", "UTF-8 mit Byte Order Mark"),
    ("ISO 8859-1", "Westeuropäisch (Latin-1)"),
    ("Windows 1252", "Westeuropäisch (Windows)"),
    ("UTF-16 LE", "Unicode Little Endian"),
    ("UTF-16 BE", "Unicode Big Endian"),
    ("ASCII", "7-Bit ASCII"),
];

pub(super) fn open_quick_pick(m: &mut CodeCraftModel, mode: StatusQuickPickMode, initial_query: &str) {
    if m.quick_pick_mode.as_ref() == Some(&mode) {
        m.quick_pick_mode = None;
        m.quick_pick_query.clear();
        m.quick_pick_selected = 0;
    } else {
        m.quick_pick_mode = Some(mode);
        m.quick_pick_query = initial_query.to_string();
        m.quick_pick_selected = 0;
    }
}

pub(super) fn push_notification(m: &mut CodeCraftModel, level: &str, text: String) {
    if text.trim().is_empty() {
        return;
    }
    if m.notifications.last().map(|(_, t)| t.as_str()) == Some(text.as_str()) {
        return;
    }
    m.notifications.push((level.to_string(), text));
    if m.notifications.len() > 40 {
        m.notifications.remove(0);
    }
}

pub(super) fn status_item(ui: &mut egui::Ui, text: &str, color: Color32, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let pad_x = 6.0;
    let size = egui::vec2(galley.size().x + pad_x * 2.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let pos = egui::pos2(rect.left() + pad_x, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(pos, galley, color);
    }
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

pub(super) fn paint_remote_badge(ui: &mut egui::Ui, active: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(30.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let pal = crate::ui::theme::current(ui.ctx());
        let fill = if active {
            pal.accent
        } else if resp.hovered() {
            pal.hover_bg
        } else {
            pal.bg_chrome
        };
        ui.painter().rect_filled(rect, egui::Rounding::ZERO, fill);
        let c = rect.center();
        let fg = if active { crate::ui::theme::contrast_on(fill) } else { pal.text_bright };
        let stroke = Stroke::new(1.3_f32, fg);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y - 3.5), egui::pos2(c.x - 1.0, c.y)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 1.0, c.y), egui::pos2(c.x - 4.5, c.y + 3.5)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 4.5, c.y - 3.5), egui::pos2(c.x + 1.0, c.y)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 1.0, c.y), egui::pos2(c.x + 4.5, c.y + 3.5)], stroke);
    }
    resp.on_hover_text(tooltip)
}

pub(super) fn paint_launchpad_widget(ui: &mut egui::Ui, label: &str, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, crate::ui::theme::current(ui.ctx()).text_bright);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0 + galley.size().x + 8.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let cx = rect.left() + 11.0;
        let cy = rect.center().y;
        let s = Stroke::new(1.15_f32, crate::ui::theme::current(ui.ctx()).text_bright);
        // Raketen-Silhouette
        ui.painter().line_segment([egui::pos2(cx - 3.5, cy + 3.5), egui::pos2(cx + 3.5, cy - 3.5)], s);
        ui.painter().line_segment([egui::pos2(cx + 3.5, cy - 3.5), egui::pos2(cx + 3.5, cy + 0.5)], s);
        ui.painter().line_segment([egui::pos2(cx + 3.5, cy - 3.5), egui::pos2(cx - 0.5, cy - 3.5)], s);
        ui.painter().circle_filled(egui::pos2(cx - 3.5, cy + 3.5), 1.3, crate::ui::theme::current(ui.ctx()).accent);

        let pos = egui::pos2(rect.left() + 21.0, cy - galley.size().y * 0.5);
        ui.painter().galley(pos, galley, crate::ui::theme::current(ui.ctx()).text_bright);
    }
    resp.on_hover_text(tooltip)
}

pub(super) fn paint_problems_widget(ui: &mut egui::Ui, errors: usize, warnings: usize, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let width = 62.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let cy = rect.center().y;
        let err_col = if errors > 0 { Color32::from_rgb(244, 135, 113) } else { crate::ui::theme::current(ui.ctx()).text_bright };
        let warn_col = if warnings > 0 { Color32::from_rgb(204, 167, 0) } else { crate::ui::theme::current(ui.ctx()).text_bright };

        let ex = rect.left() + 10.0;
        let estroke = Stroke::new(1.15_f32, err_col);
        ui.painter().circle_stroke(egui::pos2(ex, cy), 4.6, estroke);
        ui.painter().line_segment([egui::pos2(ex - 1.8, cy - 1.8), egui::pos2(ex + 1.8, cy + 1.8)], estroke);
        ui.painter().line_segment([egui::pos2(ex + 1.8, cy - 1.8), egui::pos2(ex - 1.8, cy + 1.8)], estroke);
        ui.painter().text(egui::pos2(ex + 7.5, cy), egui::Align2::LEFT_CENTER, errors.to_string(), font.clone(), err_col);

        let wx = ex + 26.0;
        let wstroke = Stroke::new(1.15_f32, warn_col);
        ui.painter().line_segment([egui::pos2(wx, cy - 4.6), egui::pos2(wx - 4.6, cy + 4.0)], wstroke);
        ui.painter().line_segment([egui::pos2(wx, cy - 4.6), egui::pos2(wx + 4.6, cy + 4.0)], wstroke);
        ui.painter().line_segment([egui::pos2(wx - 4.6, cy + 4.0), egui::pos2(wx + 4.6, cy + 4.0)], wstroke);
        ui.painter().text(egui::pos2(wx + 7.5, cy), egui::Align2::LEFT_CENTER, warnings.to_string(), font, warn_col);
    }
    resp.on_hover_text(tooltip)
}

pub(super) fn paint_zoom_badge(ui: &mut egui::Ui, zoom_level: i32, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let pal = crate::ui::theme::current(ui.ctx());
        let fill = if zoom_level != 0 {
            if resp.hovered() { pal.hover_bg } else { pal.accent }
        } else if resp.hovered() {
            pal.hover_bg
        } else {
            pal.bg_chrome
        };
        ui.painter().rect_filled(rect.shrink2(egui::vec2(1.0, 1.0)), egui::Rounding::same(2.0), fill);
        let c = rect.center();
        let fg = if zoom_level != 0 { crate::ui::theme::contrast_on(fill) } else { pal.text_bright };
        let s = Stroke::new(1.25_f32, fg);
        let lc = egui::pos2(c.x - 1.5, c.y - 1.5);
        ui.painter().circle_stroke(lc, 4.2, s);
        ui.painter().line_segment([egui::pos2(lc.x + 3.0, lc.y + 3.0), egui::pos2(c.x + 5.2, c.y + 5.2)], s);
        // kleines Plus in der Lupe
        ui.painter().line_segment([egui::pos2(lc.x - 2.0, lc.y), egui::pos2(lc.x + 2.0, lc.y)], Stroke::new(1.0_f32, fg));
        ui.painter().line_segment([egui::pos2(lc.x, lc.y - 2.0), egui::pos2(lc.x, lc.y + 2.0)], Stroke::new(1.0_f32, fg));
    }
    resp.on_hover_text(tooltip)
}

pub(super) fn paint_bell_icon(ui: &mut egui::Ui, has_unread: bool, dnd: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, crate::ui::theme::current(ui.ctx()).hover_bg);
        }
        let c = rect.center();
        let stroke = Stroke::new(1.2_f32, crate::ui::theme::current(ui.ctx()).text_bright);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y + 3.0), egui::pos2(c.x + 4.5, c.y + 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 3.5, c.y + 3.0), egui::pos2(c.x - 2.5, c.y - 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 3.5, c.y + 3.0), egui::pos2(c.x + 2.5, c.y - 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 2.5, c.y - 3.0), egui::pos2(c.x + 2.5, c.y - 3.0)], stroke);
        ui.painter().circle_filled(egui::pos2(c.x, c.y + 4.8), 1.2, crate::ui::theme::current(ui.ctx()).text_bright);
        if dnd {
            ui.painter().line_segment([egui::pos2(c.x - 5.0, c.y - 4.5), egui::pos2(c.x + 5.0, c.y + 4.5)], Stroke::new(1.3_f32, Color32::from_rgb(244, 135, 113)));
        } else if has_unread {
            ui.painter().circle_filled(egui::pos2(c.x + 4.2, c.y - 3.5), 2.3, crate::ui::theme::current(ui.ctx()).accent);
        }
    }
    resp.on_hover_text(tooltip)
}

pub(super) fn detect_language_label(m: &CodeCraftModel) -> String {
    if let Some(ov) = &m.status_language_override {
        return ov.clone();
    }
    let Some(tab) = m.tabs.get(m.active_tab) else {
        return "Plain Text".to_string();
    };
    let ext = tab
        .path
        .as_ref()
        .and_then(|p| p.extension().and_then(|e| e.to_str()))
        .or_else(|| tab.title.rsplit('.').next())
        .unwrap_or("")
        .to_ascii_lowercase();
    for (name, e) in ALL_LANGUAGES {
        if *e == ext && *e != "auto" {
            return (*name).to_string();
        }
    }
    if ext == "h" || ext == "hpp" || ext == "cc" {
        return "C++".to_string();
    }
    if ext == "bash" || ext == "zsh" {
        return "Shell Script (Bash)".to_string();
    }
    "Plain Text".to_string()
}

pub(super) fn detect_indent_from_active_tab(m: &mut CodeCraftModel) {
    let Some(tab) = m.tabs.get(m.active_tab) else {
        m.status_message = m.strings.tr("No active file.", "Keine aktive Datei.").to_string();
        return;
    };
    let mut tabs_cnt = 0usize;
    let mut sp2_cnt = 0usize;
    let mut sp4_cnt = 0usize;
    for line in tab.content.lines().take(250) {
        if line.starts_with('\t') {
            tabs_cnt += 1;
        } else if line.starts_with("    ") {
            sp4_cnt += 1;
        } else if line.starts_with("  ") {
            sp2_cnt += 1;
        }
    }
    if tabs_cnt > sp4_cnt && tabs_cnt > sp2_cnt {
        m.status_use_tabs = true;
        m.status_message = m.strings.tr("Detected indentation: Tabs", "Einzug erkannt: Tabstopps").to_string();
    } else if sp2_cnt > sp4_cnt {
        m.status_use_tabs = false;
        m.status_indent_spaces = 2;
        m.status_message = m.strings.tr("Detected indentation: 2 Spaces", "Einzug erkannt: 2 Leerzeichen").to_string();
    } else {
        m.status_use_tabs = false;
        m.status_indent_spaces = 4;
        m.status_message = m.strings.tr("Detected indentation: 4 Spaces", "Einzug erkannt: 4 Leerzeichen").to_string();
    }
}

