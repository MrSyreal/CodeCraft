use eframe::egui::{self};
use crate::model::{CodeCraftModel, LayoutDensity, ProfilePreset, ThemePreset};
#[allow(unused_imports)]
use super::*;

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


