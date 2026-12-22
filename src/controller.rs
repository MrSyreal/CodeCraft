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

/// Sammelt alle erreichbaren Modellnamen über Ollama (/api/tags) und OpenAI-kompatible (/v1/models) Endpunkte.
pub fn discover_models(
    cfg: &crate::model::SingleAgentConfig,
    discovery_urls: &[String],
) -> Vec<String> {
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

    let check_ollama = cfg.provider == "auto" || cfg.provider.eq_ignore_ascii_case("ollama");
    let check_openai = cfg.provider == "auto" || cfg.provider.eq_ignore_ascii_case("openai");

    let mut found = Vec::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = candidates
            .iter()
            .map(|base| {
                let base = base.as_str();
                scope.spawn(move || {
                    let agent = ureq::AgentBuilder::new()
                        .timeout_connect(std::time::Duration::from_millis(250))
                        .timeout_read(std::time::Duration::from_secs(2))
                        .build();
                    let mut local = Vec::new();
                    let mut host_reachable = true;

                    if check_ollama {
                        let url = format!("{}/api/tags", base);
                        match agent.get(&url).call() {
                            Ok(r) => {
                                if let Ok(v) = r.into_json::<serde_json::Value>() {
                                    if let Some(arr) = v["models"].as_array() {
                                        for item in arr {
                                            if let Some(name) = item["name"].as_str() {
                                                local.push(name.to_string());
                                            }
                                        }
                                    }
                                }
                            }
                            Err(ureq::Error::Transport(_)) => host_reachable = false,
                            Err(_) => {}
                        }
                    }

                    if host_reachable && check_openai && local.is_empty() {
                        let url = format!("{}/v1/models", base);
                        if let Ok(r) = agent.get(&url).call() {
                            if let Ok(v) = r.into_json::<serde_json::Value>() {
                                if let Some(arr) = v["data"].as_array() {
                                    for item in arr {
                                        if let Some(id) = item["id"].as_str() {
                                            local.push(id.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    local
                })
            })
            .collect();

        for h in handles {
            if let Ok(list) = h.join() {
                for s in list {
                    if !found.contains(&s) {
                        found.push(s);
                    }
                }
            }
        }
    });

    found.sort();
    found
}

/// Bewertet alle lokal erkannten Modelle für Rolle, Befehl und Kontextgröße.
pub fn select_best_model_for_task(
    roles: &[crate::agent::AgentRole],
    prompt: &str,
    available: &[String],
) -> Option<(String, String)> {
    if available.is_empty() {
        return None;
    }
    let prompt_len = prompt.chars().count();
    let is_large_ctx = prompt_len > 2500;
    let is_quick = prompt_len < 600;
    let p_lc = prompt.to_lowercase();

    let wants_coding = roles.iter().any(|r| {
        matches!(
            r,
            crate::agent::AgentRole::Coder
                | crate::agent::AgentRole::Debugger
                | crate::agent::AgentRole::Tester
        )
    }) || p_lc.contains("/fix")
        || p_lc.contains("/refactor")
        || p_lc.contains("/test")
        || p_lc.contains("```");

    let wants_reasoning = roles.iter().any(|r| {
        matches!(
            r,
            crate::agent::AgentRole::Debugger
                | crate::agent::AgentRole::Architect
                | crate::agent::AgentRole::Planner
                | crate::agent::AgentRole::Reviewer
        )
    }) || p_lc.contains("/debug")
        || p_lc.contains("/review")
        || p_lc.contains("audit")
        || p_lc.contains("architektur");

    let wants_docs = roles
        .iter()
        .all(|r| matches!(r, crate::agent::AgentRole::Docs))
        || p_lc.contains("erkläre")
        || p_lc.contains("doc-kommentare")
        || p_lc.contains("conventional-commit");

    let mut best_model: Option<String> = None;
    let mut best_score = i32::MIN;
    let mut best_reason = String::new();

    for name in available {
        let lc = name.to_lowercase();
        let mut score = 0i32;
        let mut tags: Vec<&'static str> = Vec::new();

        let is_coder = lc.contains("coder") || lc.contains("codellama") || lc.contains("starcoder");
        let is_reasoning = lc.contains("deepseek-r1") || lc.contains(":r1") || lc.contains("-r1") || lc.contains("qwq");
        let is_32k = lc.contains("32k") || lc.contains("64k") || lc.contains("128k");
        let is_16k = lc.contains("16k");
        let is_14b = lc.contains("14b") || lc.contains("32b") || lc.contains("70b");
        let is_fast = lc.contains("7b") || lc.contains("8b") || lc.contains("9b") || lc.contains("mini") || lc.contains("gemma4");
        let is_gemma = lc.contains("gemma");

        if wants_coding && is_coder {
            score += 45;
            tags.push("Coding");
        }
        if wants_reasoning && is_reasoning {
            score += 48;
            tags.push("Reasoning");
        }
        if wants_reasoning && is_14b {
            score += 24;
            tags.push("14B");
        }
        if is_large_ctx {
            if is_32k {
                score += 40;
                tags.push("32k-Kontext");
            } else if is_16k {
                score += 28;
                tags.push("16k-Kontext");
            }
        } else if is_16k || is_32k {
            score += 10;
        }
        if wants_docs {
            if is_gemma {
                score += 42;
                tags.push("Sprache/Doku");
            } else if is_fast {
                score += 20;
                tags.push("Schnell");
            }
        }
        if is_quick && is_fast && !wants_reasoning {
            score += 28;
            tags.push("Schnell");
        }
        if lc.contains("qwen") {
            score += 8;
        }

        if score > best_score {
            best_score = score;
            best_model = Some(name.clone());
            best_reason = if tags.is_empty() {
                "Standard-Passung".to_string()
            } else {
                tags.join(" + ")
            };
        }
    }

    best_model.map(|m| (m, best_reason))
}

fn resolve_profile_for_roles(
    base_profile: &crate::llm::LlmProviderProfile,
    cfg: &crate::model::SingleAgentConfig,
    discovery_urls: &[String],
    available_models: &[String],
    roles: &[crate::agent::AgentRole],
    prompt: &str,
) -> (crate::llm::LlmProviderProfile, Option<String>) {
    let mut profile = base_profile.clone();
    let mut route_reason: Option<String> = None;

    if profile.kind == crate::llm::LlmProviderKind::Ollama {
        let is_auto = profile.model.trim().is_empty() || profile.model.eq_ignore_ascii_case("auto");
        if is_auto {
            if let Some((best, reason)) = select_best_model_for_task(roles, prompt, available_models) {
                profile.model = best;
                route_reason = Some(reason);
            }
        }
        let mut probe_cfg = cfg.clone();
        if !profile.model.trim().is_empty() && !profile.model.eq_ignore_ascii_case("auto") {
            probe_cfg.model = profile.model.clone();
        }
        if let Ok((base, _prov, fallback_model)) = resolve_endpoint(&probe_cfg, discovery_urls) {
            profile.base_url = base;
            if profile.model.trim().is_empty() || profile.model.eq_ignore_ascii_case("auto") {
                profile.model = fallback_model;
                route_reason.get_or_insert_with(|| "Ollama Auto-Discovery".to_string());
            }
        }
    }

    (profile, route_reason)
}

pub fn build_slash_prompt(
    m: &CodeCraftModel,
    cmd: &str,
    user_arg: &str,
) -> Result<String, &'static str> {
    let arg = user_arg.trim();
    let active_tab = if !m.welcome_active {
        m.tabs.get(m.active_tab)
    } else {
        None
    };

    let mut ctx_block = String::new();
    let mut has_file_ctx = false;
    if let Some(tab) = active_tab {
        let fname = tab
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| tab.title.clone());
        let trimmed_content = tab.content.trim();
        if !trimmed_content.is_empty() || tab.path.is_some() {
            has_file_ctx = true;
            let max_chars = 8000usize;
            let snippet: String = tab.content.chars().take(max_chars).collect();
            let trunc = if tab.content.chars().count() > max_chars {
                "\n... (gekürzt)"
            } else {
                ""
            };
            ctx_block.push_str(&format!(
                "\n\nAktive Datei: `{}`\n```\n{}{}\n```",
                fname, snippet, trunc
            ));
        }
    }
    if !m.lsp.diagnostics.is_empty() {
        ctx_block.push_str(&format!(
            "\n\nAktive LSP-Diagnosen:\n{}",
            m.lsp
                .diagnostics
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }

    if cmd == "/commit" {
        let mut git_info = String::new();
        if let Some(ws) = &m.workspace_root {
            if let Ok(out) = std::process::Command::new("git")
                .args(["status", "-s"])
                .current_dir(ws)
                .output()
            {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    git_info.push_str(&format!("\n\ngit status -s:\n```\n{}\n```", s));
                }
            }
            if let Ok(out) = std::process::Command::new("git")
                .args(["diff", "--stat"])
                .current_dir(ws)
                .output()
            {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    git_info.push_str(&format!("\n\ngit diff --stat:\n```\n{}\n```", s));
                }
            }
        }
        let extra = if arg.is_empty() {
            String::new()
        } else {
            format!("\nHinweis: {}", arg)
        };
        return Ok(format!(
            "Erstelle eine prägnante Conventional-Commit-Nachricht (Titel + max. 3 Bulletpoints) auf Basis der Änderungen.{}{}",
            extra, git_info
        ));
    }

    if !has_file_ctx && arg.is_empty() {
        return Err("Bitte Dateiname, Funktion oder Code im Eingabefeld eingeben (oder eine Datei öffnen).");
    }

    let instruction = match cmd {
        "/fix" => "Finde und behebe Fehler oder Probleme im folgenden Kontext und erkläre kurz die Ursache.",
        "/explain" => "Erkläre Aufbau, Ablauf und Besonderheiten des folgenden Codes klar und verständlich auf Deutsch.",
        "/debug" => "Analysiere die Fehlerursache Schritt für Schritt (inkl. Hypothesen & minimalem Fix).",
        "/test" => "Schlage konkrete Unit-/Integrations-Tests inklusive wichtiger Randfälle vor.",
        "/refactor" => "Vereinfache und strukturiere den Code sauberer und idiomatischer, ohne Verhalten zu brechen.",
        "/optimize" => "Analysiere Engpässe (Performance, Speicher, UI-Frame-Zeit) und schlage konkrete Optimierungen vor.",
        "/review" => "Führe ein kritisches Code-Review durch (Bugs, Sicherheit, Edge-Cases, Lesbarkeit).",
        "/doc" => "Ergänze prägnante Doc-Kommentare und eine kurze Nutzungsbeschreibung.",
        _ => "Bearbeite die folgende Anfrage präzise.",
    };

    let focus_line = if arg.is_empty() {
        String::new()
    } else {
        format!("\nFokus / Eingabe: {}", arg)
    };
    Ok(format!("{}{}{}", instruction, focus_line, ctx_block))
}

pub fn send_agent_message(m: &mut CodeCraftModel, extra_user_text: Option<String>) {
    let raw_msg = extra_user_text.unwrap_or_else(|| m.chat_input.trim().to_string());
    if raw_msg.is_empty() || m.agent_busy {
        return;
    }

    // Eingebaute Slash-Befehle direkt aus dem Chatfeld erkennen
    let mut msg = raw_msg.clone();
    if raw_msg.starts_with('/') {
        let mut parts = raw_msg.splitn(2, char::is_whitespace);
        let cmd = parts.next().unwrap_or("");
        let rest = parts.next().unwrap_or("").trim();
        match cmd {
            "/compact" => {
                let n = m.chat_history.len();
                if n > 2 {
                    m.chat_history.drain(0..n - 2);
                }
                m.chat_input.clear();
                m.status_message = "Chat-Kontext komprimiert.".into();
                return;
            }
            "/fix" | "/explain" | "/debug" | "/test" | "/refactor" | "/optimize" | "/review" | "/doc" | "/commit" => {
                match build_slash_prompt(m, cmd, rest) {
                    Ok(expanded) => msg = expanded,
                    Err(hint) => {
                        m.chat_input = format!("{} ", cmd);
                        m.focus_chat_input = true;
                        m.status_message = hint.into();
                        return;
                    }
                }
            }
            _ => {}
        }
    }

    if m.active_roles.is_empty() {
        m.active_roles.push(m.active_role);
    }
    m.active_role = m.active_roles[0];

    m.chat_history.push(ChatMessage {
        role: "Du".into(),
        text: msg,
    });
    m.chat_input.clear();
    m.agent_busy = true;
    m.workflow_stage = match m.active_role {
        crate::agent::AgentRole::Planner | crate::agent::AgentRole::Architect => 1,
        crate::agent::AgentRole::Coder | crate::agent::AgentRole::Debugger | crate::agent::AgentRole::Tester => 2,
        crate::agent::AgentRole::Reviewer | crate::agent::AgentRole::Docs => 3,
    };

    let cfg = m.agents_config.for_role(&m.active_role).clone();
    let discovery_urls = m.agents_config.discovery_urls.clone();
    let active_profile = m.llm_profiles.get(m.active_llm_profile).cloned();
    let sys_prompt = format!(
        "{}\nVerfügbare Tools: {}",
        crate::agent::combined_system_prompt(&m.active_roles),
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

    let roles_snapshot = m.active_roles.clone();
    let pipeline_mode = m.agent_pipeline_mode && roles_snapshot.len() > 1;
    let available_models = m.available_models.clone();
    let user_prompt_snapshot = m
        .chat_history
        .last()
        .map(|c| c.text.clone())
        .unwrap_or_default();

    let (tx, rx) = channel();
    m.agent_rx = Some(rx);

    thread::spawn(move || {
        let Some(base_profile) = active_profile else {
            let _ = tx.send(crate::model::AgentEvent::Error(
                "Kein LLM-Provider-Profil ausgewählt.".into(),
            ));
            return;
        };

        if !pipeline_mode {
            let (profile, reason) = resolve_profile_for_roles(
                &base_profile,
                &cfg,
                &discovery_urls,
                &available_models,
                &roles_snapshot,
                &user_prompt_snapshot,
            );
            if let Some(r) = &reason {
                let _ = tx.send(crate::model::AgentEvent::Status(format!(
                    "✦ Auto → {} ({})",
                    profile.model, r
                )));
            }
            let model_used = profile.model.clone();
            let role_label = crate::agent::combined_label(&roles_snapshot);
            match crate::llm::send_chat_request(&profile, &llm_messages) {
                Ok(raw) => {
                    let _ = tx.send(crate::model::AgentEvent::StageReply {
                        role_label,
                        model_used,
                        text: raw,
                        is_final: true,
                    });
                }
                Err(e) => {
                    let _ = tx.send(crate::model::AgentEvent::Error(e));
                }
            }
            return;
        }

        // Multi-Modell-Orchestrierung (Stufe für Stufe)
        let total = roles_snapshot.len();
        let history_tail: Vec<crate::llm::ChatMessage> =
            llm_messages.iter().skip(1).cloned().collect();
        let mut stage_outputs: Vec<(String, String)> = Vec::new();

        for (idx, &role) in roles_snapshot.iter().enumerate() {
            let is_last = idx + 1 == total;
            let mut stage_context = user_prompt_snapshot.clone();
            if !stage_outputs.is_empty() {
                stage_context.push_str("\n\nVorherige Pipeline-Ergebnisse:\n");
                for (prev_role, prev_text) in &stage_outputs {
                    stage_context.push_str(&format!("\n--- {} ---\n{}\n", prev_role, prev_text));
                }
            }

            let (profile, reason) = resolve_profile_for_roles(
                &base_profile,
                &cfg,
                &discovery_urls,
                &available_models,
                &[role],
                &stage_context,
            );
            let reason_suffix = reason
                .as_ref()
                .map(|r| format!(" · {}", r))
                .unwrap_or_default();
            if tx
                .send(crate::model::AgentEvent::Status(format!(
                    "🔗 Pipeline {}/{}: {} [{}]{}",
                    idx + 1,
                    total,
                    role.label(),
                    profile.model,
                    reason_suffix
                )))
                .is_err()
            {
                return;
            }

            let stage_sys = if is_last {
                format!(
                    "{}\nDu bist die Abschluss-Stufe ({}/{}) einer Multi-Agenten-Pipeline. Baue auf den vorherigen Ergebnissen auf und liefere das beste, überprüfte Endergebnis.\nVerfügbare Tools: {}",
                    crate::agent::combined_system_prompt(&[role]),
                    idx + 1,
                    total,
                    tool_schema_prompt()
                )
            } else {
                format!(
                    "{}\nDu bist Stufe {}/{} einer Multi-Agenten-Pipeline. Arbeite deinen Teil klar und strukturiert in Markdown für die nächste Stufe aus (ohne JSON-Tool-Aufrufe).",
                    crate::agent::combined_system_prompt(&[role]),
                    idx + 1,
                    total
                )
            };

            let mut stage_msgs = vec![crate::llm::ChatMessage {
                role: "system".into(),
                content: stage_sys,
            }];
            stage_msgs.extend(history_tail.iter().cloned());
            if !stage_outputs.is_empty() {
                let mut handoff = String::from("Bisherige Ergebnisse der vorherigen Agenten-Stufen:\n");
                for (prev_role, prev_text) in &stage_outputs {
                    handoff.push_str(&format!("\n### {}\n{}\n", prev_role, prev_text));
                }
                handoff.push_str(&format!(
                    "\nFühre jetzt deine Aufgabe als {} aus.",
                    role.label()
                ));
                stage_msgs.push(crate::llm::ChatMessage {
                    role: "user".into(),
                    content: handoff,
                });
            }

            let model_used = profile.model.clone();
            match crate::llm::send_chat_request(&profile, &stage_msgs) {
                Ok(raw) => {
                    stage_outputs.push((role.label().to_string(), raw.clone()));
                    if tx
                        .send(crate::model::AgentEvent::StageReply {
                            role_label: format!("{}/{} {}", idx + 1, total, role.label()),
                            model_used,
                            text: raw,
                            is_final: is_last,
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                Err(e) => {
                    let _ = tx.send(crate::model::AgentEvent::Error(format!(
                        "Pipeline Stufe {}/{} ({}) fehlgeschlagen: {}",
                        idx + 1,
                        total,
                        role.label(),
                        e
                    )));
                    return;
                }
            }
        }
    });
}

fn parse_agent_step(raw: &str) -> Option<AgentStep> {
    let trimmed = raw.trim();
    if let Ok(step) = serde_json::from_str::<AgentStep>(trimmed) {
        return Some(step);
    }
    if let Some(rest) = trimmed.strip_prefix("```") {
        let after_lang = rest.find('\n').map(|i| &rest[i + 1..]).unwrap_or(rest);
        if let Some(inner) = after_lang.trim().strip_suffix("```") {
            if let Ok(step) = serde_json::from_str::<AgentStep>(inner.trim()) {
                return Some(step);
            }
        }
    }
    None
}

pub fn poll_agent(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let mut disconnected = false;
    let mut events = Vec::new();
    if let Some(rx) = &m.agent_rx {
        loop {
            match rx.try_recv() {
                Ok(ev) => events.push(ev),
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

    let mut final_incoming: Option<(String, Result<String, String>)> = None;
    for ev in events {
        match ev {
            crate::model::AgentEvent::Status(s) => {
                m.status_message = s;
                ctx.request_repaint();
            }
            crate::model::AgentEvent::StageReply {
                role_label,
                model_used,
                text,
                is_final,
            } => {
                let badge = if model_used.is_empty() {
                    role_label
                } else {
                    format!("{} [{}]", role_label, model_used)
                };
                if is_final {
                    final_incoming = Some((badge, Ok(text)));
                } else {
                    m.chat_history.push(ChatMessage { role: badge, text });
                    ctx.request_repaint();
                }
            }
            crate::model::AgentEvent::Error(e) => {
                final_incoming = Some((String::new(), Err(e)));
            }
        }
    }

    if disconnected && final_incoming.is_none() {
        m.agent_busy = false;
        m.agent_rx = None;
    }

    if let Some((routed_role_label, result)) = final_incoming {
        m.agent_busy = false;
        m.agent_rx = None;
        match result {
            Ok(raw) => {
                let role_label = if routed_role_label.is_empty() {
                    crate::agent::combined_label(&m.active_roles)
                } else {
                    routed_role_label
                };
                // Prüfen, ob das Modell ein Tool-JSON geliefert hat
                if let Some(step) = parse_agent_step(&raw) {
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
            sync_terminals_to_workspace(m);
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

pub fn open_folder_path(m: &mut CodeCraftModel, folder: PathBuf) {
    m.explorer_files = WalkDir::new(&folder)
        .max_depth(3)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .take(500)
        .collect();
    m.status_message = format!("{} {}", m.strings.tr("Folder:", "Ordner:"), folder.display());
    m.workspace_root = Some(folder);
    m.show_left_sidebar = true;
    m.sidebar_mode = SidebarMode::Explorer;
}

pub fn new_file_with_dialog(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let mut dialog = rfd::FileDialog::new();
    if let Some(ws) = &m.workspace_root {
        dialog = dialog.set_directory(ws);
    }
    if let Some(dest) = dialog.save_file() {
        if !dest.exists() {
            let _ = std::fs::write(&dest, "");
        }
        execute_command(
            m,
            Command::OpenFile {
                path: dest.to_string_lossy().to_string(),
            },
            ctx,
        );
        refresh_explorer(m);
    }
}

pub fn add_folder_to_workspace(m: &mut CodeCraftModel) {
    if let Some(folder) = rfd::FileDialog::new().pick_folder() {
        if m.workspace_root.is_none() {
            open_folder_path(m, folder);
            return;
        }
        let mut added = 0usize;
        for entry in WalkDir::new(&folder)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .take(500)
        {
            let p = entry.into_path();
            if !m.explorer_files.contains(&p) {
                m.explorer_files.push(p);
                added += 1;
            }
        }
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Explorer;
        m.status_message = format!(
            "{} {} (+{})",
            m.strings.tr("Added folder:", "Ordner hinzugefügt:"),
            folder.display(),
            added
        );
    }
}

pub fn save_active_tab_as(m: &mut CodeCraftModel) {
    let idx = m.groups
        .get(m.active_group)
        .and_then(|g| g.tabs.get(g.active_tab).copied())
        .unwrap_or(m.active_tab);
    if let Some(tab) = m.tabs.get_mut(idx) {
        let mut dialog = rfd::FileDialog::new().set_file_name(&tab.title);
        if let Some(ws) = &m.workspace_root {
            dialog = dialog.set_directory(ws);
        }
        if let Some(dest) = dialog.save_file() {
            tab.title = dest
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "saved".into());
            tab.path = Some(dest);
            if tab.save().is_ok() {
                m.status_message = format!("{} {}", m.strings.tr("Saved as:", "Gespeichert unter:"), tab.title);
            }
        }
    }
}

pub fn save_all_tabs(m: &mut CodeCraftModel) {
    let mut saved = 0usize;
    for tab in &mut m.tabs {
        if tab.path.is_some() && tab.save().is_ok() {
            saved += 1;
        }
    }
    m.status_message = format!(
        "{} ({})",
        m.strings.tr("Saved all open files", "Alle offenen Dateien gespeichert"),
        saved
    );
}

pub fn revert_active_file(m: &mut CodeCraftModel) {
    let idx = m.groups
        .get(m.active_group)
        .and_then(|g| g.tabs.get(g.active_tab).copied())
        .unwrap_or(m.active_tab);
    let path_opt = m.tabs.get(idx).and_then(|t| t.path.clone());
    if let Some(path) = path_opt {
        match EditorTab::from_file(path.clone()) {
            Ok(fresh) => {
                if let Some(slot) = m.tabs.get_mut(idx) {
                    *slot = fresh;
                }
                m.status_message = format!(
                    "{} {}",
                    m.strings.tr("Reverted:", "Wiederhergestellt:"),
                    path.display()
                );
            }
            Err(e) => {
                m.status_message = format!("{} {}", m.strings.tr("Revert failed:", "Wiederherstellen fehlgeschlagen:"), e);
            }
        }
    } else {
        m.status_message = m.strings.tr("File is not saved on disk yet.", "Datei wurde noch nicht gespeichert.").to_string();
    }
}

pub fn spawn_new_window(m: &mut CodeCraftModel, profile: Option<&str>) {
    match std::env::current_exe() {
        Ok(exe) => {
            let mut cmd = std::process::Command::new(exe);
            if let Some(prof) = profile {
                cmd.env("CODECRAFT_PROFILE", prof);
            }
            match cmd.spawn() {
                Ok(_) => {
                    m.status_message = m.strings.tr("Opened new window.", "Neues Fenster geöffnet.").to_string();
                }
                Err(e) => {
                    m.status_message = format!("{} {}", m.strings.tr("Could not open window:", "Fenster konnte nicht geöffnet werden:"), e);
                }
            }
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Executable error:", "Startfehler:"), e);
        }
    }
}

pub fn save_workspace_as(m: &mut CodeCraftModel) {
    let Some(ws) = m.workspace_root.clone() else {
        m.status_message = m.strings.tr("No open workspace to save.", "Kein geöffneter Arbeitsbereich zum Speichern.").to_string();
        return;
    };
    let default_name = ws
        .file_name()
        .map(|n| format!("{}.code-workspace", n.to_string_lossy()))
        .unwrap_or_else(|| "codecraft.code-workspace".to_string());
    if let Some(dest) = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter("Workspace", &["code-workspace"])
        .save_file()
    {
        let doc = serde_json::json!({
            "folders": [{ "path": ws.to_string_lossy() }],
            "settings": { "autoSave": m.auto_save }
        });
        if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
            if std::fs::write(&dest, pretty).is_ok() {
                m.status_message = format!(
                    "{} {}",
                    m.strings.tr("Workspace saved:", "Arbeitsbereich gespeichert:"),
                    dest.display()
                );
            }
        }
    }
}

pub fn open_workspace_from_file(m: &mut CodeCraftModel) {
    if let Some(file) = rfd::FileDialog::new()
        .add_filter("Workspace", &["code-workspace", "json"])
        .pick_file()
    {
        if let Ok(raw) = std::fs::read_to_string(&file) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(path_str) = val
                    .get("folders")
                    .and_then(|f| f.as_array())
                    .and_then(|arr| arr.first())
                    .and_then(|entry| entry.get("path"))
                    .and_then(|p| p.as_str())
                {
                    let mut target = PathBuf::from(path_str);
                    if target.is_relative() {
                        if let Some(parent) = file.parent() {
                            target = parent.join(target);
                        }
                    }
                    if target.exists() {
                        open_folder_path(m, target);
                        return;
                    }
                }
            }
        }
        m.status_message = m.strings.tr("Invalid workspace file.", "Ungültige Arbeitsbereichsdatei.").to_string();
    }
}

pub fn duplicate_workspace(m: &mut CodeCraftModel) {
    match std::env::current_exe() {
        Ok(exe) => {
            let mut cmd = std::process::Command::new(exe);
            if let Some(ws) = &m.workspace_root {
                cmd.current_dir(ws);
            }
            let _ = cmd.spawn();
            m.status_message = m.strings.tr("Workspace duplicated in new window.", "Arbeitsbereich in neuem Fenster dupliziert.").to_string();
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Duplicate failed:", "Duplizieren fehlgeschlagen:"), e);
        }
    }
}

fn active_group_tab_indices(m: &CodeCraftModel) -> Option<(usize, usize)> {
    if m.tabs.is_empty() {
        return None;
    }
    if let Some(g) = m.groups.get(m.active_group) {
        if let Some(&t_idx) = g.tabs.get(g.active_tab) {
            if t_idx < m.tabs.len() {
                return Some((m.active_group, t_idx));
            }
        }
    }
    let t_idx = m.active_tab.min(m.tabs.len() - 1);
    Some((m.active_group, t_idx))
}

fn active_editor_id(m: &CodeCraftModel) -> Option<(usize, egui::Id)> {
    let (g_idx, t_idx) = active_group_tab_indices(m)?;
    Some((t_idx, egui::Id::new(("group_editor", g_idx, t_idx))))
}

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn byte_to_char_idx(s: &str, byte_idx: usize) -> usize {
    let clamped = byte_idx.min(s.len());
    s[..clamped].chars().count()
}

fn get_editor_char_range(ctx: &egui::Context, id: egui::Id, text: &str) -> (usize, usize) {
    let max_c = text.chars().count();
    if let Some(state) = egui::text_edit::TextEditState::load(ctx, id) {
        if let Some(range) = state.cursor.char_range() {
            let a = range.primary.index.min(max_c);
            let b = range.secondary.index.min(max_c);
            return if a <= b { (a, b) } else { (b, a) };
        }
    }
    (0, 0)
}

fn set_editor_char_range(ctx: &egui::Context, id: egui::Id, start_c: usize, end_c: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(start_c),
        egui::text::CCursor::new(end_c),
    )));
    state.store(ctx, id);
    ctx.memory_mut(|mem| mem.request_focus(id));
}

fn line_bounds_for_range(text: &str, start_b: usize, end_b: usize) -> (usize, usize) {
    let ls = text[..start_b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let effective_end = if end_b > start_b && text[..end_b].ends_with('\n') {
        end_b - 1
    } else {
        end_b
    };
    let le = text[effective_end..]
        .find('\n')
        .map(|rel| effective_end + rel)
        .unwrap_or(text.len());
    (ls, le)
}

fn line_comment_prefix(path: Option<&std::path::Path>) -> &'static str {
    match path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("") {
        "py" | "sh" | "bash" | "zsh" | "toml" | "yaml" | "yml" | "rb" | "pl" | "r" | "conf" | "ini" => "#",
        "sql" | "lua" | "hs" => "--",
        "html" | "xml" | "svg" | "md" => "<!--",
        _ => "//",
    }
}

fn block_comment_delims(path: Option<&std::path::Path>) -> (&'static str, &'static str) {
    match path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "xml" | "svg" | "md" => ("<!-- ", " -->"),
        "py" => ("\"\"\"", "\"\"\""),
        "lua" => ("--[[ ", " ]]"),
        _ => ("/* ", " */"),
    }
}

fn read_system_clipboard() -> Option<String> {
    let cmds: &[(&str, &[&str])] = &[
        ("wl-paste", &["-n"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["-ob"]),
    ];
    for (bin, args) in cmds {
        if let Ok(out) = std::process::Command::new(bin).args(*args).output() {
            if out.status.success() {
                if let Ok(s) = String::from_utf8(out.stdout) {
                    return Some(s);
                }
            }
        }
    }
    None
}

fn push_undo_snapshot(m: &mut CodeCraftModel, old_content: String) {
    m.undo_stack.push(old_content);
    m.redo_stack.clear();
}

pub fn edit_copy(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let copied = if sb != eb {
        text[sb..eb].to_string()
    } else {
        let (ls, le) = line_bounds_for_range(&text, sb, eb);
        let mut line = text[ls..le].to_string();
        line.push('\n');
        line
    };
    ctx.copy_text(copied);
}

pub fn edit_cut(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (del_s, del_e, copied) = if sb != eb {
        (sb, eb, old[sb..eb].to_string())
    } else {
        let (ls, le) = line_bounds_for_range(&old, sb, eb);
        let end_with_nl = if le < old.len() && old.as_bytes()[le] == b'\n' { le + 1 } else { le };
        (ls, end_with_nl, format!("{}\n", &old[ls..le]))
    };
    ctx.copy_text(copied);
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(del_s..del_e, "");
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, del_s);
    set_editor_char_range(ctx, id, new_c, new_c);
}

pub fn edit_paste(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(clip) = read_system_clipboard() else {
        m.status_message = m.strings.tr(
            "Clipboard tool not available (use Ctrl+V).",
            "Zwischenablage nicht lesbar (bitte STRG+V nutzen).",
        ).to_string();
        return;
    };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(sb..eb, &clip);
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, sb + clip.len());
    set_editor_char_range(ctx, id, new_c, new_c);
}

pub fn edit_toggle_line_comment(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let prefix = line_comment_prefix(m.tabs[t_idx].path.as_deref());
    let is_html = prefix == "<!--";
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);

    let slice = &old[ls..le];
    let lines: Vec<&str> = slice.split('\n').collect();
    let all_commented = lines.iter().all(|l| {
        let tr = l.trim_start();
        tr.is_empty() || tr.starts_with(prefix)
    });

    let updated: Vec<String> = lines
        .iter()
        .map(|l| {
            let trimmed = l.trim_start();
            if trimmed.is_empty() {
                return (*l).to_string();
            }
            let indent_len = l.len() - trimmed.len();
            let indent = &l[..indent_len];
            if all_commented {
                if is_html {
                    let body = trimmed.strip_prefix("<!--").unwrap_or(trimmed).trim();
                    let body = body.strip_suffix("-->").unwrap_or(body).trim();
                    format!("{}{}", indent, body)
                } else {
                    let rest = trimmed.strip_prefix(prefix).unwrap_or(trimmed);
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    format!("{}{}", indent, rest)
                }
            } else if is_html {
                format!("{}<!-- {} -->", indent, trimmed)
            } else {
                format!("{}{} {}", indent, prefix, trimmed)
            }
        })
        .collect();

    let replacement = updated.join("\n");
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(ls..le, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    let new_start = byte_to_char_idx(&tab.content, ls);
    let new_end = byte_to_char_idx(&tab.content, ls + replacement.len());
    set_editor_char_range(ctx, id, new_start, new_end);
}

pub fn edit_toggle_block_comment(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (open_d, close_d) = block_comment_delims(m.tabs[t_idx].path.as_deref());
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (rs, re) = if sb != eb { (sb, eb) } else { line_bounds_for_range(&old, sb, eb) };

    let target = &old[rs..re];
    let replacement = if target.starts_with(open_d.trim()) && target.ends_with(close_d.trim()) {
        let s = target.strip_prefix(open_d).or_else(|| target.strip_prefix(open_d.trim())).unwrap_or(target);
        s.strip_suffix(close_d).or_else(|| s.strip_suffix(close_d.trim())).unwrap_or(s).to_string()
    } else {
        format!("{}{}{}", open_d, target, close_d)
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(rs..re, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    let new_start = byte_to_char_idx(&tab.content, rs);
    let new_end = byte_to_char_idx(&tab.content, rs + replacement.len());
    set_editor_char_range(ctx, id, new_start, new_end);
}

pub fn edit_emmet_expand(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (_, ec) = get_editor_char_range(ctx, id, &old);
    let eb = char_to_byte_idx(&old, ec);
    let before = &old[..eb];
    let token_start = before
        .rfind(|c: char| c.is_whitespace() || c == '(' || c == '{')
        .map(|i| i + 1)
        .unwrap_or(0);
    let abbr = &before[token_start..];
    if abbr.is_empty() {
        return;
    }

    let expanded = if abbr == "!" {
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n  <title>Document</title>\n</head>\n<body>\n  \n</body>\n</html>".to_string()
    } else if let Some((parent, child_part)) = abbr.split_once('>') {
        let (child, count) = if let Some((c, n)) = child_part.split_once('*') {
            (c, n.parse::<usize>().unwrap_or(1).clamp(1, 20))
        } else {
            (child_part, 1)
        };
        let items: String = (0..count).map(|_| format!("  <{0}></{0}>\n", child)).collect();
        format!("<{0}>\n{1}</{0}>", parent, items)
    } else if let Some((tag, cls)) = abbr.split_once('.') {
        let t = if tag.is_empty() { "div" } else { tag };
        format!("<{} class=\"{}\"></{}>", t, cls.replace('.', " "), t)
    } else if let Some((tag, eid)) = abbr.split_once('#') {
        let t = if tag.is_empty() { "div" } else { tag };
        format!("<{} id=\"{}\"></{}>", t, eid, t)
    } else if abbr.chars().all(|c| c.is_ascii_alphanumeric()) {
        format!("<{0}></{0}>", abbr)
    } else {
        return;
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(token_start..eb, &expanded);
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, token_start + expanded.len());
    set_editor_char_range(ctx, id, new_c, new_c);
}

pub fn selection_select_all(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let len_c = m.tabs[t_idx].content.chars().count();
    set_editor_char_range(ctx, id, 0, len_c);
}

pub fn selection_expand(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let (ls, le) = line_bounds_for_range(&text, sb, eb);

    let (ns, ne) = if sb == eb {
        let ws = text[..sb]
            .rfind(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|i| i + 1)
            .unwrap_or(0);
        let we = text[eb..]
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|rel| eb + rel)
            .unwrap_or(text.len());
        if ws < we { (ws, we) } else { (ls, le) }
    } else if sb > ls || eb < le {
        (ls, le)
    } else {
        (0, text.len())
    };
    set_editor_char_range(ctx, id, byte_to_char_idx(&text, ns), byte_to_char_idx(&text, ne));
}

pub fn selection_shrink(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    if sc == ec {
        return;
    }
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    if sb == 0 && eb == text.len() {
        let (ls, le) = line_bounds_for_range(&text, 0, 0);
        set_editor_char_range(ctx, id, byte_to_char_idx(&text, ls), byte_to_char_idx(&text, le));
    } else {
        set_editor_char_range(ctx, id, sc, sc);
    }
}

pub fn selection_copy_line(m: &mut CodeCraftModel, ctx: &egui::Context, up: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);
    let block = old[ls..le].to_string();
    let inserted = format!("{}\n{}", block, block);

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(ls..le, &inserted);
    tab.dirty = true;
    tab.sync_rope();

    let (new_s, new_e) = if up {
        (ls, ls + block.len())
    } else {
        let off = ls + block.len() + 1;
        (off, off + block.len())
    };
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, new_s),
        byte_to_char_idx(&tab.content, new_e),
    );
}

pub fn selection_move_line(m: &mut CodeCraftModel, ctx: &egui::Context, up: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);

    let (rep_s, rep_e, replacement, new_s, new_e) = if up {
        if ls == 0 {
            return;
        }
        let prev_end = ls - 1;
        let prev_start = old[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let prev_line = &old[prev_start..prev_end];
        let cur_block = &old[ls..le];
        let rep = format!("{}\n{}", cur_block, prev_line);
        (prev_start, le, rep, prev_start, prev_start + cur_block.len())
    } else {
        if le >= old.len() {
            return;
        }
        let next_start = le + 1;
        let next_end = old[next_start..]
            .find('\n')
            .map(|r| next_start + r)
            .unwrap_or(old.len());
        let next_line = &old[next_start..next_end];
        let cur_block = &old[ls..le];
        let rep = format!("{}\n{}", next_line, cur_block);
        let ns = ls + next_line.len() + 1;
        (ls, next_end, rep, ns, ns + cur_block.len())
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(rep_s..rep_e, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, new_s),
        byte_to_char_idx(&tab.content, new_e),
    );
}

pub fn selection_duplicate(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    if sc == ec {
        selection_copy_line(m, ctx, false);
        return;
    }
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let selected = old[sb..eb].to_string();
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.insert_str(eb, &selected);
    tab.dirty = true;
    tab.sync_rope();
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, eb),
        byte_to_char_idx(&tab.content, eb + selected.len()),
    );
}

pub fn selection_jump_occurrence(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (mut sb, mut eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    if sb == eb {
        sb = text[..sb].rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|i| i + 1).unwrap_or(0);
        eb = text[eb..].find(|c: char| !c.is_alphanumeric() && c != '_').map(|r| eb + r).unwrap_or(text.len());
    }
    if sb >= eb {
        return;
    }
    let needle = &text[sb..eb];
    let found = if forward {
        text[eb..].find(needle).map(|r| eb + r).or_else(|| text[..sb].find(needle))
    } else {
        text[..sb].rfind(needle).or_else(|| text[eb..].rfind(needle).map(|r| eb + r))
    };
    if let Some(pos) = found {
        set_editor_char_range(
            ctx,
            id,
            byte_to_char_idx(&text, pos),
            byte_to_char_idx(&text, pos + needle.len()),
        );
    }
}

fn word_under_cursor(text: &str, byte_pos: usize) -> Option<String> {
    let b = byte_pos.min(text.len());
    let ws = text[..b]
        .rfind(|c: char| !c.is_alphanumeric() && c != '_')
        .map(|i| i + 1)
        .unwrap_or(0);
    let we = text[b..]
        .find(|c: char| !c.is_alphanumeric() && c != '_')
        .map(|r| b + r)
        .unwrap_or(text.len());
    if ws < we {
        Some(text[ws..we].to_string())
    } else {
        None
    }
}

pub fn jump_to_line_1based(m: &mut CodeCraftModel, ctx: &egui::Context, line_1based: usize) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let target_line = line_1based.saturating_sub(1);
    let mut byte_off = 0usize;
    for (idx, line) in text.split('\n').enumerate() {
        if idx == target_line {
            break;
        }
        byte_off += line.len() + 1;
    }
    let char_pos = byte_to_char_idx(&text, byte_off.min(text.len()));
    set_editor_char_range(ctx, id, char_pos, char_pos);
}

pub fn open_view_browser(m: &mut CodeCraftModel) {
    let active_path = active_group_tab_indices(m)
        .and_then(|(_, t_idx)| m.tabs.get(t_idx))
        .and_then(|t| t.path.clone());
    toggle_live_server(m, active_path.as_deref());
}

pub fn go_last_edit_location(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((target_tab, char_idx)) = m.last_edit_location else {
        m.status_message = m.strings.tr("No recent edit location.", "Keine letzte Bearbeitungsposition vorhanden.").to_string();
        return;
    };
    if target_tab >= m.tabs.len() {
        return;
    }
    m.active_tab = target_tab;
    m.welcome_active = false;
    let mut target_group = m.active_group;
    for (g_idx, g) in m.groups.iter_mut().enumerate() {
        if let Some(pos) = g.tabs.iter().position(|&i| i == target_tab) {
            g.active_tab = pos;
            m.active_group = g_idx;
            target_group = g_idx;
            break;
        }
    }
    let id = egui::Id::new(("group_editor", target_group, target_tab));
    let clamped = char_idx.min(m.tabs[target_tab].content.chars().count());
    set_editor_char_range(ctx, id, clamped, clamped);
}

pub fn go_to_matching_bracket(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let chars: Vec<char> = m.tabs[t_idx].content.chars().collect();
    if chars.is_empty() {
        return;
    }
    let (sc, _) = get_editor_char_range(ctx, id, &m.tabs[t_idx].content);
    let pairs = [('(', ')'), ('{', '}'), ('[', ']')];

    let check_idx = if sc < chars.len() && pairs.iter().any(|&(o, c)| chars[sc] == o || chars[sc] == c) {
        Some(sc)
    } else if sc > 0 && pairs.iter().any(|&(o, c)| chars[sc - 1] == o || chars[sc - 1] == c) {
        Some(sc - 1)
    } else {
        None
    };

    let Some(pos) = check_idx else {
        m.status_message = m.strings.tr("Place cursor next to a bracket.", "Cursor direkt neben eine Klammer setzen.").to_string();
        return;
    };

    let ch = chars[pos];
    if let Some(&(_, close)) = pairs.iter().find(|&&(o, _)| o == ch) {
        let mut depth = 0i32;
        for (i, &c) in chars.iter().enumerate().skip(pos) {
            if c == ch {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    set_editor_char_range(ctx, id, i, i + 1);
                    return;
                }
            }
        }
    } else if let Some(&(open, _)) = pairs.iter().find(|&&(_, c)| c == ch) {
        let mut depth = 0i32;
        for i in (0..=pos).rev() {
            if chars[i] == ch {
                depth += 1;
            } else if chars[i] == open {
                depth -= 1;
                if depth == 0 {
                    set_editor_char_range(ctx, id, i, i + 1);
                    return;
                }
            }
        }
    }
    m.status_message = m.strings.tr("No matching bracket found.", "Keine passende Klammer gefunden.").to_string();
}

