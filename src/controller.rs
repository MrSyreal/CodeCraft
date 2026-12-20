use crate::agent::{execute_tool, tool_schema_prompt, AgentStep};
use crate::commands::Command;
use crate::editor::EditorTab;
use crate::model::{ChatMessage, CodeCraftModel, ExtensionEntry, PendingAction, SidebarMode};
use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;
use walkdir::WalkDir;

pub fn ensure_textures(m: &mut CodeCraftModel, ctx: &egui::Context) {
    if m.textures_loaded {
        return;
    }
    m.textures_loaded = true;

    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/icon.png")) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        m.icon_tex = Some(ctx.load_texture("codecraft_icon", color_image, egui::TextureOptions::LINEAR));
    }

    if let Ok(bytes) = std::fs::read("assets/logo.png") {
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            m.logo_tex = Some(ctx.load_texture("codecraft_logo", color_image, egui::TextureOptions::LINEAR));
        }
    }
}

pub fn execute_command(m: &mut CodeCraftModel, cmd: Command, ctx: &egui::Context) {
    match cmd {
        Command::OpenFolder => {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                m.explorer_files = WalkDir::new(&folder)
                    .max_depth(3)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .map(|e| e.into_path())
                    .take(500)
                    .collect();
                m.status_message = format!("Ordner: {}", folder.display());
                m.workspace_root = Some(folder);
                m.show_left_sidebar = true;
                m.sidebar_mode = SidebarMode::Explorer;
            }
        }
        Command::OpenFile { path } => {
            let pb = PathBuf::from(&path);
            if let Some(ws) = m.workspace_root.as_deref() {
                m.lsp.start_for_file(&pb, ws);
            }
            if let Some(idx) = m.tabs.iter().position(|t| t.path.as_ref() == Some(&pb)) {
                m.active_tab = idx;
                m.welcome_active = false;
            } else if let Ok(tab) = EditorTab::from_file(pb) {
                m.tabs.push(tab);
                m.active_tab = m.tabs.len() - 1;
                m.welcome_active = false;
                m.status_message = m.tabs[m.active_tab].title.clone();
            }
        }
        Command::NewTab => {
            m.untitled_counter += 1;
            m.tabs.push(EditorTab::new_untitled(m.untitled_counter));
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        Command::SaveActiveTab => {
            if let Some(tab) = m.tabs.get_mut(m.active_tab) {
                if tab.path.is_none() {
                    if let Some(dest) = rfd::FileDialog::new().save_file() {
                        tab.title = dest
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "saved".into());
                        tab.path = Some(dest);
                    }
                }
                if tab.save().is_ok() {
                    m.status_message = format!("Gespeichert: {}", tab.title);
                }
            }
        }
        Command::CloseActiveTab => {
            if !m.tabs.is_empty() {
                m.tabs.remove(m.active_tab);
                if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                    m.active_tab = m.tabs.len() - 1;
                    m.welcome_active = false;
                }
            }
        }
        Command::ToggleSidebar => m.show_left_sidebar = !m.show_left_sidebar,
        Command::ToggleCommandPalette => {
            m.show_palette = !m.show_palette;
            m.palette_query.clear();
        }
        Command::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
}

pub fn open_single_file(m: &mut CodeCraftModel, ctx: &egui::Context) {
    if let Some(file) = rfd::FileDialog::new().pick_file() {
        execute_command(
            m,
            Command::OpenFile {
                path: file.to_string_lossy().to_string(),
            },
            ctx,
        );
    }
}

