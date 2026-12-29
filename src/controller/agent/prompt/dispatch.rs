use crate::agent::tool_schema_prompt;
use crate::model::{ChatMessage, CodeCraftModel};
use std::sync::mpsc::channel;
use std::thread;


use crate::controller::agent::discovery::*;

use super::*;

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
            "/trust" | "/untrust" => { super::slash::handle_trust_command(m, cmd); return; }
            "/qa" => {
                m.chat_input.clear();
                crate::model::open_self_test(m);
                return;
            }
            "/qa-full" | "/qa-layout" | "/qa-parity" | "/qa-chat" | "/qa-public" => {
                m.chat_input.clear();
                #[cfg(feature = "maintainer-qa")]
                {
                    let focus = match cmd {
                        "/qa-layout" => crate::self_test::AiAuditFocus::Layout,
                        "/qa-parity" => crate::self_test::AiAuditFocus::SettingsAndGaps,
                        "/qa-chat" => crate::self_test::AiAuditFocus::AgentChat,
                        "/qa-public" => crate::self_test::AiAuditFocus::PublicReadiness,
                        _ => crate::self_test::AiAuditFocus::Full,
                    };
                    crate::self_test::trigger_ai_audit(m, focus);
                }
                #[cfg(not(feature = "maintainer-qa"))]
                {
                    m.status_message = "QA-Audits sind nur im privaten Maintainer-Build aktiv.".into();
                }
                return;
            }
            "/fix" | "/explain" | "/debug" | "/test" | "/refactor" | "/structure" | "/optimize" | "/review" | "/doc" | "/commit" => {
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

    let is_tool_result = msg.starts_with("Tool-Ergebnis für ");
    m.chat_history.push(ChatMessage {
        role: if is_tool_result {
            "Tool-Ergebnis".into()
        } else {
            "Du".into()
        },
        text: msg,
    });
    if !is_tool_result {
        m.chat_input.clear();
        m.agent_step_count = 0;
        m.agent_recent_calls.clear();
    }
    m.agent_busy = true;
    m.workflow_stage = match m.active_role {
        crate::agent::AgentRole::Planner | crate::agent::AgentRole::Architect => 1,
        crate::agent::AgentRole::Coder | crate::agent::AgentRole::Debugger | crate::agent::AgentRole::Tester => 2,
        crate::agent::AgentRole::Reviewer | crate::agent::AgentRole::Docs => 3,
    };

    let cfg = m.agents_config.for_role(&m.active_role).clone();
    let discovery_urls = m.agents_config.discovery_urls.clone();
    let active_profile = m.llm_profiles.get(m.active_llm_profile).cloned();
    let learning_addon = if m.learning_mode {
        "\n\n[LERN-MODUS AKTIV]\nErkläre Fehlerursachen und Zusammenhänge klar und verständlich. Gib bei Verständnisfragen zuerst einen kurzen Denkanstoß (Socratic Hint) statt nur fertigen Code auszugeben, und begründe jede Code-Änderung in 1-2 Sätzen ('Warum dieser Schritt?')."
    } else {
        ""
    };
    let arch_hint = if m
        .workspace_root
        .as_ref()
        .is_some_and(|w| w.join("src/model/mod.rs").exists() && w.join("src/agent.rs").exists())
    {
        "\n\n[CODECRAFT ARCHITEKTUR-SPICKZETTEL]\n\
         - Projekt: Native Rust-/egui-Desktop-IDE (KEIN Python, KEIN CLI-Tool).\n\
         - Kerntypen: CodeCraftModel (src/model/), EditorTab, ChatMessage { role, text }, PendingAction, AgentStep { thought, action: Option<ToolCall> }, ToolCall { tool: String, args: serde_json::Value }, ChangeSet (src/diff.rs).\n\
         - Module: src/controller/ (Logik), src/ui/ (egui-Views), src/llm.rs (Provider), src/agent.rs (Tools), src/self_test/ (39-Punkte-Diagnose).\n\
         - Bereits vorhanden (NICHT als fehlend vorschlagen!): Diff-Vorschau & Bestätigung (Smart-Modus), ChangeSet-Rollback, Live-Token-Streaming, /compact & Token-Budget, JSON-Extractor inkl. Fallback, Max-Steps- & Loop-Schutz, Command-Safety-Filter, Web-Docs-Allowlist & Secret-Guard.\n\
         - Strenge Regel: Prüfe bei Review-, Verbesserungs- oder Sicherheitsfragen ZUERST echte Projektdateien per read_file/search_workspace und nenne konkrete Dateipfade/Zeilen statt generischer Checklisten. Erfinde NIEMALS Typen, Felder oder Methoden."
    } else {
        ""
    };
    let repo_map_block = m
        .workspace_root
        .as_deref()
        .map(|ws| crate::workspace_tools::build_repo_map(ws, crate::ui::settings::live::repo_map_token_budget()))
        .filter(|s| !s.is_empty())
        .map(|s| format!("\n\n{}", s))
        .unwrap_or_default();
    let sys_prompt = format!(
        "{}{}{}{}{}\nVerfügbare Tools: {}",
        crate::agent::combined_system_prompt(&m.active_roles),
        crate::ui::settings::live::ai_system_hint_block(),
        learning_addon,
        arch_hint,
        repo_map_block,
        crate::agent::tool_schema_prompt_with_web(m.web_docs_enabled)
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
        let content = if role == "assistant" {
            if let Some((thought, rest)) = entry.text.rsplit_once(" [Auto-Tool: ") {
                if let Some(inner) = rest.strip_suffix(']') {
                    let (tool_name, args_val) = match inner.trim().split_once(' ') {
                        Some((t, a)) => (
                            t.trim(),
                            serde_json::from_str::<serde_json::Value>(a.trim())
                                .unwrap_or_else(|_| serde_json::json!({})),
                        ),
                        None => (inner.trim(), serde_json::json!({})),
                    };
                    serde_json::json!({
                        "thought": thought.trim(),
                        "action": { "tool": tool_name, "args": args_val }
                    })
                    .to_string()
                } else {
                    entry.text.clone()
                }
            } else {
                entry.text.clone()
            }
        } else {
            entry.text.clone()
        };
        llm_messages.push(crate::llm::ChatMessage {
            role: role.into(),
            content,
        });
    }

    let active_file_cap = active_profile
        .as_ref()
        .map(|p| crate::llm::capabilities::classify_profile(p).max_active_file_chars)
        .unwrap_or(12_000);
    let active_tab_ctx = if m.attach_active_tab { m.tabs.get(m.active_tab).map(|t| (t.title.as_str(), t.content.as_str())) } else { None };
    let term_ctx = m.chat_include_terminal.then(|| m.active_terminal_tail(40));
    super::chips::attach_prompt_context(&mut llm_messages, &m.editor_selected_text, active_tab_ctx, term_ctx.as_deref(), active_file_cap);

    let roles_snapshot = m.active_roles.clone();
    let mut pipeline_mode = m.agent_pipeline_mode && roles_snapshot.len() > 1;
    let budget_tpl = m.strings.get("agent.cap.budget_trimmed").to_string();
    if pipeline_mode {
        if let Some(prof) = active_profile.as_ref() {
            let caps = crate::llm::capabilities::classify_profile(prof);
            if !caps.allow_multi_file_pipeline {
                pipeline_mode = false;
                m.status_message = m.strings.tf(
                    "agent.cap.pipeline_downgraded",
                    &[("model", &prof.model), ("tier", caps.tier.badge())],
                );
            }
        }
    }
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
            let (mut profile, reason) = resolve_profile_for_roles(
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
            super::chips::apply_model_fallback(&mut profile, &available_models, &tx);
            let caps = crate::llm::capabilities::classify_profile(&profile);
            if let Some(msg) = crate::llm::capabilities::apply_budget_with_notice(&mut llm_messages, &caps, &budget_tpl) {
                let _ = tx.send(crate::model::AgentEvent::Status(msg));
            }
            let model_used = profile.model.clone();
            let role_label = crate::agent::combined_label(&roles_snapshot);
            let tx_stream = tx.clone();
            let rl_stream = role_label.clone();
            let mu_stream = model_used.clone();
            match crate::llm::send_chat_request_streaming(&profile, &llm_messages, |chunk| {
                let _ = tx_stream.send(crate::model::AgentEvent::TokenDelta {
                    role_label: rl_stream.clone(),
                    model_used: mu_stream.clone(),
                    chunk: chunk.to_string(),
                });
            }) {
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

            let caps = crate::llm::capabilities::classify_profile(&profile);
            if let Some(msg) = crate::llm::capabilities::apply_budget_with_notice(&mut stage_msgs, &caps, &budget_tpl) {
                let _ = tx.send(crate::model::AgentEvent::Status(msg));
            }
            let model_used = profile.model.clone();
            let stage_badge = format!("{}/{} {}", idx + 1, total, role.label());
            let tx_stream = tx.clone();
            let rl_stream = stage_badge.clone();
            let mu_stream = model_used.clone();
            match crate::llm::send_chat_request_streaming(&profile, &stage_msgs, |chunk| {
                let _ = tx_stream.send(crate::model::AgentEvent::TokenDelta {
                    role_label: rl_stream.clone(),
                    model_used: mu_stream.clone(),
                    chunk: chunk.to_string(),
                });
            }) {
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
