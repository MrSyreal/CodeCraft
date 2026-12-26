use crate::model::{CodeCraftModel, ExtensionEntry};



/// Gibt das lokale Erweiterungs-Verzeichnis zurück (~/.codecraft/extensions).
pub fn extensions_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let dir = std::path::PathBuf::from(home).join(".codecraft").join("extensions");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Installiert eine lokale .vsix-Datei über unzip nach ~/.codecraft/extensions/<name>/.
pub fn install_vsix_from_path(m: &mut CodeCraftModel, vsix_path: &std::path::Path) {
    let stem = vsix_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("custom-extension")
        .to_string();
    let target = extensions_dir().join(&stem);
    let _ = std::fs::create_dir_all(&target);

    match std::process::Command::new("unzip")
        .arg("-o")
        .arg(vsix_path)
        .arg("-d")
        .arg(&target)
        .output()
    {
        Ok(out) if out.status.success() => {
            let badge: String = stem
                .chars()
                .filter(|c| c.is_alphanumeric())
                .take(2)
                .collect::<String>()
                .to_uppercase();
            m.extensions.insert(
                0,
                ExtensionEntry {
                    id: format!("local.{}", stem),
                    name: stem.clone(),
                    badge: if badge.is_empty() { "VX".into() } else { badge },
                    description: format!("Lokal installiert aus {}", vsix_path.display()),
                    downloads: 0,
                    installed: true,
                },
            );
            m.status_message = format!("VSIX installiert: {}", stem);
        }
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            m.status_message = format!("VSIX-Fehler: {}", err.trim());
        }
        Err(e) => {
            m.status_message = format!("unzip nicht verfügbar: {}", e);
        }
    }
}


/// Lädt alle lokal installierten Erweiterungen aus ~/.codecraft/extensions/*/package.json
pub fn load_local_extensions(m: &mut CodeCraftModel) {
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
        let manifest_path = p.join("package.json");
        let (id, name, desc) = if let Ok(txt) = std::fs::read_to_string(&manifest_path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&txt) {
                let n = v["name"].as_str().unwrap_or("plugin").to_string();
                let dname = v["displayName"].as_str().unwrap_or(&n).to_string();
                let desc = v["description"].as_str().unwrap_or("Lokale Erweiterung").to_string();
                let pub_name = v["publisher"].as_str().unwrap_or("local");
                (format!("{}.{}", pub_name, n), dname, desc)
            } else {
                let f = p.file_name().and_then(|s| s.to_str()).unwrap_or("plugin").to_string();
                (format!("local.{}", f), f, "Lokale Erweiterung".to_string())
            }
        } else {
            let f = p.file_name().and_then(|s| s.to_str()).unwrap_or("plugin").to_string();
            (format!("local.{}", f), f, "Lokale Erweiterung".to_string())
        };

        if m.extensions.iter().any(|e| e.id == id) {
            continue;
        }
        let badge: String = name
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(2)
            .collect::<String>()
            .to_uppercase();
        m.extensions.push(ExtensionEntry {
            id,
            name,
            badge: if badge.is_empty() { "LC".into() } else { badge },
            description: desc,
            downloads: 0,
            installed: true,
        });
    }
}

/// Deinstalliert eine lokale Erweiterung (entfernt Ordner aus ~/.codecraft/extensions/)
pub fn uninstall_extension(m: &mut CodeCraftModel, ext_id: &str) {
    let dir = extensions_dir();
    let short_name = ext_id.split('.').next_back().unwrap_or(ext_id);
    for candidate in [dir.join(ext_id), dir.join(short_name)] {
        if candidate.is_dir() {
            let _ = std::fs::remove_dir_all(&candidate);
        }
    }
    if let Some(ext) = m.extensions.iter_mut().find(|e| e.id == ext_id) {
        ext.installed = false;
    }
    m.status_message = format!("Erweiterung deinstalliert: {}", ext_id);
}