pub fn handle_shortcuts(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let (palette, save, new_tab, open_file, toggle_sb, toggle_term, toggle_chat, close_tab, wrap) =
        ctx.input(|i| {
            (
                i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.modifiers.ctrl && i.key_pressed(egui::Key::S),
                i.modifiers.ctrl && i.key_pressed(egui::Key::N),
                i.modifiers.ctrl && i.key_pressed(egui::Key::O),
                i.modifiers.ctrl && i.key_pressed(egui::Key::B),
                i.modifiers.ctrl && i.key_pressed(egui::Key::J),
                i.modifiers.ctrl && i.modifiers.alt && i.key_pressed(egui::Key::I),
                i.modifiers.ctrl && i.key_pressed(egui::Key::W),
                i.modifiers.alt && i.key_pressed(egui::Key::Z),
            )
        });
    if palette {
        execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if save {
        execute_command(m, Command::SaveActiveTab, ctx);
    }
    if new_tab {
        execute_command(m, Command::NewTab, ctx);
    }
    if open_file {
        open_single_file(m, ctx);
    }
    if toggle_sb {
        execute_command(m, Command::ToggleSidebar, ctx);
    }
    if toggle_term {
        m.show_bottom_panel = !m.show_bottom_panel;
    }
    if toggle_chat {
        m.show_right_chat = !m.show_right_chat;
    }
    if close_tab {
        execute_command(m, Command::CloseActiveTab, ctx);
    }
    if wrap {
        m.word_wrap = !m.word_wrap;
    }
}

pub fn reload_agents_config(m: &mut CodeCraftModel) {
    m.agents_config = crate::model::AgentsConfig::load_or_default();
    m.status_message = "agents.json neu geladen".into();
}


/// Sucht automatisch den ersten erreichbaren Ollama- oder OpenAI-Server und das erste verfügbare Modell.
fn resolve_endpoint(
    cfg: &crate::model::SingleAgentConfig,
    discovery_urls: &[String],
) -> Result<(String, String, String), String> {
    let mut candidates = Vec::new();
    if cfg.server != "auto" && !cfg.server.trim().is_empty() {
        candidates.push(cfg.server.trim_end_matches('/').to_string());
    }
    for u in discovery_urls {
        let trimmed = u.trim_end_matches('/').to_string();
        if !candidates.contains(&trimmed) {
            candidates.push(trimmed);
        }
    }

    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_millis(800))
        .timeout_read(std::time::Duration::from_secs(60))
        .build();

    for base in candidates {
        // 1. Ollama testen (/api/tags)
        if cfg.provider == "auto" || cfg.provider.eq_ignore_ascii_case("ollama") {
            let tags_url = format!("{}/api/tags", base);
            if let Ok(r) = agent.get(&tags_url).call() {
                if let Ok(v) = r.into_json::<serde_json::Value>() {
                    let models: Vec<String> = v["models"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|m| m["name"].as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !models.is_empty() {
                        let chosen = if cfg.model != "auto" && models.contains(&cfg.model) {
                            cfg.model.clone()
                        } else {
                            models[0].clone()
                        };
                        return Ok((base, "ollama".into(), chosen));
                    }
                }
            }
        }
        // 2. OpenAI-kompatibel / Bonsai testen (/v1/models)
        if cfg.provider == "auto" || cfg.provider.eq_ignore_ascii_case("openai") {
            let models_url = format!("{}/v1/models", base);
            if let Ok(r) = agent.get(&models_url).call() {
                if let Ok(v) = r.into_json::<serde_json::Value>() {
                    let models: Vec<String> = v["data"]
                        .as_array()
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !models.is_empty() {
                        let chosen = if cfg.model != "auto" && models.contains(&cfg.model) {
                            cfg.model.clone()
                        } else {
                            models[0].clone()
                        };
                        return Ok((base, "openai".into(), chosen));
                    }
                }
            }
        }
    }
    Err("Kein erreichbarer Ollama- oder Bonsai-Server gefunden. Starte Ollama oder prüfe discovery_urls in agents.json.".into())
}

pub fn send_agent_message(m: &mut CodeCraftModel, extra_user_text: Option<String>) {
    let msg = extra_user_text.unwrap_or_else(|| m.chat_input.trim().to_string());
    if msg.is_empty() || m.agent_busy {
        return;
    }
    m.chat_history.push(ChatMessage {
        role: "Du".into(),
        text: msg,
    });
    m.chat_input.clear();
    m.agent_busy = true;
    m.workflow_stage = match m.active_role {
        crate::agent::AgentRole::Planner => 1,
        crate::agent::AgentRole::Coder => 2,
        crate::agent::AgentRole::Reviewer => 3,
    };

    let cfg = m.agents_config.for_role(&m.active_role).clone();
    let discovery_urls = m.agents_config.discovery_urls.clone();
    let active_profile = m.llm_profiles.get(m.active_llm_profile).cloned();
    let sys_prompt = format!(
        "{}\nVerfügbare Tools: {}",
        m.active_role.system_prompt(),
        tool_schema_prompt()
    );

    let mut llm_messages = vec![crate::llm::ChatMessage {
        role: "system".into(),
        content: sys_prompt,
    }];
    for entry in &m.chat_history {
        let role = if entry.role == "Du" || entry.role == "Tool-Ergebnis" {
            "user"
        } else {
            "assistant"
        };
        llm_messages.push(crate::llm::ChatMessage {
            role: role.into(),
            content: entry.text.clone(),
        });
    }

    // Aktive Datei als Kontext anhängen, wenn der Chip im Chat aktiviert ist
    if m.attach_active_tab {
        if let Some(tab) = m.tabs.get(m.active_tab) {
            let snippet = if tab.content.len() > 12000 {
                &tab.content[..12000]
            } else {
                &tab.content
            };
            if let Some(last) = llm_messages.last_mut() {
                last.content = format!(
                    "{}\n\n[Aktive Datei: {}]\n```\n{}\n```",
                    last.content, tab.title, snippet
                );
            }
        }
    }

    let (tx, rx) = channel();
    m.agent_rx = Some(rx);

    thread::spawn(move || {
        let res = match active_profile {
            Some(mut profile) => {
                // Für lokales Ollama optional die bestehende Auto-Discovery nutzen
                if profile.kind == crate::llm::LlmProviderKind::Ollama {
                    if let Ok((base, _prov, model)) = resolve_endpoint(&cfg, &discovery_urls) {
                        profile.base_url = base;
                        profile.model = model;
                    }
                }
                crate::llm::send_chat_request(&profile, &llm_messages)
            }
            None => Err("Kein LLM-Provider-Profil ausgewählt.".into()),
        };
        let _ = tx.send(res);
    });
}

pub fn poll_agent(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let incoming = if let Some(rx) = &m.agent_rx {
        match rx.try_recv() {
            Ok(res) => Some(res),
            Err(_) => {
                ctx.request_repaint();
                None
            }
        }
    } else {
        None
    };

    if let Some(result) = incoming {
        m.agent_busy = false;
        m.agent_rx = None;
        match result {
            Ok(raw) => {
                let role_label = m.active_role.label().to_string();
                // Prüfen, ob das Modell ein Tool-JSON geliefert hat
                if let Ok(step) = serde_json::from_str::<AgentStep>(raw.trim()) {
                    let is_real_action = step
                        .action
                        .as_ref()
                        .map(|a| !a.tool.trim().is_empty() && a.tool.trim() != "null" && a.tool.trim() != "none")
                        .unwrap_or(false);
                    if is_real_action {
                        let action = step.action.unwrap();
                        let readonly = matches!(
                            action.tool.as_str(),
                            "list_dir" | "read_file" | "search_workspace"
                        );
                        let auto_ok = m.auto_pilot
                            || (readonly
                                && m.agents_config
                                    .for_role(&m.active_role)
                                    .auto_approve_readonly);

                        if auto_ok {
                            m.chat_history.push(ChatMessage {
                                role: role_label,
                                text: format!("{} [Auto-Tool: {}]", step.thought, action.tool),
                            });
                            run_pending_action(m, action);
                        } else {
                            m.pending_action = Some(PendingAction {
                                thought: step.thought,
                                call: action,
                            });
                        }
                    } else {
                        m.workflow_stage = 4;
                        m.chat_history.push(ChatMessage {
                            role: role_label,
                            text: step.thought,
                        });
                    }
                } else {
                    m.chat_history.push(ChatMessage {
                        role: role_label,
                        text: raw,
                    });
                }
            }
            Err(err) => {
                m.chat_history.push(ChatMessage {
                    role: "Fehler".into(),
                    text: err,
                });
            }
        }
    }
}

pub fn run_pending_action(m: &mut CodeCraftModel, call: crate::agent::ToolCall) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let out = match call.tool.as_str() {
        "suggest_extension" => {
            let query = call.args["query"]
                .as_str()
                .or_else(|| call.args["id"].as_str())
                .unwrap_or("@popular")
                .to_string();
            m.sidebar_mode = SidebarMode::Extensions;
            m.ext_search_query = query.clone();
            search_openvsx(m);
            format!("Erweiterungssuche geöffnet für: {}", query)
        }
        "install_extension" => {
            if let Some(id) = call.args["id"].as_str() {
                m.sidebar_mode = SidebarMode::Extensions;
                install_openvsx_extension(m, id);
                format!("Installation aus Open VSX gestartet: {}", id)
            } else {
                "FEHLER: Parameter 'id' (z. B. rust-lang.rust-analyzer) fehlt.".to_string()
            }
        }
        "create_extension" => {
            let id = call.args["id"].as_str().unwrap_or("agent-plugin");
            let name = call.args["name"].as_str().unwrap_or(id);
            let kind = call.args["kind"].as_str().unwrap_or("snippet");
            let desc = call.args["description"]
                .as_str()
                .unwrap_or("Vom CodeCraft-Agenten erstellt");
            match create_extension_scaffold(m, id, name, kind, desc) {
                Ok(dir) => {
                    m.sidebar_mode = SidebarMode::Extensions;
                    m.ext_search_query = "@installed".to_string();
                    format!("Erweiterung '{}' erstellt in {}", name, dir.display())
                }
                Err(e) => format!("FEHLER: {}", e),
            }
        }
        _ => match execute_tool(&ws, &call) {
            Ok(s) => s,
            Err(e) => format!("FEHLER: {}", e),
        },
    };
    if let Some(sug) = crate::installer::detect_missing_package(&out) {
        m.install_suggestion = Some(sug);
    }
    m.terminal_lines.push(format!("[Agent-Tool {}] -> {}", call.tool, out.lines().next().unwrap_or("ok")));
    m.chat_history.push(ChatMessage {
        role: "Tool-Ergebnis".into(),
        text: out.clone(),
    });
    // Loop automatisch fortsetzen, damit der Agent auf das Ergebnis reagieren kann
    send_agent_message(m, Some(format!("Tool-Ergebnis für {}: {}", call.tool, out)));
}

