use crate::agent::{combined_system_prompt, tool_schema_prompt, AgentRole};
use crate::llm::{ChatMessage, LlmProviderKind, LlmProviderProfile};
use crate::model::{AgentEvent, SingleAgentConfig};
use std::sync::mpsc::Sender;

pub(crate) struct DiscourseRequest<'a> {
    pub base_profile: &'a LlmProviderProfile,
    pub cfg: &'a SingleAgentConfig,
    pub discovery_urls: &'a [String],
    pub available_models: &'a [String],
    pub roles: &'a [AgentRole],
    pub user_prompt: &'a str,
    pub llm_messages: &'a [ChatMessage],
    pub budget_tpl: &'a str,
    pub tx: &'a Sender<AgentEvent>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DiscourseParticipant {
    pub label: String,
    pub role: AgentRole,
    pub model: String,
}

fn parse_configured_roles(csv: &str) -> Vec<(&'static str, AgentRole)> {
    let mut out = Vec::new();
    for raw in csv.split(',') {
        let item = match raw.trim().to_ascii_lowercase().as_str() {
            "planner" => Some(("Planner", AgentRole::Planner)),
            "architect" => Some(("Architect", AgentRole::Architect)),
            "coder" => Some(("Coder", AgentRole::Coder)),
            "debugger" => Some(("Debugger", AgentRole::Debugger)),
            "tester" => Some(("Tester", AgentRole::Tester)),
            "reviewer" | "critic" => Some(("Reviewer", AgentRole::Reviewer)),
            "docs" => Some(("Docs", AgentRole::Docs)),
            _ => None,
        };
        if let Some(pair) = item {
            if !out.iter().any(|(_, r)| *r == pair.1) {
                out.push(pair);
            }
        }
    }
    if out.is_empty() {
        out.push(("Architect", AgentRole::Architect));
        out.push(("Reviewer", AgentRole::Reviewer));
        out.push(("Coder", AgentRole::Coder));
    }
    out
}

pub(crate) fn select_discourse_participants(
    base_profile: &LlmProviderProfile,
    available_models: &[String],
    use_all_models: bool,
) -> Vec<DiscourseParticipant> {
    let configured = parse_configured_roles(&crate::ui::settings::live::multi_ai_roles());

    if use_all_models
        && base_profile.kind == LlmProviderKind::Ollama
        && available_models.len() > 1
    {
        let mut chosen: Vec<String> = Vec::new();
        for m in available_models {
            let clean = m.trim();
            if !clean.is_empty() && !chosen.iter().any(|c| c.eq_ignore_ascii_case(clean)) {
                chosen.push(clean.to_string());
                if chosen.len() >= configured.len().max(2) {
                    break;
                }
            }
        }
        return chosen
            .into_iter()
            .enumerate()
            .map(|(idx, model)| {
                let (label, role) = configured[idx % configured.len()];
                DiscourseParticipant {
                    label: label.to_string(),
                    role,
                    model,
                }
            })
            .collect();
    }

    let model = base_profile.model.clone();
    configured
        .into_iter()
        .take(3)
        .map(|(label, role)| DiscourseParticipant {
            label: label.to_string(),
            role,
            model: model.clone(),
        })
        .collect()
}

pub(crate) fn build_discourse_transcript(entries: &[(String, String, String)]) -> String {
    let mut out = String::new();
    for (speaker, model, text) in entries {
        out.push_str(&format!("\n### {} [{}]\n{}\n", speaker, model, text.trim()));
    }
    out
}

