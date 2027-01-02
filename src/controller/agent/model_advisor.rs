use crate::agent::AgentRole;
use crate::llm::{ChatMessage, LlmProviderKind, LlmProviderProfile};
use crate::model::{AgentEvent, SingleAgentConfig};
use std::sync::mpsc::Sender;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoverageLevel {
    Good,
    Warn,
    Missing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelRecommendation {
    pub model: String,
    pub role_hint: String,
    pub reason: String,
    pub pull_cmd: String,
}

#[derive(Clone, Debug)]
pub struct ModelCoverageReport {
    pub level: CoverageLevel,
    pub summary: String,
    pub best_auto_pick: Option<String>,
    pub recommendations: Vec<ModelRecommendation>,
}

fn model_quality_score(name: &str, is_cloud: bool) -> u32 {
    let l = name.to_ascii_lowercase();
    let mut score = if is_cloud { 80 } else { 30 };
    if l.contains("claude") || l.contains("gemini-2.5") || l.contains("gpt-4o") || l.contains("o3") {
        score += 30;
    }
    if l.contains("32b") || l.contains("70b") || l.contains("72b") {
        score += 35;
    } else if l.contains("14b") || l.contains("16b") || l.contains("24b") {
        score += 25;
    } else if l.contains("9b") || l.contains("8b") || l.contains("7b") {
        score += 12;
    }
    if l.contains("coder") || l.contains("qwen") || l.contains("deepseek") {
        score += 10;
    }
    score
}

/// Erstellt eine priorisierte Failover-Kette über alle einsatzbereiten Provider (API + lokal).
/// Bei `prefer_auto` werden alle verfügbaren Optionen nach Eignung sortiert; sonst bleibt das
/// gewählte Profil an Position 1 und die übrigen einsatzbereiten Profile dienen als Fallback.
pub fn build_failover_chain(
    active: &LlmProviderProfile,
    all_profiles: &[LlmProviderProfile],
    available_local: &[String],
    prefer_auto: bool,
) -> Vec<LlmProviderProfile> {
    let mut candidates: Vec<(u32, LlmProviderProfile)> = Vec::new();
    let mut push_unique = |score: u32, prof: LlmProviderProfile| {
        let dup = candidates.iter().any(|(_, c)| {
            c.kind == prof.kind
                && c.base_url.eq_ignore_ascii_case(&prof.base_url)
                && c.model.eq_ignore_ascii_case(&prof.model)
        });
        if !dup {
            candidates.push((score, prof));
        }
    };

    if !prefer_auto && active.is_ready() {
        push_unique(10_000, active.clone());
    }

    for prof in all_profiles {
        if !prof.is_ready() {
            continue;
        }
        if prof.kind == LlmProviderKind::Ollama {
            if available_local.is_empty() {
                let sc = model_quality_score(&prof.model, false);
                push_unique(sc, prof.clone());
            } else {
                for m in available_local {
                    let clean = m.trim();
                    if clean.is_empty() {
                        continue;
                    }
                    let mut p = prof.clone();
                    p.model = clean.to_string();
                    let sc = model_quality_score(clean, false);
                    push_unique(sc, p);
                }
            }
        } else {
            let sc = model_quality_score(&prof.model, true);
            push_unique(sc, prof.clone());
        }
    }

    candidates.sort_by_key(|a| std::cmp::Reverse(a.0));
    candidates.into_iter().map(|(_, p)| p).collect()
}

pub fn analyze_model_coverage(
    all_profiles: &[LlmProviderProfile],
    available_local: &[String],
    preset: &str,
    roles_csv: &str,
    is_en: bool,
) -> ModelCoverageReport {
    let ready_cloud: Vec<&LlmProviderProfile> = all_profiles
        .iter()
        .filter(|p| p.kind != LlmProviderKind::Ollama && p.is_ready())
        .collect();
    let local_lower: Vec<String> = available_local
        .iter()
        .map(|s| s.to_ascii_lowercase())
        .collect();

    let fallback_active = all_profiles
        .first()
        .cloned()
        .unwrap_or_else(|| crate::llm::preset_profiles().remove(0));
    let chain = build_failover_chain(&fallback_active, all_profiles, available_local, true);
    let best_auto_pick = chain
        .first()
        .map(|p| format!("{} ({})", p.model, p.name));

    let has_coding = !ready_cloud.is_empty()
        || local_lower
            .iter()
            .any(|m| m.contains("coder") || m.contains("qwen") || m.contains("starcoder"));
    let has_reasoning = !ready_cloud.is_empty()
        || local_lower.iter().any(|m| {
            m.contains("r1")
                || m.contains("deepseek")
                || m.contains("qwq")
                || m.contains("14b")
                || m.contains("32b")
        });
    let has_review = !ready_cloud.is_empty()
        || local_lower.iter().any(|m| {
            m.contains("gemma") || m.contains("llama") || m.contains("mistral") || m.contains("14b")
        });

    let total_options = available_local.len() + ready_cloud.len();
    let roles_lc = roles_csv.to_ascii_lowercase();
    let needs_discourse = matches!(preset, "discourse" | "workshop");
    let mut recs = Vec::new();

    if total_options == 0 {
        recs.push(ModelRecommendation {
            model: "qwen2.5-coder:7b".into(),
            role_hint: "Coder".into(),
            reason: if is_en {
                "Fast local starter model for coding & tool calls (~4.7 GB)".into()
            } else {
                "Schnelles lokales Starter-Modell für Coding & Tool-Calls (~4,7 GB)".into()
            },
            pull_cmd: "ollama pull qwen2.5-coder:7b".into(),
        });
        recs.push(ModelRecommendation {
            model: "gemma2:9b".into(),
            role_hint: "Reviewer / Docs".into(),
            reason: if is_en {
                "Balanced second model for reviews, explanations & discourse (~5.4 GB)".into()
            } else {
                "Ausgewogenes Zweitmodell für Reviews, Erklärungen & Diskurs (~5,4 GB)".into()
            },
            pull_cmd: "ollama pull gemma2:9b".into(),
        });
        return ModelCoverageReport {
            level: CoverageLevel::Missing,
            summary: if is_en {
                "No local Ollama models or ready cloud APIs found.".into()
            } else {
                "Keine lokalen Ollama-Modelle oder einsatzbereiten Cloud-APIs gefunden.".into()
            },
            best_auto_pick: None,
            recommendations: recs,
        };
    }

    if !has_coding && (roles_lc.contains("coder") || roles_lc.is_empty()) {
        recs.push(ModelRecommendation {
            model: "qwen2.5-coder:7b".into(),
            role_hint: "Coder".into(),
            reason: if is_en {
                "Recommended dedicated coding model for reliable edits".into()
            } else {
                "Empfohlenes Coding-Modell für zuverlässige Dateiänderungen".into()
            },
            pull_cmd: "ollama pull qwen2.5-coder:7b".into(),
        });
    }
    if !has_reasoning
        && (roles_lc.contains("planner")
            || roles_lc.contains("architect")
            || roles_lc.contains("debugger"))
    {
        recs.push(ModelRecommendation {
            model: "deepseek-r1:14b".into(),
            role_hint: "Architect / Debugger".into(),
            reason: if is_en {
                "Strong reasoning model for planning & architecture decisions".into()
            } else {
                "Starkes Reasoning-Modell für Planung & Architektur-Entscheidungen".into()
            },
            pull_cmd: "ollama pull deepseek-r1:14b".into(),
        });
    }
    if !has_review && (roles_lc.contains("reviewer") || roles_lc.contains("docs")) {
        recs.push(ModelRecommendation {
            model: "gemma2:9b".into(),
            role_hint: "Reviewer / Docs".into(),
            reason: if is_en {
                "Strong review and documentation companion model".into()
            } else {
                "Starkes Zweitmodell für Code-Reviews & Dokumentation".into()
            },
            pull_cmd: "ollama pull gemma2:9b".into(),
        });
    }
    if needs_discourse && total_options < 2 && recs.is_empty() {
        recs.push(ModelRecommendation {
            model: "deepseek-r1:8b".into(),
            role_hint: "Discourse Partner".into(),
            reason: if is_en {
                "Adds a second perspective for multi-model discourse".into()
            } else {
                "Ergänzt eine zweite Perspektive für echten Multi-Modell-Diskurs".into()
            },
            pull_cmd: "ollama pull deepseek-r1:8b".into(),
        });
    }

    let level = if recs.is_empty() {
        CoverageLevel::Good
    } else {
        CoverageLevel::Warn
    };
    let summary = if is_en {
        format!(
            "{} local model(s) + {} ready cloud API(s) detected ({} failover candidates).",
            available_local.len(),
            ready_cloud.len(),
            chain.len()
        )
    } else {
        format!(
            "{} lokale(s) Modell(e) + {} bereite Cloud-API(s) erkannt ({} Failover-Kandidaten).",
            available_local.len(),
            ready_cloud.len(),
            chain.len()
        )
    };

    ModelCoverageReport {
        level,
        summary,
        best_auto_pick,
        recommendations: recs,
    }
}


pub(crate) struct FailoverRequest<'a> {
    pub base_profile: &'a LlmProviderProfile,
    pub all_profiles: &'a [LlmProviderProfile],
    pub cfg: &'a SingleAgentConfig,
    pub discovery_urls: &'a [String],
    pub available_models: &'a [String],
    pub roles: &'a [AgentRole],
    pub user_prompt: &'a str,
    pub llm_messages: &'a [ChatMessage],
    pub budget_tpl: &'a str,
    pub tx: &'a Sender<AgentEvent>,
}

