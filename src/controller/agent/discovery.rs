use crate::model::CodeCraftModel;



pub fn reload_agents_config(m: &mut CodeCraftModel) {
    m.agents_config = crate::model::AgentsConfig::load_or_default();
    m.status_message = "agents.json neu geladen".into();
}


/// Sucht automatisch den ersten erreichbaren Ollama- oder OpenAI-Server und das erste verfügbare Modell.
pub(super) fn resolve_endpoint(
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
        || p_lc.contains("/structure")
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

pub(super) fn resolve_profile_for_roles(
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
        if is_auto && crate::ui::settings::live::ai_auto_router_live() {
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


#[cfg(test)]
mod router_tests {
    use super::select_best_model_for_task;
    use crate::agent::AgentRole;

    fn models() -> Vec<String> {
        vec![
            "qwen2.5-coder:7b".to_string(),
            "deepseek-r1:8b".to_string(),
            "llama3:8b".to_string(),
        ]
    }

    #[test]
    fn empty_model_list_yields_no_choice() {
        assert!(select_best_model_for_task(&[AgentRole::Coder], "fix it", &[]).is_none());
    }

    #[test]
    fn coding_role_prefers_coder_model() {
        let (best, reason) =
            select_best_model_for_task(&[AgentRole::Coder], "/fix the parser", &models())
                .expect("a model should be chosen");
        assert_eq!(best, "qwen2.5-coder:7b");
        assert!(!reason.is_empty());
    }

    #[test]
    fn reasoning_role_prefers_reasoning_model() {
        let (best, _) =
            select_best_model_for_task(&[AgentRole::Architect], "audit the architektur", &models())
                .expect("a model should be chosen");
        assert_eq!(best, "deepseek-r1:8b");
    }
}