fn find_symbol_def_byte(content: &str, sym: &str) -> Option<usize> {
    let patterns = [
        format!("fn {}(", sym),
        format!("fn {}<", sym),
        format!("struct {}", sym),
        format!("enum {}", sym),
        format!("trait {}", sym),
        format!("type {}", sym),
        format!("const {}", sym),
        format!("def {}(", sym),
        format!("class {}", sym),
        format!("function {}(", sym),
        format!("interface {}", sym),
        format!("impl {}", sym),
    ];
    for pat in &patterns {
        if let Some(pos) = content.find(pat.as_str()) {
            return Some(pos);
        }
    }
    None
}

pub fn go_to_definition(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let Some(sym) = word_under_cursor(&text, sb) else {
        m.status_message = m.strings.tr("No symbol under cursor.", "Kein Symbol unter dem Cursor.").to_string();
        return;
    };

    if let Some(def_b) = find_symbol_def_byte(&text, &sym) {
        let c = byte_to_char_idx(&text, def_b);
        set_editor_char_range(ctx, id, c, c);
        m.status_message = format!("{} {}", m.strings.tr("Definition found:", "Definition gefunden:"), sym);
        return;
    }

    let files = m.explorer_files.clone();
    for path in files {
        if let Ok(content) = std::fs::read_to_string(&path) {
            if let Some(def_b) = find_symbol_def_byte(&content, &sym) {
                let line_1 = content[..def_b].matches('\n').count() + 1;
                execute_command(
                    m,
                    Command::OpenFile {
                        path: path.to_string_lossy().to_string(),
                    },
                    ctx,
                );
                jump_to_line_1based(m, ctx, line_1);
                m.status_message = format!(
                    "{} {}:{}",
                    m.strings.tr("Definition:", "Definition:"),
                    path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    line_1
                );
                return;
            }
        }
    }
    m.status_message = format!("{} {}", m.strings.tr("Definition not found:", "Definition nicht gefunden:"), sym);
}

