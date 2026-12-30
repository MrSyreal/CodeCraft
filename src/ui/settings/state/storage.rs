use super::prefs;
use crate::model::CodeCraftModel;
use eframe::egui;

pub(super) fn user_settings_path() -> std::path::PathBuf {
    crate::platform::config_dir().join("settings.json")
}

pub(super) fn workspace_settings_path(m: &CodeCraftModel) -> Option<std::path::PathBuf> {
    m.workspace_root
        .as_ref()
        .map(|root| root.join(".codecraft").join("settings.json"))
}

pub(super) fn parse_logo_color_mode(val: Option<&str>) -> crate::model::LogoColorMode {
    match val {
        Some("Accent") => crate::model::LogoColorMode::Accent,
        Some("Custom") => crate::model::LogoColorMode::Custom,
        _ => crate::model::LogoColorMode::Original,
    }
}

fn parse_rgb3(v: &serde_json::Value, default: [u8; 3]) -> [u8; 3] {
    let Some(arr) = v.as_array() else {
        return default;
    };
    if arr.len() != 3 {
        return default;
    }
    let r = arr[0]
        .as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .unwrap_or(default[0]);
    let g = arr[1]
        .as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .unwrap_or(default[1]);
    let b = arr[2]
        .as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .unwrap_or(default[2]);
    [r, g, b]
}

