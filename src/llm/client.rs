pub(super) fn normalize_openai_compat_model(base: &str, model: &str) -> String {
    let trimmed = model.trim();
    if !base.contains("generativelanguage.googleapis.com") {
        return trimmed.to_string();
    }
    let without_prefix = trimmed.strip_prefix("models/").unwrap_or(trimmed);
    if without_prefix.is_empty()
        || without_prefix.eq_ignore_ascii_case("auto")
        || without_prefix.contains(':')
        || without_prefix.contains('/')
        || without_prefix.contains(char::is_whitespace)
    {
        "gemini-2.5-flash".to_string()
    } else {
        without_prefix.to_string()
    }
}


use super::{ChatMessage, LlmProviderKind, LlmProviderProfile};

/// Sendet eine Chat-Anfrage an das gewählte Profil (Ollama, OpenAI-kompatibel oder Anthropic).
fn llm_http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(15))
        .timeout_read(std::time::Duration::from_secs(180))
        .build()
}

fn is_retryable_http_status(code: u16) -> bool {
    matches!(code, 429 | 502 | 503 | 504 | 529)
}

pub(super) fn build_anthropic_body(
    profile: &LlmProviderProfile,
    messages: &[ChatMessage],
    stream: bool,
) -> serde_json::Value {
    let mut system_parts: Vec<&str> = Vec::new();
    let mut merged: Vec<(String, String)> = Vec::new();

    for m in messages {
        if m.content.trim().is_empty() {
            continue;
        }
        if m.role == "system" {
            system_parts.push(m.content.as_str());
            continue;
        }
        let role = if m.role == "assistant" { "assistant" } else { "user" };
        if let Some(last) = merged.last_mut() {
            if last.0 == role {
                last.1.push_str("\n\n");
                last.1.push_str(&m.content);
                continue;
            }
        }
        merged.push((role.to_string(), m.content.clone()));
    }

    if merged.first().map(|(r, _)| r.as_str()) == Some("assistant") {
        merged.insert(0, ("user".to_string(), "Bitte fahre fort.".to_string()));
    }
    if merged.is_empty() {
        merged.push(("user".to_string(), "Hallo".to_string()));
    }

    let user_msgs: Vec<serde_json::Value> = merged
        .into_iter()
        .map(|(role, content)| serde_json::json!({ "role": role, "content": content }))
        .collect();

    let model = if profile.model.trim().is_empty() || profile.model.eq_ignore_ascii_case("auto") {
        "claude-sonnet-4-20250514"
    } else {
        profile.model.trim()
    };

    let mut body = serde_json::json!({
        "model": model,
        "max_tokens": 8192,
        "temperature": crate::ui::settings::live::ai_temperature_json(),
        "messages": user_msgs
    });
    if stream {
        body["stream"] = serde_json::Value::Bool(true);
    }
    if !system_parts.is_empty() {
        body["system"] = serde_json::Value::String(system_parts.join("\n\n"));
    }
    body
}

pub(super) fn post_anthropic_with_retry(
    url: &str,
    api_key: &str,
    body: &serde_json::Value,
) -> Result<ureq::Response, String> {
    const MAX_ATTEMPTS: usize = 3;
    let mut last_err = String::new();
    for attempt in 0..MAX_ATTEMPTS {
        let agent = llm_http_agent();
        let req = agent
            .post(url)
            .set("Content-Type", "application/json")
            .set("Connection", "close")
            .set("x-api-key", api_key)
            .set("anthropic-version", "2023-06-01");
        match req.send_json(body.clone()) {
            Ok(resp) => return Ok(resp),
            Err(ureq::Error::Status(code, r)) => {
                let retry_after_secs = r
                    .header("retry-after")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .map(|secs| secs.clamp(1, 8));
                let txt = r.into_string().unwrap_or_default();
                last_err = format!("Anthropic-API-Fehler {} ({}): {}", code, url, txt);
                if is_retryable_http_status(code) && attempt + 1 < MAX_ATTEMPTS {
                    let wait = match retry_after_secs {
                        Some(secs) => std::time::Duration::from_secs(secs),
                        None => std::time::Duration::from_millis(1500 * (attempt as u64 + 1)),
                    };
                    std::thread::sleep(wait);
                    continue;
                }
                return Err(last_err);
            }
            Err(other) => {
                last_err = format!("Anthropic-Fehler ({}): {}", url, other);
                if attempt + 1 < MAX_ATTEMPTS {
                    std::thread::sleep(std::time::Duration::from_millis(600 * (attempt as u64 + 1)));
                }
            }
        }
    }
    Err(last_err)
}

