mod code_assist;
mod db_tools;
mod ide_tools;
mod actions;
mod parse;

use crate::model::{ChatMessage, CodeCraftModel, PendingAction};
use eframe::egui;
use parse::check_agent_loop_guard;

pub use actions::{
    approve_pending_action, reject_pending_action, rollback_last_agent_changeset,
    run_pending_action,
};
pub use parse::parse_agent_step;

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
                    if let Some(action) = step.action.filter(|a| {
                        let t = a.tool.trim();
                        !t.is_empty() && t != "null" && t != "none"
                    }) {
                        let is_cloud = m
                            .llm_profiles
                            .get(m.active_llm_profile)
                            .map(|p| p.kind != crate::llm::LlmProviderKind::Ollama)
                            .unwrap_or(false);
                        let max_steps: usize = if is_cloud {
                            m.agent_max_steps_cloud.clamp(1, 50)
                        } else {
                            m.agent_max_steps_local.clamp(1, 50)
                        };
                        let call_sig = format!("{}:{}", action.tool.trim(), action.args);
                        if let Err(stop_msg) = check_agent_loop_guard(
                            m.agent_step_count,
                            max_steps,
                            m.agent_loop_guard,
                            &m.agent_recent_calls,
                            &call_sig,
                        ) {
                            m.workflow_stage = 4;
                            m.chat_history.push(ChatMessage {
                                role: "System".into(),
                                text: stop_msg.clone(),
                            });
                            m.status_message = stop_msg;
                            crate::chat_sessions::persist_active_session(m);
                            return;
                        }
                        m.agent_step_count += 1;
                        m.agent_recent_calls.push(call_sig);

                        let readonly = matches!(
                            action.tool.as_str(),
                            "list_dir" | "read_file" | "search_workspace" | "arch_audit" | "git_inspect" | "db_schema_read"
                        ) || (action.tool == "fetch_docs" && m.web_docs_enabled);
                        let auto_ok = if !readonly && m.web_tainted_session {
                            false
                        } else {
                            match m.agent_mode {
                                0 => false,
                                2 => true,
                                _ => {
                                    readonly
                                        && m.agents_config
                                            .for_role(&m.active_role)
                                            .auto_approve_readonly
                                }
                            }
                        };

                        if auto_ok {
                            let args_str = action.args.to_string();
                            let tool_tag = if args_str.len() <= 240 && args_str != "{}" && args_str != "null" {
                                format!("{} {}", action.tool, args_str)
                            } else {
                                action.tool.clone()
                            };
                            m.chat_history.push(ChatMessage {
                                role: role_label,
                                text: format!("{} [Auto-Tool: {}]", step.thought, tool_tag),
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
                        (raw.contains("\"action\"") && raw.contains("\"tool\""))
                            || raw.contains("[Auto-Tool:");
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