pub fn load_settings_json(ctx: &egui::Context, m: &mut CodeCraftModel) {
    let path = user_settings_path();
    let Ok(txt) = std::fs::read_to_string(&path) else {
        return;
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) else {
        return;
    };

    if let Some(lang) = v["language"].as_str() {
        m.strings.lang = match lang {
            "En" | "en" => crate::i18n::Language::En,
            _ => crate::i18n::Language::De,
        };
    }

    if let Some(ct) = v.get("custom_theme") {
        m.custom_theme.bg_chrome = parse_rgb3(&ct["bg_chrome"], m.custom_theme.bg_chrome);
        m.custom_theme.bg_editor = parse_rgb3(&ct["bg_editor"], m.custom_theme.bg_editor);
        m.custom_theme.bg_input = parse_rgb3(&ct["bg_input"], m.custom_theme.bg_input);
        m.custom_theme.border = parse_rgb3(&ct["border"], m.custom_theme.border);
        m.custom_theme.hover_bg = parse_rgb3(&ct["hover_bg"], m.custom_theme.hover_bg);
        m.custom_theme.text_bright = parse_rgb3(&ct["text_bright"], m.custom_theme.text_bright);
        m.custom_theme.text_muted = parse_rgb3(&ct["text_muted"], m.custom_theme.text_muted);
        m.custom_theme.accent = parse_rgb3(&ct["accent"], m.custom_theme.accent);
        if let Some(is_light) = ct["is_light"].as_bool() {
            m.custom_theme.is_light = is_light;
        }
    }

    m.logo_color_mode = parse_logo_color_mode(v["logo_color_mode"].as_str());
    m.logo_custom_color = parse_rgb3(&v["logo_custom_color"], m.logo_custom_color);
    m.logo_secondary_color = parse_rgb3(&v["logo_secondary_color"], m.logo_secondary_color);

    m.icon_color_mode = parse_logo_color_mode(v["icon_color_mode"].as_str());
    m.icon_custom_color = parse_rgb3(&v["icon_custom_color"], m.icon_custom_color);
    m.icon_secondary_color = parse_rgb3(&v["icon_secondary_color"], m.icon_secondary_color);

    if let Some(ac) = v["status_autocomplete"].as_bool() {
        m.status_autocomplete = ac;
    }
    if let Some(att) = v["attach_active_tab"].as_bool() {
        m.attach_active_tab = att;
    }
    if let Some(n) = v["agent_max_steps_local"].as_u64() {
        m.agent_max_steps_local = (n as usize).clamp(1, 50);
    }
    if let Some(n) = v["agent_max_steps_cloud"].as_u64() {
        m.agent_max_steps_cloud = (n as usize).clamp(1, 50);
    }
    if let Some(b) = v["agent_loop_guard"].as_bool() {
        m.agent_loop_guard = b;
    }
    if let Some(b) = v["shell_safety_filter"].as_bool() {
        m.shell_safety_filter = b;
    }
    if let Some(v_auto) = v["auto_save"].as_bool() {
        m.auto_save = v_auto;
    }
    if let Some(v_zoom) = v["ui_zoom_level"].as_i64() {
        m.ui_zoom_level = (v_zoom as i32).clamp(-4, 10);
    }
    if let Some(v_mode) = v["agent_mode"].as_u64() {
        m.agent_mode = (v_mode as u8).min(2);
        m.auto_pilot = m.agent_mode == 2;
    } else if let Some(v_pilot) = v["auto_pilot"].as_bool() {
        m.auto_pilot = v_pilot;
        m.agent_mode = if v_pilot { 2 } else { 1 };
    }
    if let Some(v_wel) = v["welcome_active"].as_bool() {
        m.welcome_active = v_wel;
    }
    if let Some(v_sb) = v["show_left_sidebar"].as_bool() {
        m.show_left_sidebar = v_sb;
    }
    if let Some(v_ch) = v["show_right_chat"].as_bool() {
        m.show_right_chat = v_ch;
    }
    if let Some(v_bp) = v["show_bottom_panel"].as_bool() {
        m.show_bottom_panel = v_bp;
    }

    let tab_size = v["tab_size"].as_u64().unwrap_or(4) as usize;
    let font_size = v["editor_font_size"].as_f64().unwrap_or(13.5) as f32;
    let auto_pairs = v["setting_auto_pairs"].as_bool().unwrap_or(true);
    let smart_indent = v["setting_smart_indent"].as_bool().unwrap_or(true);
    let inline_err = v["setting_inline_error_lens"].as_bool().unwrap_or(true);
    ctx.data_mut(|d| {
        d.insert_temp(egui::Id::new("cc_tab_size"), tab_size);
        d.insert_temp(egui::Id::new("cc_font_size"), font_size);
        d.insert_temp(egui::Id::new("cc_auto_pairs"), auto_pairs);
        d.insert_temp(egui::Id::new("cc_smart_indent"), smart_indent);
        d.insert_temp(egui::Id::new("cc_inline_err"), inline_err);
    });

    let preset = match v["theme"].as_str() {
        Some("Midnight") => crate::model::ThemePreset::Midnight,
        Some("HighContrast") => crate::model::ThemePreset::HighContrast,
        Some("Light") => crate::model::ThemePreset::Light,
        Some("Custom") => crate::model::ThemePreset::Custom,
        _ => crate::model::ThemePreset::Dark,
    };
    crate::controller::apply_theme_preset(m, ctx, preset);

    let density = match v["layout_density"].as_str() {
        Some("Compact") => crate::model::LayoutDensity::Compact,
        _ => crate::model::LayoutDensity::Default,
    };
    crate::controller::apply_layout_density(m, ctx, density);

    let profile = match v["profile"].as_str() {
        Some("Focus") => crate::model::ProfilePreset::Focus,
        Some("AiFirst") => crate::model::ProfilePreset::AiFirst,
        _ => crate::model::ProfilePreset::Default,
    };
    crate::controller::apply_profile(m, ctx, profile);
    if let Some(v_sb) = v["show_left_sidebar"].as_bool() {
        m.show_left_sidebar = v_sb;
    }
    if let Some(v_ch) = v["show_right_chat"].as_bool() {
        m.show_right_chat = v_ch;
    }
    prefs::IdePrefs::load_from_json(&v, ctx, m);
    prefs::IdePrefs::apply_workspace_overlay(ctx, m);
}