pub fn go_to_references(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let Some(sym) = word_under_cursor(&text, sb) else {
        m.status_message = m.strings.tr("No symbol under cursor.", "Kein Symbol unter dem Cursor.").to_string();
        return;
    };
    let in_file = text.matches(&sym).count();
    selection_jump_occurrence(m, ctx, true);
    m.status_message = format!(
        "{} '{}' ({} {})",
        m.strings.tr("References for", "Verweise für"),
        sym,
        in_file,
        m.strings.tr("in current file", "in aktueller Datei")
    );
}

pub fn go_to_problem(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Problems;
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let cur_line = text[..sb].matches('\n').count() + 1;

    let mut marker_lines: Vec<usize> = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if line.contains("TODO") || line.contains("FIXME") || line.contains("ERROR") || line.contains("todo!(") || line.contains("unimplemented!(") {
            marker_lines.push(idx + 1);
        }
    }
    if marker_lines.is_empty() {
        return;
    }
    let next_line = if forward {
        marker_lines.iter().copied().find(|&l| l > cur_line).unwrap_or(marker_lines[0])
    } else {
        marker_lines.iter().copied().rev().find(|&l| l < cur_line).unwrap_or(*marker_lines.last().unwrap())
    };
    jump_to_line_1based(m, ctx, next_line);
}

