use eframe::egui::{self, Color32};
use crate::model::{CustomThemeColors, ThemePreset};

#[derive(Clone, Copy, Debug)]
pub struct ThemePalette {
    pub bg_chrome: Color32,
    pub bg_editor: Color32,
    pub bg_input: Color32,
    pub border: Color32,
    pub hover_bg: Color32,
    pub text_bright: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub is_light: bool,
}

/// Löst einen Theme-Token (z.B. "accent", "bg_chrome") gegen die Palette auf.
/// Unbekannte Namen liefern `None`.
pub fn palette_color(name: &str, palette: &ThemePalette) -> Option<Color32> {
    match name.trim().to_ascii_lowercase().as_str() {
        "bg_chrome" => Some(palette.bg_chrome),
        "bg_editor" => Some(palette.bg_editor),
        "bg_input" => Some(palette.bg_input),
        "border" => Some(palette.border),
        "hover_bg" => Some(palette.hover_bg),
        "text_bright" => Some(palette.text_bright),
        "text_muted" => Some(palette.text_muted),
        "accent" => Some(palette.accent),
        _ => None,
    }
}

fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

impl ThemePalette {
    pub fn to_custom_colors(self) -> CustomThemeColors {
        CustomThemeColors {
            bg_chrome: [self.bg_chrome.r(), self.bg_chrome.g(), self.bg_chrome.b()],
            bg_editor: [self.bg_editor.r(), self.bg_editor.g(), self.bg_editor.b()],
            bg_input: [self.bg_input.r(), self.bg_input.g(), self.bg_input.b()],
            border: [self.border.r(), self.border.g(), self.border.b()],
            hover_bg: [self.hover_bg.r(), self.hover_bg.g(), self.hover_bg.b()],
            text_bright: [self.text_bright.r(), self.text_bright.g(), self.text_bright.b()],
            text_muted: [self.text_muted.r(), self.text_muted.g(), self.text_muted.b()],
            accent: [self.accent.r(), self.accent.g(), self.accent.b()],
            is_light: self.is_light,
        }
    }

    pub fn for_preset(preset: ThemePreset, custom: &CustomThemeColors) -> Self {
        match preset {
            ThemePreset::Dark => Self {
                bg_chrome: Color32::from_rgb(24, 24, 24),
                bg_editor: Color32::from_rgb(31, 31, 31),
                bg_input: Color32::from_rgb(42, 42, 42),
                border: Color32::from_rgb(43, 43, 43),
                hover_bg: Color32::from_rgb(42, 42, 45),
                text_bright: Color32::from_rgb(204, 204, 204),
                text_muted: Color32::from_rgb(157, 157, 157),
                accent: Color32::from_rgb(0, 120, 212),
                is_light: false,
            },
            ThemePreset::Midnight => Self {
                bg_chrome: Color32::from_rgb(13, 19, 33),
                bg_editor: Color32::from_rgb(18, 26, 46),
                bg_input: Color32::from_rgb(24, 35, 61),
                border: Color32::from_rgb(38, 54, 86),
                hover_bg: Color32::from_rgb(33, 47, 79),
                text_bright: Color32::from_rgb(219, 229, 248),
                text_muted: Color32::from_rgb(138, 159, 196),
                accent: Color32::from_rgb(56, 139, 253),
                is_light: false,
            },
            ThemePreset::HighContrast => Self {
                bg_chrome: Color32::BLACK,
                bg_editor: Color32::BLACK,
                bg_input: Color32::from_rgb(12, 12, 12),
                border: Color32::from_rgb(111, 195, 223),
                hover_bg: Color32::from_rgb(32, 32, 32),
                text_bright: Color32::WHITE,
                text_muted: Color32::from_rgb(210, 210, 210),
                accent: Color32::from_rgb(0, 145, 255),
                is_light: false,
            },
            ThemePreset::Light => Self {
                bg_chrome: Color32::from_rgb(243, 243, 243),
                bg_editor: Color32::WHITE,
                bg_input: Color32::from_rgb(236, 238, 242),
                border: Color32::from_rgb(218, 218, 218),
                hover_bg: Color32::from_rgb(226, 228, 232),
                text_bright: Color32::from_rgb(20, 20, 22),
                text_muted: Color32::from_rgb(82, 84, 92),
                accent: Color32::from_rgb(0, 102, 184),
                is_light: true,
            },
            ThemePreset::Custom => Self {
                bg_chrome: rgb(custom.bg_chrome),
                bg_editor: rgb(custom.bg_editor),
                bg_input: rgb(custom.bg_input),
                border: rgb(custom.border),
                hover_bg: rgb(custom.hover_bg),
                text_bright: rgb(custom.text_bright),
                text_muted: rgb(custom.text_muted),
                accent: rgb(custom.accent),
                is_light: custom.is_light,
            },
        }
    }
}

pub fn store(ctx: &egui::Context, preset: ThemePreset, custom: &CustomThemeColors) -> ThemePalette {
    let p = ThemePalette::for_preset(preset, custom);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_theme_palette"), p));
    p
}

pub fn current(ctx: &egui::Context) -> ThemePalette {
    ctx.data(|d| {
        d.get_temp::<ThemePalette>(egui::Id::new("cc_theme_palette"))
            .unwrap_or_else(|| ThemePalette::for_preset(ThemePreset::Dark, &CustomThemeColors::default()))
    })
}

pub fn contrast_on(bg: Color32) -> Color32 {
    let lum = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if lum > 155.0 { Color32::from_rgb(20, 20, 22) } else { Color32::WHITE }
}