pub(super) fn build_settings_json_string(
    ctx: &egui::Context,
    m: &CodeCraftModel,
    workspace_scope: bool,
) -> String {
    let tab_size: usize =
        ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_tab_size"), 4usize));
    let font_size: f32 =
        ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_font_size"), 13.5_f32));
    let auto_pairs: bool =
        ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_auto_pairs"), true));
    let smart_indent: bool =
        ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_smart_indent"), true));
    let inline_err: bool =
        ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_inline_err"), true));

    let mut json_val = if workspace_scope {
        serde_json::json!({
            "auto_save": m.auto_save,
            "tab_size": tab_size,
            "editor_font_size": font_size,
            "setting_auto_pairs": auto_pairs,
            "setting_smart_indent": smart_indent,
            "setting_inline_error_lens": inline_err,
            "editor_word_wrap": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_word_wrap")).unwrap_or(true)),
            "editor_render_whitespace": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_render_whitespace")).unwrap_or(false)),
            "editor_minimap": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_minimap")).unwrap_or(true)),
            "editor_format_on_save": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_format_on_save")).unwrap_or(false)),
            "terminal_font_size": ctx.data(|d| d.get_temp::<f32>(egui::Id::new("cc_term_font_size")).unwrap_or(13.0)),
        })
    } else {
        serde_json::json!({
            "language": match m.strings.lang { crate::i18n::Language::De => "De", crate::i18n::Language::En => "En" },
            "theme": format!("{:?}", m.theme_preset),
            "logo_color_mode": format!("{:?}", m.logo_color_mode),
            "logo_custom_color": m.logo_custom_color,
            "logo_secondary_color": m.logo_secondary_color,
            "icon_color_mode": format!("{:?}", m.icon_color_mode),
            "icon_custom_color": m.icon_custom_color,
            "icon_secondary_color": m.icon_secondary_color,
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
            "layout_density": format!("{:?}", m.layout_density),
            "profile": format!("{:?}", m.active_profile),
            "status_autocomplete": m.status_autocomplete,
            "attach_active_tab": m.attach_active_tab,
            "agent_max_steps_local": m.agent_max_steps_local,
            "agent_max_steps_cloud": m.agent_max_steps_cloud,
            "agent_loop_guard": m.agent_loop_guard,
            "shell_safety_filter": m.shell_safety_filter,
            "auto_save": m.auto_save,
            "ui_zoom_level": m.ui_zoom_level,
            "auto_pilot": m.auto_pilot,
            "agent_mode": m.agent_mode,
            "welcome_active": m.welcome_active,
            "show_left_sidebar": m.show_left_sidebar,
            "show_right_chat": m.show_right_chat,
            "show_bottom_panel": m.show_bottom_panel,
            "tab_size": tab_size,
            "editor_font_size": font_size,
            "setting_auto_pairs": auto_pairs,
            "setting_smart_indent": smart_indent,
            "setting_inline_error_lens": inline_err,
            "editor_word_wrap": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_word_wrap")).unwrap_or(true)),
            "editor_render_whitespace": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_render_whitespace")).unwrap_or(false)),
            "editor_minimap": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_minimap")).unwrap_or(true)),
            "editor_format_on_save": ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_format_on_save")).unwrap_or(false)),
            "terminal_font_size": ctx.data(|d| d.get_temp::<f32>(egui::Id::new("cc_term_font_size")).unwrap_or(13.0)),
        })
    };

    if let Some(map) = json_val.as_object_mut() {
        prefs::IdePrefs::get(ctx).write_into_map(map, m);
        if workspace_scope {
            map.remove("security_workspace_trust");
            map.remove("security_local_only_ai");
            map.remove("ext_auto_update");
        }
    }
    serde_json::to_string_pretty(&json_val).unwrap_or_default()
}

pub(super) fn save_settings_for_scope(
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    workspace_scope: bool,
) {
    let target = if workspace_scope {
        let Some(p) = workspace_settings_path(m) else {
            m.status_message = m
                .strings
                .tr(
                    "No workspace folder open.",
                    "Kein Workspace-Ordner geöffnet.",
                )
                .into();
            return;
        };
        p
    } else {
        user_settings_path()
    };
    if let Some(parent) = target.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let json_txt = build_settings_json_string(ctx, m, workspace_scope);
    let _ = std::fs::write(&target, json_txt);
    m.status_message = format!(
        "{} {}",
        m.strings
            .tr("Settings saved to", "Einstellungen gespeichert in"),
        target.display()
    );
}