pub fn go_to_git_change(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(path) = m.tabs[t_idx].path.clone() else {
        m.status_message = m.strings.tr("File is not saved in a Git repository.", "Datei ist nicht in einem Git-Repository gespeichert.").to_string();
        return;
    };
    let workdir = m.workspace_root.clone().or_else(|| path.parent().map(|p| p.to_path_buf()));
    let Some(wd) = workdir else { return };

    let out = std::process::Command::new("git")
        .current_dir(wd)
        .args(["diff", "-U0", "--"])
        .arg(&path)
        .output();
    let Ok(out) = out else { return };
    let diff_txt = String::from_utf8_lossy(&out.stdout);

    let mut hunk_lines: Vec<usize> = Vec::new();
    for line in diff_txt.lines() {
        if line.starts_with("@@ ") {
            if let Some(plus_pos) = line.find('+') {
                let rest = &line[plus_pos + 1..];
                let num_str: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(n) = num_str.parse::<usize>() {
                    hunk_lines.push(n.max(1));
                }
            }
        }
    }
    if hunk_lines.is_empty() {
        m.status_message = m.strings.tr("No uncommitted Git changes in this file.", "Keine ungesicherten Git-Änderungen in dieser Datei.").to_string();
        return;
    }

    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let cur_line = text[..sb].matches('\n').count() + 1;

    let target = if forward {
        hunk_lines.iter().copied().find(|&l| l > cur_line).unwrap_or(hunk_lines[0])
    } else {
        hunk_lines.iter().copied().rev().find(|&l| l < cur_line).unwrap_or(*hunk_lines.last().unwrap())
    };
    jump_to_line_1based(m, ctx, target);
    m.status_message = format!("{} {}", m.strings.tr("Git change at line", "Git-Änderung in Zeile"), target);
}