pub(super) fn post_json_with_retry(
    url: &str,
    api_key: Option<&str>,
    body: &serde_json::Value,
    err_prefix: &str,
) -> Result<ureq::Response, String> {
    const MAX_ATTEMPTS: usize = 3;
    let mut last_err = String::new();
    for attempt in 0..MAX_ATTEMPTS {
        let agent = llm_http_agent();
        let mut req = agent
            .post(url)
            .set("Content-Type", "application/json")
            .set("Connection", "close");
        if let Some(key) = api_key {
            req = req.set("Authorization", &format!("Bearer {}", key));
        }
        match req.send_json(body.clone()) {
            Ok(resp) => return Ok(resp),
            Err(ureq::Error::Status(code, r)) => {
                let retry_after_secs = r
                    .header("retry-after")
                    .and_then(|v| v.trim().parse::<u64>().ok())
                    .map(|s| s.clamp(1, 8));
                let txt = r.into_string().unwrap_or_default();
                last_err = format!("{} {} ({}): {}", err_prefix, code, url, txt);
                if is_retryable_http_status(code) && attempt + 1 < MAX_ATTEMPTS {
                    let wait = match retry_after_secs {
                        Some(secs) => std::time::Duration::from_secs(secs),
                        None => std::time::Duration::from_millis(1500 * (attempt as u64 + 1)),
                    };
                    std::thread::sleep(wait);
                    continue;
                }
                return Err(last_err);
            }
            Err(other) => {
                last_err = format!("{} ({}): {}", err_prefix, url, other);
                if attempt + 1 < MAX_ATTEMPTS {
                    std::thread::sleep(std::time::Duration::from_millis(600 * (attempt as u64 + 1)));
                }
            }
        }
    }
    Err(last_err)
}

pub fn send_chat_request(
    profile: &LlmProviderProfile,
    messages: &[ChatMessage],
) -> Result<String, String> {
    let base = profile.base_url.trim_end_matches('/');

    match profile.kind {
        LlmProviderKind::Ollama => {
            let url = format!("{}/api/chat", base);
            let body = serde_json::json!({
                "model": profile.model,
                "messages": messages,
                "stream": false,
                "options": ollama_options(&profile.model)
            });
            let resp = llm_http_agent()
                .post(&url)
                .set("Content-Type", "application/json")
                .send_json(body)
                .map_err(|e| format!("Ollama-Fehler ({}): {}", url, e))?;
            let val: serde_json::Value = resp
                .into_json()
                .map_err(|e| format!("Ollama-JSON-Fehler: {}", e))?;
            val["message"]["content"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| format!("Unerwartete Ollama-Antwort: {}", val))
        }

        LlmProviderKind::OpenAiCompat => {
            let url = format!("{}/chat/completions", base);
            let model_name = normalize_openai_compat_model(base, &profile.model);
            let body = serde_json::json!({
                "model": model_name,
                "messages": messages,
                "temperature": crate::ui::settings::live::ai_temperature_json()
            });
            let key_opt = profile.resolved_api_key();
            let resp = post_json_with_retry(&url, key_opt.as_deref(), &body, "OpenAI-API-Fehler")?;
            let val: serde_json::Value = resp
                .into_json()
                .map_err(|e| format!("OpenAI-JSON-Fehler: {}", e))?;
            val["choices"][0]["message"]["content"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| format!("Unerwartete API-Antwort: {}", val))
        }

        LlmProviderKind::Anthropic => {
            let url = format!("{}/v1/messages", base);
            let key = profile
                .resolved_api_key()
                .ok_or_else(|| format!("Kein API-Key für {} ({})", profile.name, profile.api_key_env))?;
            let body = build_anthropic_body(profile, messages, false);
            let resp = post_anthropic_with_retry(&url, &key, &body)?;
            let val: serde_json::Value = resp
                .into_json()
                .map_err(|e| format!("Anthropic-JSON-Fehler: {}", e))?;
            val["content"][0]["text"]
                .as_str()
                .map(|s| s.to_string())
                .ok_or_else(|| format!("Unerwartete Anthropic-Antwort: {}", val))
        }
    }
}



