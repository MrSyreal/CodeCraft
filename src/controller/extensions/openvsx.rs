use crate::model::{CodeCraftModel, ExtensionEntry};
use eframe::egui;
use std::sync::mpsc::channel;
use std::thread;


use super::*;

pub fn search_openvsx(m: &mut CodeCraftModel) {
    let raw = m.ext_search_query.trim().to_string();
    let raw_lc = raw.to_lowercase();
    if matches!(
        raw_lc.as_str(),
        "@installed" | "@enabled" | "@disabled" | "@builtin" | "@outdated"
    ) || m.ext_searching
    {
        return;
    }
    m.ext_searching = true;
    m.ext_search_error = None;
    let (tx, rx) = channel();
    m.ext_search_rx = Some(rx);

    thread::spawn(move || {
        let url = match raw_lc.as_str() {
            "" | "@popular" => {
                "https://open-vsx.org/api/-/search?sortBy=downloadCount&sortOrder=desc&size=50".to_string()
            }
            "@new" | "@recentlypublished" | "@recentlyupdated" => {
                "https://open-vsx.org/api/-/search?sortBy=timestamp&sortOrder=desc&size=50".to_string()
            }
            "@featured" => {
                "https://open-vsx.org/api/-/search?sortBy=averageRating&sortOrder=desc&size=50".to_string()
            }
            "@mcp" => {
                "https://open-vsx.org/api/-/search?query=mcp&sortBy=downloadCount&sortOrder=desc&size=50".to_string()
            }
            "@agentplugins" => {
                "https://open-vsx.org/api/-/search?query=agent&sortBy=downloadCount&sortOrder=desc&size=50".to_string()
            }
            "@deprecated" => {
                "https://open-vsx.org/api/-/search?query=deprecated&sortBy=timestamp&sortOrder=desc&size=50".to_string()
            }
            _ => {
                let encoded = raw.replace(' ', "%20");
                format!(
                    "https://open-vsx.org/api/-/search?query={}&sortBy=downloadCount&sortOrder=desc&size=50",
                    encoded
                )
            }
        };
        let result = match ureq::get(&url).call() {
            Ok(resp) => match resp.into_json::<serde_json::Value>() {
                Ok(v) => {
                    let mut found = Vec::new();
                    if let Some(arr) = v["extensions"].as_array() {
                        for item in arr {
                            let ns = item["namespace"].as_str().unwrap_or("");
                            let name = item["name"].as_str().unwrap_or("");
                            let display = item["displayName"].as_str().unwrap_or(name);
                            let desc = item["description"].as_str().unwrap_or("");
                            let downloads = item["downloadCount"].as_u64().unwrap_or(0);
                            let badge: String = display
                                .chars()
                                .filter(|c| c.is_alphanumeric())
                                .take(2)
                                .collect::<String>()
                                .to_uppercase();
                            found.push(ExtensionEntry {
                                id: format!("{}.{}", ns, name),
                                name: display.to_string(),
                                badge: if badge.is_empty() { "EX".into() } else { badge },
                                description: desc.to_string(),
                                downloads,
                                installed: false,
                            });
                        }
                    }
                    Ok(found)
                }
                Err(e) => Err(format!("JSON-Fehler: {}", e)),
            },
            Err(e) => Err(format!("Open VSX nicht erreichbar: {}", e)),
        };
        let _ = tx.send(result);
    });
}

pub fn poll_ext_search(m: &mut CodeCraftModel, ctx: &egui::Context) {
    if let Some(rx) = &m.ext_search_rx {
        match rx.try_recv() {
            Ok(Ok(found)) => {
                for ext in found {
                    if !m.extensions.iter().any(|e| e.id == ext.id) {
                        m.extensions.push(ext);
                    }
                }
                m.ext_searching = false;
                m.ext_search_rx = None;
            }
            Ok(Err(err)) => {
                m.ext_search_error = Some(err);
                m.ext_searching = false;
                m.ext_search_rx = None;
            }
            Err(_) => ctx.request_repaint(),
        }
    }
}



/// Lädt eine Erweiterung von Open VSX als .vsix herunter und entpackt sie lokal
pub fn install_openvsx_extension(m: &mut CodeCraftModel, ext_id: &str) {
    let parts: Vec<&str> = ext_id.splitn(2, '.').collect();
    if parts.len() != 2 {
        m.status_message = format!("Ungültige Open-VSX-ID: {}", ext_id);
        return;
    }
    let (ns, name) = (parts[0].to_string(), parts[1].to_string());
    let ext_id_owned = ext_id.to_string();
    let target_dir = extensions_dir().join(&ext_id_owned);

    if let Some(ext) = m.extensions.iter_mut().find(|e| e.id == ext_id) {
        ext.installed = true;
    }
    m.status_message = format!("Lade {} von Open VSX...", ext_id);

    thread::spawn(move || {
        let meta_url = format!("https://open-vsx.org/api/{}/{}", ns, name);
        let resp = match ureq::get(&meta_url).call() {
            Ok(r) => r,
            Err(_) => return,
        };
        let v: serde_json::Value = match resp.into_json() {
            Ok(j) => j,
            Err(_) => return,
        };
        let dl_url = match v["files"]["download"].as_str() {
            Some(u) => u.to_string(),
            None => return,
        };
        let vsix_resp = match ureq::get(&dl_url).call() {
            Ok(r) => r,
            Err(_) => return,
        };
        let mut bytes = Vec::new();
        use std::io::Read;
        if vsix_resp.into_reader().read_to_end(&mut bytes).is_err() {
            return;
        }
        let tmp_vsix = std::env::temp_dir().join(format!("{}.vsix", ext_id_owned));
        if std::fs::write(&tmp_vsix, &bytes).is_ok() {
            let _ = std::fs::create_dir_all(&target_dir);
            let _ = std::process::Command::new("unzip")
                .arg("-o")
                .arg(&tmp_vsix)
                .arg("-d")
                .arg(&target_dir)
                .output();
            let _ = std::fs::remove_file(&tmp_vsix);
        }
    });
}


