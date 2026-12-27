use eframe::egui::{self};
use crate::model::CodeCraftModel;
#[allow(unused_imports)]
use super::*;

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