pub fn test_profile_connection(profile: &LlmProviderProfile) -> Result<String, String> {
    let ping = vec![ChatMessage {
        role: "user".into(),
        content: "Antworte nur mit: OK".into(),
    }];
    send_chat_request(profile, &ping).map(|reply| {
        let short: String = reply.chars().take(60).collect();
        format!("Verbunden ({})", short.trim())
    })
}

/// Lädt verfügbare Modell-IDs für ein beliebiges Profil (Ollama / OpenAI-kompatibel inkl. Gemini / Anthropic).
pub fn fetch_profile_models(profile: &LlmProviderProfile) -> Result<Vec<String>, String> {
    let base = profile.base_url.trim_end_matches('/');
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(3))
        .timeout_read(std::time::Duration::from_secs(10))
        .build();

    let mut models: Vec<String> = match profile.kind {
        LlmProviderKind::Ollama => {
            let url = format!("{}/api/tags", base);
            let resp = agent
                .get(&url)
                .call()
                .map_err(|e| format!("Ollama-Fehler ({}): {}", url, e))?;
            let v: serde_json::Value = resp
                .into_json()
                .map_err(|e| format!("JSON-Fehler: {}", e))?;
            v["models"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| m["name"].as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default()
        }
        LlmProviderKind::OpenAiCompat => {
            let url = format!("{}/models", base);
            let mut req = agent.get(&url);
            if let Some(key) = profile.resolved_api_key() {
                req = req.set("Authorization", &format!("Bearer {}", key));
            }
            let resp = req.call().map_err(|e| match e {
                ureq::Error::Status(code, r) => {
                    let body = r.into_string().unwrap_or_default();
                    format!("API-Fehler {} ({}): {}", code, url, body)
                }
                other => format!("API-Fehler ({}): {}", url, other),
            })?;
            let v: serde_json::Value = resp
                .into_json()
                .map_err(|e| format!("JSON-Fehler: {}", e))?;
            v["data"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|m| {
                            m["id"]
                                .as_str()
                                .map(|s| s.strip_prefix("models/").unwrap_or(s).to_string())
                        })
                        .collect()
                })
                .unwrap_or_default()
        }
        LlmProviderKind::Anthropic => {
            let url = format!("{}/v1/models", base);
            if let Some(key) = profile.resolved_api_key() {
                if let Ok(resp) = agent
                    .get(&url)
                    .set("x-api-key", &key)
                    .set("anthropic-version", "2023-06-01")
                    .call()
                {
                    if let Ok(v) = resp.into_json::<serde_json::Value>() {
                        let list: Vec<String> = v["data"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|m| m["id"].as_str().map(|s| s.to_string()))
                                    .collect()
                            })
                            .unwrap_or_default();
                        if !list.is_empty() {
                            return Ok(list);
                        }
                    }
                }
            }
            vec![
                "claude-sonnet-4-20250514".into(),
                "claude-3-7-sonnet-latest".into(),
                "claude-3-5-haiku-latest".into(),
            ]
        }
    };

    models.sort();
    models.dedup();
    if models.is_empty() {
        Err("Keine Modelle vom Endpunkt erhalten.".into())
    } else {
        Ok(models)
    }
}



pub(super) fn ollama_options(model: &str) -> serde_json::Value {
    let lower = model.to_ascii_lowercase();
    let num_ctx = if lower.contains("32k") || lower.contains("64k") || lower.contains("128k") {
        32768
    } else {
        16384
    };
    serde_json::json!({
        "temperature": crate::ui::settings::live::ai_temperature_json(),
        "num_ctx": num_ctx
    })
}