fn ensure_terminal_ready(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    let ws = m.workspace_root.clone();
    m.active_pty_mut().start(ws.as_deref());
}

fn send_to_terminal(m: &mut CodeCraftModel, cmd: &str) {
    ensure_terminal_ready(m);
    m.active_pty_mut().send_line(cmd);
    m.terminal_lines.push(format!("$ {}", cmd));
}

pub fn terminal_new(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    let idx = m.add_terminal_session();
    m.status_message = format!(
        "{} {}",
        m.strings.tr("New terminal:", "Neues Terminal:"),
        m.terminals[idx].title
    );
}

pub fn terminal_split(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    m.split_active_terminal();
    m.status_message = if m.split_terminal.is_some() {
        m.strings.tr("Terminal split enabled.", "Terminal geteilt.").to_string()
    } else {
        m.strings.tr("Terminal split closed.", "Terminal-Teilung beendet.").to_string()
    };
}

pub fn terminal_run_build_task(m: &mut CodeCraftModel) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cmd = if ws.join("Cargo.toml").exists() {
        "cargo build"
    } else if ws.join("package.json").exists() {
        "npm run build"
    } else if ws.join("Makefile").exists() {
        "make"
    } else if ws.join("pyproject.toml").exists() {
        "python3 -m build"
    } else {
        "echo 'No standard build file found (Cargo.toml, package.json, Makefile)'"
    };
    send_to_terminal(m, cmd);
    m.status_message = format!("{} {}", m.strings.tr("Build task:", "Buildaufgabe:"), cmd);
}