pub fn approve_pending_action(m: &mut CodeCraftModel) {
    if let Some(pa) = m.pending_action.take() {
        run_pending_action(m, pa.call);
    }
}

pub fn reject_pending_action(m: &mut CodeCraftModel) {
    if let Some(pa) = m.pending_action.take() {
        m.chat_history.push(ChatMessage {
            role: "System".into(),
            text: format!("Aktion '{}' vom Nutzer abgelehnt.", pa.call.tool),
        });
    }
}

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


pub fn refresh_explorer(m: &mut CodeCraftModel) {
    if let Some(ws) = m.workspace_root.clone() {
        m.explorer_files = WalkDir::new(&ws)
            .max_depth(4)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .map(|e| e.into_path())
            .take(500)
            .collect();
    }
}

pub fn create_file_in_ws(m: &mut CodeCraftModel, rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let full = ws.join(rel.trim());
    if let Some(parent) = full.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::write(&full, "").is_ok() {
        m.workspace_root = Some(ws);
        refresh_explorer(m);
        if let Ok(tab) = EditorTab::from_file(full.clone()) {
            m.tabs.push(tab);
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        m.status_message = format!("Datei erstellt: {}", rel);
    }
}

pub fn create_folder_in_ws(m: &mut CodeCraftModel, rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let full = ws.join(rel.trim());
    if std::fs::create_dir_all(&full).is_ok() {
        m.workspace_root = Some(ws);
        refresh_explorer(m);
        m.status_message = format!("Ordner erstellt: {}", rel);
    }
}

pub fn delete_path(m: &mut CodeCraftModel, target: &PathBuf) {
    let ok = if target.is_dir() {
        std::fs::remove_dir_all(target).is_ok()
    } else {
        std::fs::remove_file(target).is_ok()
    };
    if ok {
        m.tabs.retain(|t| t.path.as_ref() != Some(target));
        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        refresh_explorer(m);
        m.status_message = format!("Gelöscht: {}", target.display());
    }
}

pub fn rename_or_move_path(m: &mut CodeCraftModel, target: &PathBuf, new_rel: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let dest = ws.join(new_rel.trim());
    if let Some(parent) = dest.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if std::fs::rename(target, &dest).is_ok() {
        for t in &mut m.tabs {
            if t.path.as_ref() == Some(target) {
                t.path = Some(dest.clone());
                t.title = dest
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| t.title.clone());
            }
        }
        refresh_explorer(m);
        m.status_message = format!("Verschoben/Umbenannt -> {}", new_rel);
    }
}


