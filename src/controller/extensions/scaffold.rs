use crate::model::{CodeCraftModel, ExtensionEntry};


use super::*;

/// Erstellt ein neues Erweiterungs-Grundgerüst (theme, snippet, mcp) für Nutzer oder KI-Agenten.
pub fn create_extension_scaffold(
    m: &mut CodeCraftModel,
    ext_id: &str,
    display_name: &str,
    kind: &str,
    description: &str,
) -> Result<std::path::PathBuf, String> {
    let safe_id: String = ext_id
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == '.')
        .collect();
    if safe_id.is_empty() {
        return Err("Ungültige Erweiterungs-ID.".into());
    }
    let dir = extensions_dir().join(&safe_id);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

    let manifest = serde_json::json!({
        "name": safe_id,
        "displayName": display_name,
        "version": "0.1.0",
        "description": description,
        "codecraftKind": kind,
        "publisher": "codecraft-local"
    });
    std::fs::write(
        dir.join("package.json"),
        serde_json::to_string_pretty(&manifest).unwrap_or_default(),
    )
    .map_err(|e| e.to_string())?;

    match kind {
        "theme" => {
            let theme = serde_json::json!({
                "name": display_name,
                "type": "dark",
                "colors": {
                    "editor.background": "#1e1e1e",
                    "editor.foreground": "#d4d4d4"
                }
            });
            std::fs::write(
                dir.join("theme.json"),
                serde_json::to_string_pretty(&theme).unwrap_or_default(),
            )
            .map_err(|e| e.to_string())?;
        }
        "snippet" => {
            let snippets = serde_json::json!({
                "Beispiel": {
                    "prefix": "cc",
                    "body": ["// CodeCraft Snippet"],
                    "description": description
                }
            });
            std::fs::write(
                dir.join("snippets.json"),
                serde_json::to_string_pretty(&snippets).unwrap_or_default(),
            )
            .map_err(|e| e.to_string())?;
        }
        _ => {
            let readme = format!("# {}

{}

Typ: {}
", display_name, description, kind);
            std::fs::write(dir.join("README.md"), readme).map_err(|e| e.to_string())?;
        }
    }

    let badge: String = display_name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    m.extensions.insert(
        0,
        ExtensionEntry {
            id: format!("local.{}", safe_id),
            name: display_name.to_string(),
            badge: if badge.is_empty() { "CC".into() } else { badge },
            description: description.to_string(),
            downloads: 0,
            installed: true,
        },
    );
    m.status_message = format!("Erweiterung erstellt: {}", dir.display());
    Ok(dir)
}