pub fn terminal_run_task(m: &mut CodeCraftModel) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let cmd = if ws.join("Cargo.toml").exists() {
        "cargo check"
    } else if ws.join("package.json").exists() {
        "npm test"
    } else if ws.join("pytest.ini").exists() || ws.join("pyproject.toml").exists() {
        "pytest"
    } else {
        "ls -la"
    };
    send_to_terminal(m, cmd);
    m.status_message = format!("{} {}", m.strings.tr("Task:", "Aufgabe:"), cmd);
}

pub fn terminal_run_active_file(m: &mut CodeCraftModel) {
    let active_path = active_group_tab_indices(m)
        .and_then(|(_, t_idx)| m.tabs.get(t_idx))
        .and_then(|t| t.path.clone());
    let Some(path) = active_path else {
        m.status_message = m.strings.tr("Save the active file before running.", "Aktive Datei vor dem Ausführen speichern.").to_string();
        return;
    };
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let p_str = path.display().to_string();
    let cmd = match ext {
        "rs" => "cargo run".to_string(),
        "py" => format!("python3 \"{}\"", p_str),
        "js" => format!("node \"{}\"", p_str),
        "ts" => format!("npx ts-node \"{}\"", p_str),
        "sh" => format!("bash \"{}\"", p_str),
        "go" => format!("go run \"{}\"", p_str),
        "c" => format!("cc \"{}\" -o /tmp/codecraft_run && /tmp/codecraft_run", p_str),
        "cpp" | "cc" => format!("c++ \"{}\" -o /tmp/codecraft_run && /tmp/codecraft_run", p_str),
        _ => format!("echo 'No runner configured for .{}'", ext),
    };
    send_to_terminal(m, &cmd);
    m.status_message = format!("{} {}", m.strings.tr("Running:", "Ausführen:"), path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
}

pub fn terminal_run_selected_text(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let snippet = if sb != eb {
        text[sb..eb].trim().to_string()
    } else {
        let (ls, le) = line_bounds_for_range(&text, sb, eb);
        text[ls..le].trim().to_string()
    };
    if snippet.is_empty() {
        m.status_message = m.strings.tr("No text selected to run.", "Kein Text zum Ausführen markiert.").to_string();
        return;
    }
    send_to_terminal(m, &snippet);
}

pub fn terminal_open_or_create_tasks_json(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let vscode_dir = ws.join(".vscode");
    let tasks_file = vscode_dir.join("tasks.json");
    if !tasks_file.exists() {
        let _ = std::fs::create_dir_all(&vscode_dir);
        let template = r#"{
  "version": "2.0.0",
  "tasks": [
    {
      "label": "build",
      "type": "shell",
      "command": "cargo build",
      "group": {
        "kind": "build",
        "isDefault": true
      }
    }
  ]
}
"#;
        let _ = std::fs::write(&tasks_file, template);
        refresh_explorer(m);
    }
    execute_command(
        m,
        Command::OpenFile {
            path: tasks_file.to_string_lossy().to_string(),
        },
        ctx,
    );
}

pub fn run_open_or_create_launch_json(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let vscode_dir = ws.join(".vscode");
    let launch_file = vscode_dir.join("launch.json");
    if !launch_file.exists() {
        let _ = std::fs::create_dir_all(&vscode_dir);
        let template = r#"{
  "version": "0.2.0",
  "configurations": [
    {
      "name": "CodeCraft Run",
      "type": "lldb",
      "request": "launch",
      "program": "${workspaceFolder}/target/debug/app",
      "args": [],
      "cwd": "${workspaceFolder}"
    }
  ]
}
"#;
        let _ = std::fs::write(&launch_file, template);
        refresh_explorer(m);
    }
    execute_command(
        m,
        Command::OpenFile {
            path: launch_file.to_string_lossy().to_string(),
        },
        ctx,
    );
}

pub fn run_start_debugging(m: &mut CodeCraftModel) {
    m.show_left_sidebar = true;
    m.sidebar_mode = SidebarMode::Debug;
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();
    terminal_run_active_file(m);
    m.status_message = format!(
        "{} ({} {})",
        m.strings.tr("Run started", "Ausführung gestartet"),
        bp_count,
        m.strings.tr("breakpoints", "Haltepunkte")
    );
}

pub fn debug_toggle_breakpoint_at_cursor(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(path) = m.tabs[t_idx].path.clone() else {
        m.status_message = m.strings.tr("Save file to set breakpoints.", "Datei speichern, um Haltepunkte zu setzen.").to_string();
        return;
    };
    let text = m.tabs[t_idx].content.clone();
    let (sc, _) = get_editor_char_range(ctx, id, &text);
    let sb = char_to_byte_idx(&text, sc);
    let line_1 = text[..sb].matches('\n').count() + 1;
    m.debug.toggle_breakpoint(&path, line_1);
    let active = m.debug.has_breakpoint(&path, line_1);
    m.status_message = if active {
        format!("{} {}", m.strings.tr("Breakpoint set at line", "Haltepunkt gesetzt in Zeile"), line_1)
    } else {
        format!("{} {}", m.strings.tr("Breakpoint removed at line", "Haltepunkt entfernt in Zeile"), line_1)
    };
}