pub fn open_in_system_browser(path: &std::path::Path) {
    if cfg!(target_os = "windows") {
        let _ = std::process::Command::new("cmd").args(["/c", "start", ""]).arg(path).spawn();
    } else if cfg!(target_os = "macos") {
        let _ = std::process::Command::new("open").arg(path).spawn();
    } else {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}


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
    let short_name = ext_id.split('.').last().unwrap_or(ext_id);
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

/// Öffnet eine der CodeCraft-Dokumentationen direkt im Editor
pub fn open_doc_file(m: &mut CodeCraftModel, filename: &str) {
    let base = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let mut path = base.join(filename);
    if !path.exists() {
        if let Some(home) = std::env::var_os("HOME") {
            let fallback = PathBuf::from(home).join("codecraft").join(filename);
            if fallback.exists() {
                path = fallback;
            }
        }
    }
    if let Ok(content) = std::fs::read_to_string(&path) {
        m.status_message = format!("Doku geöffnet: {}", filename);
        if let Some(idx) = m.tabs.iter().position(|t| t.path.as_ref() == Some(&path)) {
            m.active_tab = idx;
            m.welcome_active = false;
        } else {
            m.tabs.push(EditorTab {
                title: filename.to_string(),
                path: Some(path),
                rope: ropey::Rope::from_str(&content),
                content,
                dirty: false,
            });
            m.active_tab = m.tabs.len().saturating_sub(1);
            m.welcome_active = false;
        }
    } else {
        m.status_message = format!("Doku nicht gefunden: {}", filename);
    }
}

/// Führt einen Shell-Befehl im Workspace aus und schreibt die Ausgabe ins Terminal-Panel.
pub fn run_terminal_command(m: &mut CodeCraftModel, cmd: &str) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    match std::process::Command::new("sh")
        .arg("-c")
        .arg(cmd)
        .current_dir(&ws)
        .output()
    {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            for line in stdout.lines() {
                m.terminal_lines.push(line.to_string());
            }
            for line in stderr.lines() {
                m.terminal_lines.push(format!("[stderr] {}", line));
            }
            m.terminal_lines.push(format!("[Beendet mit Code {:?}]", out.status.code()));
        }
        Err(e) => {
            m.terminal_lines.push(format!("[FEHLER beim Ausführen]: {}", e));
        }
    }
}