pub(crate) fn format_failover_exhausted_error(
    errors: &[(String, String)],
    all_profiles: &[LlmProviderProfile],
    available_local: &[String],
) -> String {
    let mut msg = String::from("Kein erreichbares KI-Modell konnte die Anfrage beantworten.");
    if !errors.is_empty() {
        msg.push_str("\n\nGetestete Modelle:");
        for (model, err) in errors.iter().take(4) {
            let short = err.lines().next().unwrap_or(err).chars().take(140).collect::<String>();
            msg.push_str(&format!("\n- {model}: {short}"));
        }
    }
    let cov = analyze_model_coverage(all_profiles, available_local, "fast", "Coder", false);
    if let Some(rec) = cov.recommendations.first() {
        msg.push_str(&format!(
            "\n\n💡 Empfehlung ({}): {} — `{}`",
            rec.role_hint, rec.reason, rec.pull_cmd
        ));
    } else if let Some(best) = cov.best_auto_pick {
        msg.push_str(&format!("\n\n💡 Am besten geeignet laut lokalem Check: {best}"));
    }
    msg
}

pub(crate) fn dispatch_single_with_failover(req: FailoverRequest<'_>) {
    let prefer_auto = req.base_profile.model.trim().is_empty()
        || req.base_profile.model.eq_ignore_ascii_case("auto");
    let mut chain = build_failover_chain(
        req.base_profile,
        req.all_profiles,
        req.available_models,
        prefer_auto,
    );
    if chain.is_empty() {
        chain.push(req.base_profile.clone());
    }

    let role_label = crate::agent::combined_label(req.roles);
    let mut errors: Vec<(String, String)> = Vec::new();

    for (idx, candidate) in chain.iter().enumerate() {
        let (mut profile, reason) = if candidate.kind == LlmProviderKind::Ollama {
            super::discovery::resolve_profile_for_roles(
                candidate,
                req.cfg,
                req.discovery_urls,
                req.available_models,
                req.roles,
                req.user_prompt,
            )
        } else {
            (candidate.clone(), None)
        };
        super::prompt::chips::apply_model_fallback(&mut profile, req.available_models, req.tx);

        if idx == 0 && (prefer_auto || reason.is_some()) {
            let note = reason.unwrap_or_else(|| profile.name.clone());
            let _ = req.tx.send(AgentEvent::Status(format!(
                "✦ Auto → {} ({})",
                profile.model, note
            )));
        }

        let mut msgs = req.llm_messages.to_vec();
        let caps = crate::llm::capabilities::classify_profile(&profile);
        if let Some(notice) =
            crate::llm::capabilities::apply_budget_with_notice(&mut msgs, &caps, req.budget_tpl)
        {
            let _ = req.tx.send(AgentEvent::Status(notice));
        }

        let model_used = profile.model.clone();
        let tx_stream = req.tx.clone();
        let rl_stream = role_label.clone();
        let mu_stream = model_used.clone();
        match crate::llm::send_chat_request_streaming(&profile, &msgs, |chunk| {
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
                return;
            }
            Err(e) => {
                let short = e.lines().next().unwrap_or(&e).chars().take(90).collect::<String>();
                errors.push((format!("{} ({})", profile.model, profile.name), e));
                if let Some(next) = chain.get(idx + 1) {
                    let _ = req.tx.send(AgentEvent::Status(format!(
                        "⚠ Failover: {} ({}) → {} ({})",
                        profile.model, short, next.model, next.name
                    )));
                }
            }
        }
    }

    let final_err =
        format_failover_exhausted_error(&errors, req.all_profiles, req.available_models);
    let _ = req.tx.send(AgentEvent::Error(final_err));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recommends_starter_models_when_none_available() {
        let rep = analyze_model_coverage(&[], &[], "discourse", "Architect,Coder,Reviewer", false);
        assert_eq!(rep.level, CoverageLevel::Missing);
        assert!(rep.recommendations.len() >= 2);
        assert!(rep.recommendations.iter().any(|r| r.model.contains("qwen2.5-coder")));
    }

    #[test]
    fn detects_discourse_gap_with_single_small_model() {
        let mut ollama = crate::llm::preset_profiles().remove(0);
        ollama.kind = LlmProviderKind::Ollama;
        ollama.model = "auto".into();
        let rep = analyze_model_coverage(
            &[ollama],
            &["qwen2.5-coder:7b".into()],
            "discourse",
            "Architect,Coder,Reviewer",
            true,
        );
        assert_eq!(rep.level, CoverageLevel::Warn);
        assert!(!rep.recommendations.is_empty());
    }

    #[test]
    fn builds_failover_chain_across_cloud_and_local_profiles() {
        let mut profiles = crate::llm::preset_profiles();
        let mut ollama = profiles.remove(0);
        ollama.kind = LlmProviderKind::Ollama;
        ollama.model = "auto".into();

        let mut gemini = ollama.clone();
        gemini.name = "Google Gemini".into();
        gemini.kind = LlmProviderKind::OpenAiCompat;
        gemini.base_url = "https://generativelanguage.googleapis.com/v1beta/openai".into();
        gemini.api_key = "test-key-present".into();
        gemini.model = "gemini-2.5-flash".into();

        let local = vec!["qwen2.5-coder:7b".to_string(), "Qwen14B-32k:latest".to_string()];
        let chain = build_failover_chain(&ollama, &[ollama.clone(), gemini.clone()], &local, true);
        assert_eq!(chain.len(), 3);
        assert_eq!(chain[0].model, "gemini-2.5-flash");
        assert_eq!(chain[1].model, "Qwen14B-32k:latest");
        assert_eq!(chain[2].model, "qwen2.5-coder:7b");
    }

    #[test]
    fn exhausted_failover_error_includes_recommendation() {
        let errs = vec![("claude (Anthropic)".into(), "HTTP 400 credit balance too low".into())];
        let msg = format_failover_exhausted_error(&errs, &[], &[]);
        assert!(msg.contains("Getestete Modelle:"));
        assert!(msg.contains("ollama pull qwen2.5-coder:7b"));
    }
}
