use crate::model::CodeCraftModel;


use super::*;

fn parse_hex_rgb(s: &str) -> Option<(u8, u8, u8)> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

/// Liest theme.json und snippets.json aus allen lokalen Erweiterungen in ~/.codecraft/extensions/
pub fn load_local_themes_and_snippets(m: &mut CodeCraftModel) {
    m.loaded_snippets.clear();
    m.custom_bg_editor = None;
    m.custom_fg_editor = None;

    let dir = extensions_dir();
    let entries = match std::fs::read_dir(&dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_dir() {
            continue;
        }
        // 1. theme.json
        let theme_path = p.join("theme.json");
        if let Ok(txt) = std::fs::read_to_string(&theme_path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                let colors = v.get("colors").unwrap_or(&v);
                if let Some(hex) = colors["editor.background"].as_str() {
                    if let Some(rgb) = parse_hex_rgb(hex) {
                        m.custom_bg_editor = Some(rgb);
                    }
                }
                if let Some(hex) = colors["editor.foreground"].as_str() {
                    if let Some(rgb) = parse_hex_rgb(hex) {
                        m.custom_fg_editor = Some(rgb);
                    }
                }
            }
        }
        // 2. snippets.json
        let snip_path = p.join("snippets.json");
        if let Ok(txt) = std::fs::read_to_string(&snip_path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                if let Some(obj) = v.as_object() {
                    for (_name, item) in obj {
                        let prefix = item["prefix"].as_str().unwrap_or("").to_string();
                        let desc = item["description"].as_str().unwrap_or("").to_string();
                        let body = match &item["body"] {
                            serde_json::Value::String(s) => s.clone(),
                            serde_json::Value::Array(arr) => arr
                                .iter()
                                .filter_map(|x| x.as_str())
                                .collect::<Vec<_>>()
                                .join("\n"),
                            _ => String::new(),
                        };
                        if !prefix.is_empty() && !body.is_empty() {
                            m.loaded_snippets.push((prefix, body, desc));
                        }
                    }
                }
            }
        }
    }
}

