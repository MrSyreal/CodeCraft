use eframe::egui::{self, Stroke, Vec2};
use std::path::PathBuf;
use crate::model::{CodeCraftModel, CustomThemeColors, LayoutDensity, ProfilePreset, SidebarMode, ThemePreset};

fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("codecraft")
}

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

pub fn open_or_create_user_snippets(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("snippets.json");
    if !path.exists() {
        let template = r#"{
  "Print Debug": {
    "prefix": "dbglog",
    "body": ["println!(\"DEBUG: {:?}\", $1);"],
    "description": "Quick debug print"
  }
}
"#;
        let _ = std::fs::write(&path, template);
    }
    crate::controller::open_file_at_line(m, ctx, &path, Some(1));
    crate::controller::load_local_themes_and_snippets(m);
    m.status_message = m
        .strings
        .tr("Opened user snippets (~/.config/codecraft/snippets.json)", "Benutzer-Snippets geöffnet (~/.config/codecraft/snippets.json)")
        .into();
}

pub fn export_settings_sync_bundle(m: &mut CodeCraftModel) {
    let dir = config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("sync-bundle.json");
    let payload = serde_json::json!({
        "account": m.settings_sync_account,
        "enabled": m.settings_sync_enabled,
        "language": match m.strings.lang { crate::i18n::Language::De => "De", crate::i18n::Language::En => "En" },
        "theme": format!("{:?}", m.theme_preset),
        "custom_theme": {
            "bg_chrome": m.custom_theme.bg_chrome,
            "bg_editor": m.custom_theme.bg_editor,
            "bg_input": m.custom_theme.bg_input,
            "border": m.custom_theme.border,
            "hover_bg": m.custom_theme.hover_bg,
            "text_bright": m.custom_theme.text_bright,
            "text_muted": m.custom_theme.text_muted,
            "accent": m.custom_theme.accent,
            "is_light": m.custom_theme.is_light,
        },
        "density": format!("{:?}", m.layout_density),
        "profile": format!("{:?}", m.active_profile),
          "logo_color_mode": format!("{:?}", m.logo_color_mode),
          "logo_custom_color": m.logo_custom_color,
          "logo_secondary_color": m.logo_secondary_color,
          "icon_color_mode": format!("{:?}", m.icon_color_mode),
          "icon_custom_color": m.icon_custom_color,
          "icon_secondary_color": m.icon_secondary_color,
    });
    match std::fs::write(&path, serde_json::to_string_pretty(&payload).unwrap_or_default()) {
        Ok(_) => {
            m.settings_sync_last = path.display().to_string();
            m.status_message = m.strings.tr("Settings Sync bundle exported.", "Settings-Sync-Paket exportiert.").into();
        }
        Err(e) => {
            m.status_message = format!("Sync export error: {}", e);
        }
    }
}

