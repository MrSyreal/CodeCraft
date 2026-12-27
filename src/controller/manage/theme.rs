use eframe::egui::{self, Stroke, Vec2};
use crate::model::{CodeCraftModel, CustomThemeColors, LayoutDensity, ProfilePreset, SidebarMode, ThemePreset};
#[allow(unused_imports)]
use super::*;

pub fn apply_theme_visuals(ctx: &egui::Context, preset: ThemePreset, custom: &CustomThemeColors) {
    let contrast_fg = crate::ui::theme::contrast_on;

    let pal = crate::ui::theme::store(ctx, preset, custom);
    let mut v = if pal.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.menu_rounding = egui::Rounding::same(6.0);
    v.window_rounding = egui::Rounding::same(6.0);
    v.panel_fill = pal.bg_editor;
    v.window_fill = pal.bg_chrome;
    v.extreme_bg_color = pal.bg_input;
    v.faint_bg_color = pal.bg_chrome;
    v.window_stroke = Stroke::new(1.0_f32, pal.border);

    v.widgets.noninteractive.bg_fill = pal.bg_chrome;
    v.widgets.noninteractive.weak_bg_fill = pal.bg_chrome;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_bright);

    v.widgets.inactive.bg_fill = pal.bg_input;
    v.widgets.inactive.weak_bg_fill = pal.bg_input;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_bright);

    v.widgets.hovered.bg_fill = pal.hover_bg;
    v.widgets.hovered.weak_bg_fill = pal.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, contrast_fg(pal.hover_bg));

    v.widgets.open.bg_fill = pal.hover_bg;
    v.widgets.open.weak_bg_fill = pal.hover_bg;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.border);
    v.widgets.open.fg_stroke = Stroke::new(1.0_f32, contrast_fg(pal.hover_bg));

    v.widgets.active.bg_fill = pal.accent;
    v.widgets.active.weak_bg_fill = pal.accent;
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, contrast_fg(pal.accent));

    v.selection.bg_fill = pal.accent;
    v.selection.stroke = Stroke::new(1.0_f32, contrast_fg(pal.accent));
    ctx.set_visuals(v);
}

pub fn apply_theme_preset(m: &mut CodeCraftModel, ctx: &egui::Context, preset: ThemePreset) {
    m.theme_preset = preset;
    apply_theme_visuals(ctx, preset, &m.custom_theme);
    rebuild_logo_textures(m, ctx);
    rebuild_icon_texture(m, ctx);
    let pal = crate::ui::theme::ThemePalette::for_preset(preset, &m.custom_theme);
    if preset == ThemePreset::Dark {
        m.custom_bg_editor = None;
        m.custom_fg_editor = None;
    } else {
        m.custom_bg_editor = Some((pal.bg_editor.r(), pal.bg_editor.g(), pal.bg_editor.b()));
        m.custom_fg_editor = Some((pal.text_bright.r(), pal.text_bright.g(), pal.text_bright.b()));
    }
    m.status_message = match preset {
        ThemePreset::Dark => m.strings.tr("Theme: CodeCraft Dark", "Design: CodeCraft Dark"),
        ThemePreset::Midnight => m.strings.tr("Theme: Midnight Blue", "Design: Midnight Blue"),
        ThemePreset::HighContrast => m.strings.tr("Theme: High Contrast", "Design: Hoher Kontrast"),
        ThemePreset::Light => m.strings.tr("Theme: Light", "Design: Hell"),
        ThemePreset::Custom => m.strings.tr("Theme: Custom Palette", "Design: Eigene Farbpalette"),
    }
    .into();
}

pub fn apply_layout_density(m: &mut CodeCraftModel, ctx: &egui::Context, density: LayoutDensity) {
    m.layout_density = density;
    let mut style = (*ctx.style()).clone();
    match density {
        LayoutDensity::Default => {
            style.spacing.item_spacing = Vec2::new(8.0, 4.0);
            style.spacing.button_padding = Vec2::new(6.0, 3.0);
            style.spacing.interact_size.y = 20.0;
            m.status_message = m.strings.tr("Layout density: Default", "Layoutdichte: Standard").into();
        }
        LayoutDensity::Compact => {
            style.spacing.item_spacing = Vec2::new(5.0, 2.0);
            style.spacing.button_padding = Vec2::new(4.0, 1.5);
            style.spacing.interact_size.y = 17.0;
            m.status_message = m.strings.tr("Layout density: Compact", "Layoutdichte: Kompakt").into();
        }
    }
    ctx.set_style(style);
}

pub fn apply_profile(m: &mut CodeCraftModel, ctx: &egui::Context, profile: ProfilePreset) {
    m.active_profile = profile;
    match profile {
        ProfilePreset::Default => {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Explorer;
            m.show_right_chat = true;
            m.show_bottom_panel = true;
            apply_layout_density(m, ctx, LayoutDensity::Default);
            m.status_message = m.strings.tr("Profile switched: Default", "Profil gewechselt: Standard").into();
        }
        ProfilePreset::Focus => {
            m.show_left_sidebar = false;
            m.show_right_chat = false;
            m.show_bottom_panel = false;
            apply_layout_density(m, ctx, LayoutDensity::Compact);
            m.status_message = m.strings.tr("Profile switched: Focus (Minimal)", "Profil gewechselt: Fokus (Minimal)").into();
        }
        ProfilePreset::AiFirst => {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Explorer;
            m.show_right_chat = true;
            m.show_bottom_panel = false;
            apply_layout_density(m, ctx, LayoutDensity::Default);
            m.status_message = m.strings.tr("Profile switched: AI-First", "Profil gewechselt: KI-Fokus").into();
        }
    }
}