pub(crate) fn run_discourse(req: DiscourseRequest<'_>) {
    let rounds = crate::ui::settings::live::multi_ai_debate_rounds();
    let use_all = crate::ui::settings::live::multi_ai_use_all_models();
    let auto_verify = crate::ui::settings::live::multi_ai_auto_verify();
    let participants = select_discourse_participants(req.base_profile, req.available_models, use_all);
    let history_tail: Vec<ChatMessage> = req.llm_messages.iter().skip(1).cloned().collect();
    let mut transcript: Vec<(String, String, String)> = Vec::new();

    for round in 1..=rounds {
        for part in &participants {
            let mut profile = req.base_profile.clone();
            if profile.kind == LlmProviderKind::Ollama && !part.model.trim().is_empty() {
                profile.model = part.model.clone();
            }
            let (resolved, _) = super::discovery::resolve_profile_for_roles(
                &profile,
                req.cfg,
                req.discovery_urls,
                req.available_models,
                &[part.role],
                req.user_prompt,
            );
            let badge = format!("Diskurs R{}/{} · {}", round, rounds, part.label);
            if req
                .tx
                .send(AgentEvent::Status(format!("💬 {} [{}]", badge, resolved.model)))
                .is_err()
            {
                return;
            }

            let disc_custom = crate::ui::settings::live::multi_ai_discourse_prompt();
            let role_custom = crate::ui::settings::live::multi_ai_custom_role_prompt();
            let disc_body = if disc_custom.trim().is_empty() {
                "Analysiere die Aufgabe und die bisherigen Beiträge anderer Modelle kritisch, ergänze fehlende Details/Edge-Cases und arbeite auf einen klaren Umsetzungsplan hin (in dieser Diskurs-Runde noch keine JSON-Tool-Aufrufe)."
            } else {
                disc_custom.trim()
            };
            let extra_role = if role_custom.trim().is_empty() {
                String::new()
            } else {
                format!("\n{}", role_custom.trim())
            };
            let sys = format!(
                "{}{}\nDu nimmst an Runde {}/{} eines Multi-AI-Team-Diskurses als '{}' teil. {}",
                combined_system_prompt(&[part.role]),
                extra_role,
                round,
                rounds,
                part.label,
                disc_body
            );

            let mut msgs = vec![ChatMessage {
                role: "system".into(),
                content: sys,
            }];
            msgs.extend(history_tail.iter().cloned());
            if !transcript.is_empty() {
                msgs.push(ChatMessage {
                    role: "user".into(),
                    content: format!(
                        "Bisheriger Team-Diskurs:{}\n\nAntworte jetzt als {} in Runde {}/{}.",
                        build_discourse_transcript(&transcript),
                        part.label,
                        round,
                        rounds
                    ),
                });
            }

            let caps = crate::llm::capabilities::classify_profile(&resolved);
            if let Some(msg) =
                crate::llm::capabilities::apply_budget_with_notice(&mut msgs, &caps, req.budget_tpl)
            {
                let _ = req.tx.send(AgentEvent::Status(msg));
            }

            let model_used = resolved.model.clone();
            let tx_stream = req.tx.clone();
            let rl_stream = badge.clone();
            let mu_stream = model_used.clone();
            match crate::llm::send_chat_request_streaming(&resolved, &msgs, |chunk| {
                let _ = tx_stream.send(AgentEvent::TokenDelta {
                    role_label: rl_stream.clone(),
                    model_used: mu_stream.clone(),
                    chunk: chunk.to_string(),
                });
            }) {
                Ok(raw) => {
                    transcript.push((badge.clone(), model_used.clone(), raw.clone()));
                    if req
                        .tx
                        .send(AgentEvent::StageReply {
                            role_label: badge,
                            model_used,
                            text: raw,
                            is_final: false,
                        })
                        .is_err()
                    {
                        return;
                    }
                }
                Err(e) => {
                    let _ = req.tx.send(AgentEvent::Error(format!(
                        "Diskurs R{}/{} ({}) fehlgeschlagen: {}",
                        round, rounds, part.label, e
                    )));
                    return;
                }
            }
        }
    }

    // Abschluss-Stufe: Konsens direkt umsetzen (mit vollem Tool-Zugriff + optionaler Verifikation)
    let (mut final_profile, _) = super::discovery::resolve_profile_for_roles(
        req.base_profile,
        req.cfg,
        req.discovery_urls,
        req.available_models,
        &[AgentRole::Coder],
        req.user_prompt,
    );
    super::prompt::chips::apply_model_fallback(&mut final_profile, req.available_models, req.tx);

    let verify_hint = if auto_verify {
        " Führe nach Dateiänderungen automatisch Build-/Test-Befehle per run_command aus und behebe eventuelle Fehler iterativ."
    } else {
        ""
    };
    let cons_custom = crate::ui::settings::live::multi_ai_consensus_prompt();
    let role_custom = crate::ui::settings::live::multi_ai_custom_role_prompt();
    let cons_body = if cons_custom.trim().is_empty() {
        "Du bist die Umsetzungs-Stufe nach dem Multi-AI-Team-Diskurs. Setze den erarbeiteten Konsens vollständig und sauber um."
    } else {
        cons_custom.trim()
    };
    let extra_role = if role_custom.trim().is_empty() {
        String::new()
    } else {
        format!("\n{}", role_custom.trim())
    };
    let final_sys = format!(
        "{}{}\n{}{}\nVerfügbare Tools: {}",
        combined_system_prompt(req.roles),
        extra_role,
        cons_body,
        verify_hint,
        tool_schema_prompt()
    );
    let mut final_msgs = vec![ChatMessage {
        role: "system".into(),
        content: final_sys,
    }];
    final_msgs.extend(history_tail);
    final_msgs.push(ChatMessage {
        role: "user".into(),
        content: format!(
            "Abgeschlossener Team-Diskurs:{}\n\nSetze den Konsens jetzt direkt um (nutze bei Bedarf strukturierte JSON-Tool-Aufrufe).",
            build_discourse_transcript(&transcript)
        ),
    });

    let caps = crate::llm::capabilities::classify_profile(&final_profile);
    if let Some(msg) =
        crate::llm::capabilities::apply_budget_with_notice(&mut final_msgs, &caps, req.budget_tpl)
    {
        let _ = req.tx.send(AgentEvent::Status(msg));
    }

    let model_used = final_profile.model.clone();
    let role_label = "Konsens → Coder".to_string();
    let tx_stream = req.tx.clone();
    let rl_stream = role_label.clone();
    let mu_stream = model_used.clone();
    match crate::llm::send_chat_request_streaming(&final_profile, &final_msgs, |chunk| {
        let _ = tx_stream.send(AgentEvent::TokenDelta {
            role_label: rl_stream.clone(),
            model_used: mu_stream.clone(),
            chunk: chunk.to_string(),
        });
    }) {
        Ok(raw) => {
            let _ = req.tx.send(AgentEvent::StageReply {
                role_label,
                model_used,
                text: raw,
                is_final: true,
            });
        }
        Err(e) => {
            let _ = req.tx.send(AgentEvent::Error(e));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_distinct_ollama_models_and_formats_transcript() {
        let mut base = crate::llm::preset_profiles().remove(0);
        base.kind = LlmProviderKind::Ollama;
        base.model = "qwen2.5-coder:7b".into();
        let avail = vec![
            "Qwen14B-32k:latest".into(),
            "gemma4:latest".into(),
            "qwen2.5-coder:7b".into(),
            "llama3:latest".into(),
        ];
        let parts = select_discourse_participants(&base, &avail, true);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].model, "Qwen14B-32k:latest");
        assert_eq!(parts[1].model, "gemma4:latest");
        assert_eq!(parts[2].model, "qwen2.5-coder:7b");

        let tr = build_discourse_transcript(&[
            ("Architect".into(), "Qwen14B-32k:latest".into(), "Nutze saubere Module.".into()),
            ("Critic".into(), "gemma4:latest".into(), "Vergiss Tests nicht.".into()),
        ]);
        assert!(tr.contains("### Architect [Qwen14B-32k:latest]"));
        assert!(tr.contains("Vergiss Tests nicht."));
    }
}
