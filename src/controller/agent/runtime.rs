use crate::agent::{execute_tool, AgentStep};
use crate::model::{ChatMessage, CodeCraftModel, PendingAction, SidebarMode};
use eframe::egui;
use std::path::PathBuf;

use crate::controller::*;

use super::*;

pub fn parse_agent_step(raw: &str) -> Option<AgentStep> {
    let trimmed = raw.trim();
    if let Ok(step) = serde_json::from_str::<AgentStep>(trimmed) {
        return Some(step);
    }
    for (idx, _) in trimmed.match_indices('{') {
        let mut stream =
            serde_json::Deserializer::from_str(&trimmed[idx..]).into_iter::<AgentStep>();
        if let Some(Ok(step)) = stream.next() {
            return Some(step);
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
            crate::model::AgentEvent::TokenDelta {
                role_label,
                model_used,
                chunk,
            } => {
                let badge = if model_used.is_empty() {
                    role_label
                } else {
                    format!("{} [{}]", role_label, model_used)
                };
                let stream_role = format!("{} ▍", badge);
                if let Some(last) = m.chat_history.last_mut() {
                    if last.role == stream_role {
                        last.text.push_str(&chunk);
                    } else {
                        m.chat_history.push(ChatMessage {
                            role: stream_role,
                            text: chunk,
                        });
                    }
                } else {
                    m.chat_history.push(ChatMessage {
                        role: stream_role,
                        text: chunk,
                    });
                }
                ctx.request_repaint();
            }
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
                if m.chat_history
                    .last()
                    .map(|msg| msg.role.ends_with(" ▍"))
                    .unwrap_or(false)
                {
                    m.chat_history.pop();
                }
                if is_final {
                    final_incoming = Some((badge, Ok(text)));
                } else {
                    m.chat_history.push(ChatMessage { role: badge, text });
                    ctx.request_repaint();
                }
            }
            crate::model::AgentEvent::Error(e) => {
                if m.chat_history
                    .last()
                    .map(|msg| msg.role.ends_with(" ▍"))
                    .unwrap_or(false)
                {
                    m.chat_history.pop();
                }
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
                        ) || (action.tool == "fetch_docs" && m.web_docs_enabled);
                        let auto_ok = if !readonly && m.web_tainted_session {
                            false
                        } else {
                            m.auto_pilot
                                || (readonly
                                    && m.agents_config
                                        .for_role(&m.active_role)
                                        .auto_approve_readonly)
                        };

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
                        crate::chat_sessions::persist_active_session(m);
                    }
                } else {
                    let looks_like_broken_tool =
                        raw.contains("\"action\"") && raw.contains("\"tool\"");
                    m.chat_history.push(ChatMessage {
                        role: role_label,
                        text: raw,
                    });
                    crate::chat_sessions::persist_active_session(m);
                    if looks_like_broken_tool {
                        let warn = "⚠ Ungültiges Tool-JSON in der Modellantwort erkannt (z. B. fehlendes Escape-Zeichen). Es wurde nichts ausgeführt und kein Bestätigen-Button erzeugt — bitte erneut versuchen oder `edit_file` für kleinere Ausschnitte nutzen.";
                        m.chat_history.push(ChatMessage {
                            role: "System".into(),
                            text: warn.into(),
                        });
                        m.status_message = warn.into();
                    }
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
        "write_file" => {
            let rel = call.args["path"].as_str().unwrap_or("");
            let content = call.args["content"].as_str().unwrap_or("");
            if rel.is_empty() {
                "FEHLER: Parameter 'path' fehlt.".to_string()
            } else {
                let target = ws.join(rel);
                let mut cs = crate::diff::ChangeSet::new(format!("Agent: {}", rel));
                cs.add_file_change(target.clone(), content.to_string(), None);
                let (_, added, removed) = cs.stats();
                match cs.apply_all() {
                    Ok(_) => {
                        for tab in &mut m.tabs {
                            if tab.path.as_deref() == Some(target.as_path()) {
                                tab.content = content.to_string();
                                tab.dirty = false;
                            }
                        }
                        m.last_agent_changeset = Some(cs);
                        refresh_explorer(m);
                        format!(
                            "Datei via ChangeSet geschrieben: {} (+{} / -{} Zeilen; Rollback verfügbar)",
                            rel, added, removed
                        )
                    }
                    Err(e) => format!("FEHLER beim Schreiben von {}: {}", rel, e),
                }
            }
        }
        "edit_file" => {
            let rel = call.args["path"].as_str().unwrap_or("");
            let old_text = call.args["old_text"].as_str().unwrap_or("");
            let new_text = call.args["new_text"].as_str().unwrap_or("");
            if rel.is_empty() || old_text.is_empty() {
                "FEHLER: Parameter 'path' und 'old_text' sind erforderlich.".to_string()
            } else {
                match crate::agent::resolve_workspace_path(&ws, rel) {
                    Err(e) => format!("FEHLER: {}", e),
                    Ok(target) => match std::fs::read_to_string(&target) {
                        Err(e) => format!("FEHLER beim Lesen von {}: {}", rel, e),
                        Ok(orig) => match crate::agent::apply_unique_edit(&orig, old_text, new_text, rel) {
                            Err(e) => format!("FEHLER: {}", e),
                            Ok((updated, fuzzy_ws)) => {
                                let mut cs =
                                    crate::diff::ChangeSet::new(format!("Agent edit: {}", rel));
                                cs.add_file_change(target.clone(), updated.clone(), None);
                                let (_, added, removed) = cs.stats();
                                match cs.apply_all() {
                                    Ok(_) => {
                                        for tab in &mut m.tabs {
                                            if tab.path.as_deref() == Some(target.as_path()) {
                                                tab.content = updated.clone();
                                                tab.dirty = false;
                                            }
                                        }
                                        m.last_agent_changeset = Some(cs);
                                        refresh_explorer(m);
                                        let note = if fuzzy_ws { " [Whitespace-Fallback]" } else { "" };
                                        format!(
                                            "Datei via ChangeSet gezielt bearbeitet{}: {} (+{} / -{} Zeilen; Rollback verfügbar)",
                                            note, rel, added, removed
                                        )
                                    }
                                    Err(e) => format!("FEHLER beim Schreiben von {}: {}", rel, e),
                                }
                            }
                        },
                    },
                }
            }
        }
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
        "fetch_docs" => {
            if !m.web_docs_enabled {
                "FEHLER: Web-Doku-Zugriff ('🌐 Docs') ist deaktiviert. Bitte zuerst im Chat-Header aktivieren.".to_string()
            } else if let Some(url) = call.args["url"].as_str() {
                m.web_tainted_session = true;
                match crate::agent::fetch_docs_url(url) {
                    Ok(s) => s,
                    Err(e) => format!("FEHLER: {}", e),
                }
            } else {
                "FEHLER: Parameter 'url' fehlt für fetch_docs.".to_string()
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
    // Loop automatisch fortsetzen (send_agent_message legt genau einen 'Tool-Ergebnis'-Eintrag an)
    send_agent_message(m, Some(format!("Tool-Ergebnis für {}:\n{}", call.tool, out)));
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

pub fn rollback_last_agent_changeset(m: &mut CodeCraftModel) {
    let Some(mut cs) = m.last_agent_changeset.take() else {
        m.status_message = "Kein Agent-ChangeSet für Rollback vorhanden.".to_string();
        return;
    };
    match cs.rollback_all() {
        Ok(count) => {
            for change in &cs.changes {
                for tab in &mut m.tabs {
                    if tab.path.as_deref() == Some(change.path.as_path()) {
                        if let Some(old) = &change.original_content {
                            tab.content = old.clone();
                            tab.dirty = false;
                        }
                    }
                }
            }
            refresh_explorer(m);
            let msg = format!("Rollback erfolgreich: {} Datei(en) wiederhergestellt ({}).", count, cs.title);
            m.status_message = msg.clone();
            m.chat_history.push(ChatMessage {
                role: "System".into(),
                text: msg,
            });
        }
        Err(e) => {
            let msg = format!("Rollback fehlgeschlagen: {}", e);
            m.status_message = msg.clone();
            m.chat_history.push(ChatMessage {
                role: "Fehler".into(),
                text: msg,
            });
        }
    }
}