pub fn import_settings_sync_bundle(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let path = config_dir().join("sync-bundle.json");
    let Ok(txt) = std::fs::read_to_string(&path) else {
        m.status_message = m.strings.tr("No sync bundle found yet.", "Noch kein Sync-Paket vorhanden.").into();
        return;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else {
        m.status_message = m.strings.tr("Invalid sync bundle JSON.", "Ungültiges Sync-Paket (JSON).").into();
        return;
    };
    if let Some(acc) = v["account"].as_str() {
        m.settings_sync_account = acc.to_string();
    }
    if let Some(en) = v["enabled"].as_bool() {
        m.settings_sync_enabled = en;
    }
    if let Some(ct) = v.get("custom_theme") {
        let parse_rgb = |k: &str, def: [u8; 3]| -> [u8; 3] {
            ct.get(k)
                .and_then(|a| a.as_array())
                .filter(|a| a.len() == 3)
                .map(|a| [
                    a[0].as_u64().unwrap_or(def[0] as u64) as u8,
                    a[1].as_u64().unwrap_or(def[1] as u64) as u8,
                    a[2].as_u64().unwrap_or(def[2] as u64) as u8,
                ])
                .unwrap_or(def)
        };
        m.custom_theme.bg_chrome = parse_rgb("bg_chrome", m.custom_theme.bg_chrome);
        m.custom_theme.bg_editor = parse_rgb("bg_editor", m.custom_theme.bg_editor);
        m.custom_theme.bg_input = parse_rgb("bg_input", m.custom_theme.bg_input);
        m.custom_theme.border = parse_rgb("border", m.custom_theme.border);
        m.custom_theme.hover_bg = parse_rgb("hover_bg", m.custom_theme.hover_bg);
        m.custom_theme.text_bright = parse_rgb("text_bright", m.custom_theme.text_bright);
        m.custom_theme.text_muted = parse_rgb("text_muted", m.custom_theme.text_muted);
        m.custom_theme.accent = parse_rgb("accent", m.custom_theme.accent);
        if let Some(il) = ct.get("is_light").and_then(|b| b.as_bool()) {
            m.custom_theme.is_light = il;
        }
    }
    match v["theme"].as_str() {
        Some("Midnight") => apply_theme_preset(m, ctx, ThemePreset::Midnight),
        Some("HighContrast") => apply_theme_preset(m, ctx, ThemePreset::HighContrast),
        Some("Light") => apply_theme_preset(m, ctx, ThemePreset::Light),
        Some("Custom") => apply_theme_preset(m, ctx, ThemePreset::Custom),
        _ => apply_theme_preset(m, ctx, ThemePreset::Dark),
    }
    match v["density"].as_str() {
        Some("Compact") => apply_layout_density(m, ctx, LayoutDensity::Compact),
        _ => apply_layout_density(m, ctx, LayoutDensity::Default),
    }
    match v["profile"].as_str() {
        Some("Focus") => apply_profile(m, ctx, ProfilePreset::Focus),
        Some("AiFirst") => apply_profile(m, ctx, ProfilePreset::AiFirst),
        _ => apply_profile(m, ctx, ProfilePreset::Default),
    }
    m.settings_sync_last = path.display().to_string();
    m.status_message = m.strings.tr("Settings Sync bundle imported.", "Settings-Sync-Paket importiert.").into();
}


pub fn rebuild_logo_textures(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((w, h, ref rgba)) = m.logo_raw_rgba else {
        return;
    };
    let pal = crate::ui::theme::ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
    let craft_tint: Option<[u8; 3]> = match m.logo_color_mode {
        crate::model::LogoColorMode::Original => None,
        crate::model::LogoColorMode::Accent => Some([pal.accent.r(), pal.accent.g(), pal.accent.b()]),
        crate::model::LogoColorMode::Custom => Some(m.logo_custom_color),
    };
    let base_tint: Option<[u8; 3]> = match m.logo_color_mode {
        crate::model::LogoColorMode::Custom => Some(m.logo_secondary_color),
        _ => None,
    };

    let mut dark_img = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
    for px in &mut dark_img.pixels {
        if px.a() == 0 {
            continue;
        }
        let (r, g, b, a) = (px.r(), px.g(), px.b(), px.a());
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let sat = max_c.saturating_sub(min_c);
        let factor = (max_c as f32) / 255.0;

        if sat >= 45 {
            // Farbige Pixel ("Craft") einfärben, Helligkeit erhalten
            if let Some([tr, tg, tb]) = craft_tint {
                *px = egui::Color32::from_rgba_unmultiplied(
                    ((tr as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    ((tg as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    ((tb as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    a,
                );
            }
        } else if let Some([sr, sg, sb]) = base_tint {
            // Neutrale Pixel (Spinne, Netz, "Code" & Untertitel) einfärben, Schattierung erhalten
            *px = egui::Color32::from_rgba_unmultiplied(
                ((sr as f32) * factor).round().clamp(0.0, 255.0) as u8,
                ((sg as f32) * factor).round().clamp(0.0, 255.0) as u8,
                ((sb as f32) * factor).round().clamp(0.0, 255.0) as u8,
                a,
            );
        }
    }

    let mut light_img = dark_img.clone();
    // Nur bei Original / Akzentfarbe automatisch für helle Themes abdunkeln;
    // bei Eigener Farbe bleibt exakt die gewählte Hauptfarbe erhalten.
    if base_tint.is_none() {
        for px in &mut light_img.pixels {
            if px.a() == 0 {
                continue;
            }
            let (r, g, b, a) = (px.r(), px.g(), px.b(), px.a());
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            if max_c.saturating_sub(min_c) < 45 && max_c > 110 {
                let inv = 255u8.saturating_sub(max_c).saturating_add(18).min(235);
                *px = egui::Color32::from_rgba_unmultiplied(inv, inv, inv, a);
            }
        }
    }

    m.logo_tex = Some(ctx.load_texture("codecraft_logo", dark_img, egui::TextureOptions::LINEAR));
    m.logo_tex_light = Some(ctx.load_texture("codecraft_logo_light", light_img, egui::TextureOptions::LINEAR));
}


pub fn rebuild_icon_texture(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((w, h, ref rgba)) = m.icon_raw_rgba else {
        return;
    };
    let pal = crate::ui::theme::ThemePalette::for_preset(m.theme_preset, &m.custom_theme);
    let accent_tint: Option<[u8; 3]> = match m.icon_color_mode {
        crate::model::LogoColorMode::Original => None,
        crate::model::LogoColorMode::Accent => Some([pal.accent.r(), pal.accent.g(), pal.accent.b()]),
        crate::model::LogoColorMode::Custom => Some(m.icon_custom_color),
    };
    let base_tint: Option<[u8; 3]> = match m.icon_color_mode {
        crate::model::LogoColorMode::Custom => Some(m.icon_secondary_color),
        _ => None,
    };

    let mut img = egui::ColorImage::from_rgba_unmultiplied([w, h], rgba);
    if accent_tint.is_some() || base_tint.is_some() {
        for px in &mut img.pixels {
            if px.a() == 0 {
                continue;
            }
            let (r, g, b, a) = (px.r(), px.g(), px.b(), px.a());
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let sat = max_c.saturating_sub(min_c);
            let factor = (max_c as f32) / 255.0;

            if sat >= 35 {
                if let Some([tr, tg, tb]) = accent_tint {
                    *px = egui::Color32::from_rgba_unmultiplied(
                        ((tr as f32) * factor).round().clamp(0.0, 255.0) as u8,
                        ((tg as f32) * factor).round().clamp(0.0, 255.0) as u8,
                        ((tb as f32) * factor).round().clamp(0.0, 255.0) as u8,
                        a,
                    );
                }
            } else if let Some([sr, sg, sb]) = base_tint {
                *px = egui::Color32::from_rgba_unmultiplied(
                    ((sr as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    ((sg as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    ((sb as f32) * factor).round().clamp(0.0, 255.0) as u8,
                    a,
                );
            }
        }
    }

    let out_rgba: Vec<u8> = img
        .pixels
        .iter()
        .flat_map(|px| px.to_srgba_unmultiplied())
        .collect();

    // 1. Taskleiste & Fenster-Icon (X11 / Windows live)
    ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(
        egui::IconData {
            rgba: out_rgba.clone(),
            width: w as u32,
            height: h as u32,
        },
    ))));

    // 2. PNG-Export + vorhandene .desktop-Verknüpfungen aktualisieren (Wayland / Starter / Desktop)
    sync_system_icon_files(w as u32, h as u32, &out_rgba);

    m.icon_tex = Some(ctx.load_texture("codecraft_icon", img, egui::TextureOptions::LINEAR));
}

fn sync_system_icon_files(w: u32, h: u32, rgba: &[u8]) {
    let Ok(home) = std::env::var("HOME") else {
        return;
    };
    let home_dir = std::path::PathBuf::from(home);
    let cfg_dir = home_dir.join(".config/codecraft");
    if std::fs::create_dir_all(&cfg_dir).is_err() {
        return;
    }
    let icon_path = cfg_dir.join("icon_custom.png");
    let Some(buf) = image::RgbaImage::from_raw(w, h, rgba.to_vec()) else {
        return;
    };
    if buf.save(&icon_path).is_err() {
        return;
    }

    let icon_line = format!("Icon={}", icon_path.display());
    let candidates = [
        home_dir.join(".local/share/applications/codecraft.desktop"),
        home_dir.join(".local/share/applications/CodeCraft.desktop"),
        home_dir.join("Desktop/codecraft.desktop"),
        home_dir.join("Desktop/CodeCraft.desktop"),
        home_dir.join("Schreibtisch/codecraft.desktop"),
        home_dir.join("Schreibtisch/CodeCraft.desktop"),
    ];
    for desk in candidates {
        let Ok(content) = std::fs::read_to_string(&desk) else {
            continue;
        };
        let mut replaced = false;
        let mut out_lines: Vec<String> = content
            .lines()
            .map(|line| {
                if line.starts_with("Icon=") {
                    replaced = true;
                    icon_line.clone()
                } else {
                    line.to_string()
                }
            })
            .collect();
        if !replaced {
            out_lines.push(icon_line.clone());
        }
        let mut updated = out_lines.join("\n");
        updated.push('\n');
        let _ = std::fs::write(&desk, updated);
    }
}