pub fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| ((x as f32) * (1.0 - t) + (y as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

fn chrome_button_frame(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    active: bool,
    tooltip: &str,
) -> (egui::Rect, egui::Response, Color32) {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let pal = current(ui.ctx());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter()
                .rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), pal.hover_bg);
        } else if active {
            ui.painter().rect_filled(
                rect.shrink(1.0),
                egui::Rounding::same(3.0),
                pal.accent.linear_multiply(0.18),
            );
        }
    }
    let fg = if resp.hovered() {
        pal.text_bright
    } else if active {
        pal.accent
    } else {
        pal.text_muted
    };
    (rect, resp, fg)
}

pub fn chrome_close_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(18.0, 18.0), false, tooltip);
    if ui.is_rect_visible(rect) {
        let c = rect.center();
        let d = 3.4_f32;
        let stroke = egui::Stroke::new(1.3_f32, fg);
        ui.painter().line_segment([egui::pos2(c.x - d, c.y - d), egui::pos2(c.x + d, c.y + d)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - d, c.y + d), egui::pos2(c.x + d, c.y - d)], stroke);
    }
    resp
}

pub fn chrome_plus_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(22.0, 22.0), false, tooltip);
    if ui.is_rect_visible(rect) {
        let c = rect.center();
        let d = 4.5_f32;
        let stroke = egui::Stroke::new(1.4_f32, fg);
        ui.painter().line_segment([egui::pos2(c.x - d, c.y), egui::pos2(c.x + d, c.y)], stroke);
        ui.painter().line_segment([egui::pos2(c.x, c.y - d), egui::pos2(c.x, c.y + d)], stroke);
    }
    resp
}

pub fn chrome_dots_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(22.0, 22.0), false, tooltip);
    if ui.is_rect_visible(rect) {
        let c = rect.center();
        for dx in [-4.2_f32, 0.0_f32, 4.2_f32] {
            ui.painter().circle_filled(egui::pos2(c.x + dx, c.y), 1.25_f32, fg);
        }
    }
    resp
}

pub fn chrome_split_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> egui::Response {
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(22.0, 22.0), active, tooltip);
    if ui.is_rect_visible(rect) {
        let r = rect.shrink2(egui::vec2(4.5, 5.0));
        let stroke = egui::Stroke::new(1.25_f32, fg);
        ui.painter().rect_stroke(r, egui::Rounding::same(1.5), stroke);
        ui.painter().line_segment(
            [egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())],
            stroke,
        );
    }
    resp
}

pub fn chrome_minimap_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> egui::Response {
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(22.0, 22.0), active, tooltip);
    if ui.is_rect_visible(rect) {
        let r = rect.shrink2(egui::vec2(4.0, 5.0));
        let stroke = egui::Stroke::new(1.2_f32, fg);
        ui.painter().rect_stroke(r, egui::Rounding::same(1.5), stroke);
        let div_x = r.right() - 4.5;
        ui.painter().line_segment([egui::pos2(div_x, r.top()), egui::pos2(div_x, r.bottom())], stroke);
        for dy in [3.0_f32, 6.0_f32, 9.0_f32] {
            let y = r.top() + dy;
            if y < r.bottom() - 1.0 {
                ui.painter().line_segment(
                    [egui::pos2(div_x + 1.5, y), egui::pos2(r.right() - 1.5, y)],
                    egui::Stroke::new(1.1_f32, fg),
                );
            }
        }
    }
    resp
}

pub fn chrome_icon_button(ui: &mut egui::Ui, label: &str, active: bool, tooltip: &str) -> egui::Response {
    let w = if label.chars().count() <= 1 {
        22.0
    } else {
        (label.chars().count() as f32 * 7.2 + 10.0).max(24.0)
    };
    let (rect, resp, fg) = chrome_button_frame(ui, egui::vec2(w, 22.0), active, tooltip);
    if ui.is_rect_visible(rect) {
        let font_sz = if label.chars().count() <= 1 { 13.0 } else { 11.0 };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            egui::FontId::proportional(font_sz),
            fg,
        );
    }
    resp
}

pub fn chrome_popup_style(ui: &mut egui::Ui) {
    let pal = current(ui.ctx());
    ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
    let v = ui.visuals_mut();
    v.button_frame = false;
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.rounding = egui::Rounding::same(4.0);
    v.widgets.hovered.weak_bg_fill = pal.hover_bg;
    v.widgets.hovered.bg_fill = pal.hover_bg;
    v.widgets.hovered.bg_stroke = egui::Stroke::NONE;
    v.widgets.hovered.rounding = egui::Rounding::same(4.0);
    v.widgets.active.weak_bg_fill = pal.hover_bg;
    v.widgets.active.bg_fill = pal.hover_bg;
    v.widgets.active.rounding = egui::Rounding::same(4.0);
    v.widgets.open.weak_bg_fill = pal.hover_bg;
    v.widgets.open.bg_fill = pal.hover_bg;
    v.widgets.open.rounding = egui::Rounding::same(4.0);
}

#[cfg(test)]
mod token_tests {
    use super::*;

    #[test]
    fn known_tokens_resolve_to_palette_colors() {
        let p = ThemePalette::for_preset(ThemePreset::Dark, &CustomThemeColors::default());
        assert_eq!(palette_color("accent", &p), Some(p.accent));
        assert_eq!(palette_color(" Accent ", &p), Some(p.accent));
        assert_eq!(palette_color("bg_chrome", &p), Some(p.bg_chrome));
    }

    #[test]
    fn unknown_tokens_return_none() {
        let p = ThemePalette::for_preset(ThemePreset::Dark, &CustomThemeColors::default());
        assert_eq!(palette_color("nope", &p), None);
        assert_eq!(palette_color("", &p), None);
    }
}