pub fn debug_disable_all_breakpoints(m: &mut CodeCraftModel) {
    if m.debug.breakpoints.is_empty() {
        return;
    }
    for (p, lines) in m.debug.breakpoints.drain() {
        m.disabled_breakpoints.entry(p).or_default().extend(lines);
    }
    m.status_message = m.strings.tr("All breakpoints disabled.", "Alle Haltepunkte deaktiviert.").to_string();
}

pub fn debug_enable_all_breakpoints(m: &mut CodeCraftModel) {
    if m.disabled_breakpoints.is_empty() {
        return;
    }
    for (p, lines) in m.disabled_breakpoints.drain() {
        m.debug.breakpoints.entry(p).or_default().extend(lines);
    }
    m.status_message = m.strings.tr("All breakpoints enabled.", "Alle Haltepunkte aktiviert.").to_string();
}

pub fn debug_remove_all_breakpoints(m: &mut CodeCraftModel) {
    m.debug.breakpoints.clear();
    m.disabled_breakpoints.clear();
    m.status_message = m.strings.tr("All breakpoints removed.", "Alle Haltepunkte entfernt.").to_string();
}

pub fn open_url_in_browser(m: &mut CodeCraftModel, url: &str) {
    #[cfg(target_os = "macos")]
    let launcher = "open";
    #[cfg(target_os = "windows")]
    let launcher = "cmd";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let launcher = "xdg-open";

    let mut cmd = std::process::Command::new(launcher);
    #[cfg(target_os = "windows")]
    cmd.args(["/C", "start", "", url]);
    #[cfg(not(target_os = "windows"))]
    cmd.arg(url);

    match cmd.spawn() {
        Ok(_) => {
            m.status_message = format!("{} {}", m.strings.tr("Opened:", "Geöffnet:"), url);
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Browser error:", "Browser-Fehler:"), e);
        }
    }
}

fn open_help_tab(m: &mut CodeCraftModel, title: &str, content: String) {
    if let Some(existing_idx) = m.tabs.iter().position(|t| t.path.is_none() && t.title == title) {
        m.tabs[existing_idx].content = content;
        m.tabs[existing_idx].dirty = false;
        m.tabs[existing_idx].sync_rope();
        m.active_tab = existing_idx;
        m.welcome_active = false;
        if let Some(g) = m.groups.get_mut(m.active_group) {
            if let Some(pos) = g.tabs.iter().position(|&i| i == existing_idx) {
                g.active_tab = pos;
            } else {
                g.tabs.push(existing_idx);
                g.active_tab = g.tabs.len() - 1;
            }
        }
        return;
    }

    let mut tab = EditorTab::new_untitled(0);
    tab.title = title.to_string();
    tab.content = content;
    tab.dirty = false;
    tab.sync_rope();
    m.tabs.push(tab);
    let idx = m.tabs.len() - 1;
    m.active_tab = idx;
    m.welcome_active = false;
    if let Some(g) = m.groups.get_mut(m.active_group) {
        g.tabs.push(idx);
        g.active_tab = g.tabs.len() - 1;
    }
}

pub fn help_open_playground(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Editor Playground.rs", "Editor-Playground.rs");
    let body = m.strings.tr(
        "// CodeCraft Interactive Editor Playground\n// Try out your shortcuts and menu actions here:\n//  - Alt+Z: Toggle Word Wrap\n//  - F9: Toggle Breakpoint on current line\n//  - Edit -> Toggle Line/Block Comment\n//  - Selection -> Move/Copy Line Up/Down\n//  - Type `div.card` or `ul>li*3` and trigger Emmet: Expand Abbreviation\n\nfn greet(name: &str) -> String {\n    format!(\"Hello, {}! Welcome to CodeCraft.\", name)\n}\n\nfn main() {\n    let msg = greet(\"Developer\");\n    println!(\"{}\", msg);\n}\n",
        "// CodeCraft Interaktiver Editor-Playground\n// Probiere hier direkt Shortcuts und Menü-Aktionen aus:\n//  - Alt+Z: Zeilenumbruch umschalten\n//  - F9: Haltepunkt an aktueller Zeile umschalten\n//  - Bearbeiten -> Zeilen-/Blockkommentar umschalten\n//  - Auswahl -> Zeile nach oben/unten verschieben & kopieren\n//  - Tippe `div.card` oder `ul>li*3` und starte Emmet: Abkürzung erweitern\n\nfn begruessung(name: &str) -> String {\n    format!(\"Hallo, {}! Willkommen in CodeCraft.\", name)\n}\n\nfn main() {\n    let text = begruessung(\"Entwickler\");\n    println!(\"{}\", text);\n}\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_shortcuts_ref(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Keyboard Shortcuts.md", "Tastenkombinationen.md");
    let body = m.strings.tr(
        "# CodeCraft Keyboard Shortcuts\n\n## File\n- Ctrl+N — New Text File\n- Ctrl+O — Open File\n- Ctrl+K Ctrl+O — Open Folder\n- Ctrl+S — Save\n- Ctrl+Shift+S — Save As\n- Ctrl+W — Close Editor\n- Ctrl+Q — Exit\n\n## Edit & Selection\n- Ctrl+Z / Ctrl+Y — Undo / Redo\n- Ctrl+X / Ctrl+C / Ctrl+V — Cut / Copy / Paste\n- Ctrl+F / Ctrl+H — Find / Replace\n- Ctrl+Shift+F — Find in Files\n- Ctrl+A — Select All\n- Ctrl+D — Jump to Next Occurrence\n\n## View & Go\n- Ctrl+Shift+P — Command Palette\n- Ctrl+B — Toggle Primary Side Bar\n- Ctrl+J — Toggle Bottom Panel\n- Ctrl+Alt+I — Toggle Agent Chat\n- Alt+Z — Toggle Word Wrap\n- Ctrl+P — Go to File\n- Ctrl+G — Go to Line/Column\n- F12 — Go to Definition\n- F8 / Shift+F8 — Next / Previous Problem\n- Alt+F3 — Next Git Change\n\n## Run & Terminal\n- F5 — Start Debugging / Run\n- Ctrl+F5 — Run Active File\n- F9 — Toggle Breakpoint\n- Ctrl+Shift+B — Run Build Task\n",
        "# CodeCraft Tastenkombinationen\n\n## Datei\n- STRG+N — Neue Textdatei\n- STRG+O — Datei öffnen\n- STRG+K STRG+O — Ordner öffnen\n- STRG+S — Speichern\n- STRG+UMSCHALT+S — Speichern unter\n- STRG+W — Editor schließen\n- STRG+Q — Beenden\n\n## Bearbeiten & Auswahl\n- STRG+Z / STRG+Y — Rückgängig / Wiederholen\n- STRG+X / STRG+C / STRG+V — Ausschneiden / Kopieren / Einfügen\n- STRG+F / STRG+H — Suchen / Ersetzen\n- STRG+UMSCHALT+F — In Dateien suchen\n- STRG+A — Alles auswählen\n- STRG+D — Nächstes Vorkommen anspringen\n\n## Anzeigen & Gehe zu\n- STRG+UMSCHALT+P — Befehlspalette\n- STRG+B — Primäre Seitenleiste umschalten\n- STRG+J — Unteres Panel umschalten\n- STRG+ALT+I — Agent-Chat umschalten\n- ALT+Z — Zeilenumbruch umschalten\n- STRG+P — Gehe zu Datei\n- STRG+G — Gehe zu Zeile/Spalte\n- F12 — Gehe zu Definition\n- F8 / UMSCHALT+F8 — Nächstes / Vorheriges Problem\n- ALT+F3 — Nächste Git-Änderung\n\n## Ausführen & Terminal\n- F5 — Debugging / Ausführen starten\n- STRG+F5 — Aktive Datei ausführen\n- F9 — Haltepunkt umschalten\n- STRG+UMSCHALT+B — Buildaufgabe ausführen\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_release_notes(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Release Notes.md", "Versionshinweise.md");
    let body = m.strings.tr(
        "# CodeCraft v0.1.0 — Release Notes\n\n- Pure Rust / egui native IDE (no Electron, local-first)\n- Bilingual UI (English / German) with live language switching\n- Full VS Code-style menu bar with cascading submenus & hover switching\n- Split editor groups, syntax highlighting (syntect) & Word Wrap\n- Interactive gutter with breakpoints, Git diff markers & diagnostics\n- Integrated PTY terminal with build task & active file runner\n- Built-in AI Agent window with Ask / Smart / Auto modes & Ollama support\n",
        "# CodeCraft v0.1.0 — Versionshinweise\n\n- Native Rust-/egui-IDE (ohne Electron, Local-First)\n- Zweisprachige Oberfläche (Deutsch / Englisch) ohne Neustart umschaltbar\n- Vollständige Menüleiste im VS-Code-Design mit kaskadierenden Untermenüs & Hover-Wechsel\n- Geteilte Editor-Gruppen, Syntax-Highlighting (syntect) & Zeilenumbruch\n- Interaktiver Gutter mit Haltepunkten, Git-Diff-Markierungen & Diagnosen\n- Integriertes PTY-Terminal mit Build- & Datei-Ausführung\n- Eingebautes KI-Agent-Fenster mit Ask / Smart / Auto Modi & Ollama-Unterstützung\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_tips(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Tips and Tricks.md", "Tipps und Tricks.md");
    let body = m.strings.tr(
        "# CodeCraft Tips & Tricks\n\n1. **Quick File Switch:** Press Ctrl+P or click the top search bar to jump to any workspace file.\n2. **Word Wrap:** Press Alt+Z anytime to wrap long lines.\n3. **Run Active File:** Use Terminal -> Run Active File (or Ctrl+F5) to run Rust, Python, JS, Go, C/C++ or Shell files directly in the integrated PTY.\n4. **Smart Comments:** Edit -> Toggle Line Comment automatically picks `//`, `#`, `--` or `<!-- -->` based on the file extension.\n5. **Local AI Agents:** Switch between Ask, Smart and Auto modes in the right Agent panel.\n",
        "# CodeCraft Tipps & Tricks\n\n1. **Schnell zwischen Dateien wechseln:** Drücke STRG+P oder klicke oben auf die Suchleiste.\n2. **Zeilenumbruch:** Mit ALT+Z schaltest du jederzeit den Zeilenumbruch um.\n3. **Aktive Datei ausführen:** Über Terminal -> Aktive Datei ausführen (oder STRG+F5) laufen Rust-, Python-, JS-, Go-, C/C++- und Shell-Dateien direkt im PTY-Terminal.\n4. **Intelligente Kommentare:** Zeilenkommentar umschalten wählt automatisch `//`, `#`, `--` oder `<!-- -->` passend zur Dateiendung.\n5. **Lokale KI-Agenten:** Im rechten Agent-Panel kannst du jederzeit zwischen Ask, Smart und Auto wechseln.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_accessibility(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Accessibility.md", "Barrierefreiheit.md");
    let body = m.strings.tr(
        "# Accessibility in CodeCraft\n\n- **High-Contrast Dark Theme:** Clear contrast ratios across menus, tabs, gutter and editor.\n- **Keyboard Navigation:** Full shortcut support for File, Edit, View, Go, Run and Terminal.\n- **Scalable UI Font:** Native system NotoSans (13px) & DejaVuSansMono (13.5px) rendering.\n- **Word Wrap (Alt+Z):** Prevents horizontal scrolling for long lines.\n",
        "# Barrierefreiheit in CodeCraft\n\n- **Kontrastreiches Dark-Theme:** Klare Lesbarkeit in Menüs, Tabs, Gutter und Editor.\n- **Tastatursteuerung:** Umfangreiche Shortcuts für Datei, Bearbeiten, Anzeigen, Gehe zu, Ausführen und Terminal.\n- **Klare Systemschriften:** Native Darstellung mit NotoSans (13 px) & DejaVuSansMono (13,5 px).\n- **Zeilenumbruch (ALT+Z):** Vermeidet horizontales Scrollen bei langen Zeilen.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_license(m: &mut CodeCraftModel) {
    let title = m.strings.tr("LICENSE.txt", "LIZENZ.txt");
    let body = "CodeCraft — Dual-Licensed under MIT OR Apache-2.0\nCopyright (c) René Wallburg (MrSyreal)\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, subject to the MIT or Apache-2.0 license terms.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND.\n\nRepository: https://github.com/MrSyreal/CodeCraft\n";
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_privacy(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Privacy Statement.md", "Datenschutz.md");
    let body = m.strings.tr(
        "# CodeCraft Privacy Statement\n\n- **Local-First & Zero Telemetry:** CodeCraft does not collect, track or transmit usage telemetry.\n- **Local Config:** Settings and provider presets are stored locally under `~/.config/codecraft/`.\n- **Optional Cloud AI:** Network requests are only made when you explicitly query an external AI provider or search Open VSX.\n",
        "# CodeCraft Datenschutzbestimmungen\n\n- **Local-First & Keine Telemetrie:** CodeCraft erfasst und versendet keinerlei Nutzungs- oder Telemetriedaten.\n- **Lokale Konfiguration:** Einstellungen und Provider-Presets liegen ausschließlich lokal unter `~/.config/codecraft/`.\n- **Optionale Cloud-KI:** Netzwerkverbindungen erfolgen nur dann, wenn du explizit einen externen KI-Anbieter nutzt oder Open VSX durchsuchst.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_process_explorer(m: &mut CodeCraftModel) {
    let pid = std::process::id();
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let mut rss = String::from("n/a");
    let mut threads = String::from("n/a");
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(v) = line.strip_prefix("VmRSS:") {
                rss = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Threads:") {
                threads = v.trim().to_string();
            }
        }
    }
    let ws = m
        .workspace_root
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "-".to_string());
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();

    let report = format!(
        "=== CodeCraft Process Explorer ===\n\nPID:              {}\nExecutable:       {}\nMemory (VmRSS):   {}\nThreads:          {}\nWorkspace:        {}\nOpen Tabs:        {}\nEditor Groups:    {}\nBreakpoints:      {}\nAuto Save:        {}\nWord Wrap:        {}\n",
        pid, exe, rss, threads, ws, m.tabs.len(), m.groups.len(), bp_count, m.auto_save, m.word_wrap
    );
    open_help_tab(m, m.strings.tr("Process Explorer.txt", "Prozess-Explorer.txt"), report);
}