pub fn start_terminal_command_async(m: &mut CodeCraftModel, cmd: &str) {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    m.terminal_lines.push(format!("$ {}", cmd));

    let cmd_str = cmd.to_string();
    let (tx, rx) = channel();
    m.term_rx = Some(rx);

    thread::spawn(move || {
        match Command::new("sh")
            .arg("-c")
            .arg(&cmd_str)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(mut child) => {
                if let Some(stdout) = child.stdout.take() {
                    let reader = BufReader::new(stdout);
                    for line in reader.lines().flatten() {
                        let _ = tx.send(line);
                    }
                }
                if let Some(stderr) = child.stderr.take() {
                    let reader = BufReader::new(stderr);
                    for line in reader.lines().flatten() {
                        let _ = tx.send(line);
                    }
                }
                match child.wait() {
                    Ok(status) => {
                        let _ = tx.send(format!("[Fertig: {}]", status));
                    }
                    Err(e) => {
                        let _ = tx.send(format!("[Fehler beim Warten: {}]", e));
                    }
                }
            }
            Err(e) => {
                let _ = tx.send(format!("[Startfehler: {}]", e));
            }
        }
    });
}

pub fn poll_terminal(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let mut disconnected = false;
    if let Some(rx) = &m.term_rx {
        loop {
            match rx.try_recv() {
                Ok(line) => {
                    m.terminal_lines.push(line);
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                    break;
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
    }
    if disconnected {
        m.term_rx = None;
    }
}


pub fn toggle_live_server(m: &mut CodeCraftModel, file_path: Option<&std::path::Path>) {
    if let Some((mut child, port)) = m.live_server.take() {
        let _ = child.kill();
        let _ = child.wait();
        m.status_message = format!("{} {}", m.strings.tr("Live Server stopped on port", "Live-Server gestoppt auf Port"), port);
        return;
    }

    let port: u16 = 8080;
    let doc_root = m
        .workspace_root
        .clone()
        .or_else(|| file_path.and_then(|p| p.parent().map(|d| d.to_path_buf())))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let is_php = file_path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("php"))
        .unwrap_or(false);

    let spawn_res = if is_php {
        std::process::Command::new("php")
            .args(["-S", &format!("127.0.0.1:{}", port), "-t"])
            .arg(&doc_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
    } else {
        std::process::Command::new("python3")
            .args([
                "-m",
                "http.server",
                &port.to_string(),
                "--bind",
                "127.0.0.1",
                "--directory",
            ])
            .arg(&doc_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
    };

    match spawn_res {
        Ok(child) => {
            m.live_server = Some((child, port));
            let rel_url = file_path
                .and_then(|p| p.strip_prefix(&doc_root).ok())
                .map(|r| format!("http://127.0.0.1:{}/{}", port, r.to_string_lossy()))
                .unwrap_or_else(|| format!("http://127.0.0.1:{}/", port));
            m.status_message = format!("{} {}", m.strings.tr("Live Server started:", "Live-Server gestartet:"), rel_url);
            open_in_system_browser(std::path::Path::new(&rel_url));
        }
        Err(err) => {
            m.status_message = format!("{} {}", m.strings.tr("Live Server error:", "Live-Server Fehler:"), err);
        }
    }
}
