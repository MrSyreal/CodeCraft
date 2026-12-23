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