#[allow(unused_variables)]
pub fn is_devtools_enabled(ctx: &egui::Context) -> bool {
    #[cfg(debug_assertions)]
    {
        ctx.style().debug.debug_on_hover
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[allow(unused_variables)]
pub fn help_toggle_devtools(m: &mut CodeCraftModel, ctx: &egui::Context) {
    #[cfg(debug_assertions)]
    {
        let next = !ctx.style().debug.debug_on_hover;
        ctx.style_mut(|s| s.debug.debug_on_hover = next);
        m.status_message = if next {
            m.strings.tr("Developer Tools (egui inspector) enabled.", "Entwicklungstools (egui-Inspektor) aktiviert.").to_string()
        } else {
            m.strings.tr("Developer Tools disabled.", "Entwicklungstools deaktiviert.").to_string()
        };
    }
    #[cfg(not(debug_assertions))]
    {
        help_open_process_explorer(m);
        m.status_message = m.strings.tr(
            "egui Inspector is only available in debug builds (cargo run); opened Process Explorer instead.",
            "Der egui-Inspektor ist nur im Debug-Build (cargo run) aktiv; Prozess-Explorer wurde geöffnet.",
        ).to_string();
    }
}

pub fn open_file_at_line(
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    path: &std::path::Path,
    line_1based: Option<usize>,
) {
    execute_command(
        m,
        Command::OpenFile {
            path: path.to_string_lossy().to_string(),
        },
        ctx,
    );
    if let Some(ln) = line_1based {
        jump_to_line_1based(m, ctx, ln);
    }
    m.status_message = match line_1based {
        Some(ln) => format!(
            "{} {}:{}",
            m.strings.tr("Opened:", "Geöffnet:"),
            path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            ln
        ),
        None => format!(
            "{} {}",
            m.strings.tr("Opened:", "Geöffnet:"),
            path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
        ),
    };
}

pub fn sync_terminals_to_workspace(m: &mut CodeCraftModel) {
    let Some(ws) = m.workspace_root.clone() else { return };
    let escaped = ws.display().to_string().replace('"', "\\\"");
    let cmd = format!("cd \"{}\"", escaped);
    for sess in &mut m.terminals {
        if sess.pty.running {
            sess.pty.send_line(&cmd);
        }
    }
}

pub fn terminal_run_selection(m: &mut CodeCraftModel, ctx: &egui::Context) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    if let Some(sel) = m.active_pty_mut().selected_text() {
        m.last_terminal_command = sel.clone();
        m.active_pty_mut().send_bytes(sel.as_bytes());
        m.active_pty_mut().send_bytes(b"\r");
        return;
    }
    let first_line = m
        .tabs
        .get(m.active_tab)
        .and_then(|tab| tab.content.lines().map(str::trim).find(|l| !l.is_empty()))
        .map(str::to_string);
    if let Some(line) = first_line {
        m.last_terminal_command = line.clone();
        m.active_pty_mut().send_line(&line);
        return;
    }
    let _ = ctx;
    m.status_message = m.strings.tr("No selected text to run.", "Kein ausgewählter Text zum Ausführen.").to_string();
}

pub fn terminal_cd_workspace(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    sync_terminals_to_workspace(m);
}

pub fn terminal_run_last_command(m: &mut CodeCraftModel) {
    m.show_bottom_panel = true;
    m.bottom_tab = crate::model::BottomTab::Terminal;
    if m.last_terminal_command.is_empty() {
        m.active_pty_mut().send_bytes(b"\x12");
    } else {
        let cmd = m.last_terminal_command.clone();
        m.active_pty_mut().send_line(&cmd);
    }
}

pub fn terminal_open_new_window(m: &mut CodeCraftModel) {
    let cwd = m.workspace_root.clone();
    let exe = std::env::current_exe().unwrap_or_else(|_| "codecraft".into());
    let mut cmd = std::process::Command::new(exe);
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    let _ = cmd.spawn();
}
