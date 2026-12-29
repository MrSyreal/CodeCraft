use super::client::{
    build_anthropic_body, ollama_options, post_anthropic_with_retry, post_json_with_retry,
    send_chat_request,
};
use super::{ChatMessage, LlmProviderKind, LlmProviderProfile};

/// Parst eine einzelne Ollama-NDJSON-Zeile und liefert (Option<chunk>, done).
fn parse_ollama_stream_line(line: &str) -> (Option<String>, bool) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return (None, false);
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) else {
        return (None, false);
    };
    let done = val["done"].as_bool().unwrap_or(false);
    let chunk = val["message"]["content"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    (chunk, done)
}

/// Parst eine einzelne OpenAI-SSE-Zeile (`data: {...}`) und liefert (Option<chunk>, done).
fn parse_openai_sse_line(line: &str) -> (Option<String>, bool) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return (None, false);
    }
    let payload = trimmed.strip_prefix("data:").map(|s| s.trim()).unwrap_or(trimmed);
    if payload == "[DONE]" {
        return (None, true);
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(payload) else {
        return (None, false);
    };
    let delta = val["choices"][0]["delta"]["content"]
        .as_str()
        .or_else(|| val["choices"][0]["message"]["content"].as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string());
    (delta, false)
}

/// Parst eine einzelne Anthropic-SSE-Zeile (`data: {...}`) und liefert (Option<chunk>, done).
fn parse_anthropic_sse_line(line: &str) -> (Option<String>, bool) {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with("event:") {
        return (None, false);
    }
    let payload = trimmed.strip_prefix("data:").map(|s| s.trim()).unwrap_or(trimmed);
    let Ok(val) = serde_json::from_str::<serde_json::Value>(payload) else {
        return (None, false);
    };
    match val["type"].as_str() {
        Some("message_stop") => (None, true),
        Some("content_block_delta") => {
            let chunk = val["delta"]["text"]
                .as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string());
            (chunk, false)
        }
        _ => (None, false),
    }
}

/// Sendet eine Chat-Anfrage mit Live-Token-Streaming (Ollama NDJSON, OpenAI SSE & Anthropic SSE).
pub fn send_chat_request_streaming<F>(
    profile: &LlmProviderProfile,
    messages: &[ChatMessage],
    mut on_chunk: F,
) -> Result<String, String>
where
    F: FnMut(&str),
{
    use std::io::{BufRead, BufReader};

    let base = profile.base_url.trim_end_matches('/');

    match profile.kind {
        LlmProviderKind::Ollama => {
            let url = format!("{}/api/chat", base);
            let body = serde_json::json!({
                "model": profile.model,
                "messages": messages,
                "stream": true,
                "options": ollama_options(&profile.model)
            });
            let resp = ureq::post(&url)
                .set("Content-Type", "application/json")
                .send_json(body)
                .map_err(|e| format!("Ollama-Fehler ({}): {}", url, e))?;

            let reader = BufReader::new(resp.into_reader());
            let mut full = String::new();
            for line in reader.lines() {
                let line = line.map_err(|e| format!("Ollama-Stream-Lesefehler: {}", e))?;
                let (chunk, done) = parse_ollama_stream_line(&line);
                if let Some(c) = chunk {
                    on_chunk(&c);
                    full.push_str(&c);
                }
                if done {
                    break;
                }
            }
            if full.is_empty() {
                return Err("Leere Ollama-Stream-Antwort erhalten.".into());
            }
            Ok(full)
        }

        LlmProviderKind::OpenAiCompat => {
            let url = format!("{}/chat/completions", base);
            let body = serde_json::json!({
                "model": super::client::normalize_openai_compat_model(base, &profile.model),
                "messages": messages,
                "temperature": crate::ui::settings::live::ai_temperature_json(),
                "stream": true
            });
            let key_opt = profile.resolved_api_key();
            let resp = post_json_with_retry(&url, key_opt.as_deref(), &body, "OpenAI-API-Fehler")?;

            let reader = BufReader::new(resp.into_reader());
            let mut full = String::new();
            let mut raw_buf = String::new();
            for line in reader.lines() {
                let line = line.map_err(|e| format!("OpenAI-Stream-Lesefehler: {}", e))?;
                if raw_buf.len() < 8_000 {
                    raw_buf.push_str(&line);
                    raw_buf.push('\n');
                }
                let (chunk, done) = parse_openai_sse_line(&line);
                if let Some(c) = chunk {
                    on_chunk(&c);
                    full.push_str(&c);
                }
                if done {
                    break;
                }
            }
            if full.is_empty() {
                // 1) Falls der Endpunkt statt SSE ein reguläres JSON-Objekt geliefert hat
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_buf.trim()) {
                    if let Some(txt) = val["choices"][0]["message"]["content"]
                        .as_str()
                        .filter(|s| !s.trim().is_empty())
                    {
                        on_chunk(txt);
                        return Ok(txt.to_string());
                    }
                }
                // 2) Fallback auf Non-Streaming (fängt leere Gemini-2.5-SSE-Turns ab)
                let fallback = send_chat_request(profile, messages).map_err(|fb_err| {
                    format!(
                        "Leere OpenAI-Stream-Antwort erhalten (Non-Stream-Fallback ebenfalls fehlgeschlagen: {})",
                        fb_err
                    )
                })?;
                if fallback.trim().is_empty() {
                    return Err("Leere OpenAI-Stream-Antwort erhalten.".into());
                }
                on_chunk(&fallback);
                return Ok(fallback);
            }
            Ok(full)
        }

        LlmProviderKind::Anthropic => {
            let url = format!("{}/v1/messages", base);
            let key = profile
                .resolved_api_key()
                .ok_or_else(|| format!("Kein API-Key für {} ({})", profile.name, profile.api_key_env))?;
            let body = build_anthropic_body(profile, messages, true);
            let resp = post_anthropic_with_retry(&url, &key, &body)?;

            let reader = BufReader::new(resp.into_reader());
            let mut full = String::new();
            let mut raw_buf = String::new();
            for line in reader.lines() {
                let line = line.map_err(|e| format!("Anthropic-Stream-Lesefehler: {}", e))?;
                if raw_buf.len() < 8_000 {
                    raw_buf.push_str(&line);
                    raw_buf.push('\n');
                }
                let (chunk, done) = parse_anthropic_sse_line(&line);
                if let Some(c) = chunk {
                    on_chunk(&c);
                    full.push_str(&c);
                }
                if done {
                    break;
                }
            }
            if full.is_empty() {
                if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_buf.trim()) {
                    if let Some(txt) = val["content"][0]["text"].as_str() {
                        on_chunk(txt);
                        return Ok(txt.to_string());
                    }
                }
                return Err("Leere Anthropic-Stream-Antwort erhalten.".into());
            }
            Ok(full)
        }
    }
}


#[cfg(test)]
mod streaming_tests {
    use super::{
        build_anthropic_body, parse_anthropic_sse_line, parse_ollama_stream_line,
        parse_openai_sse_line, ChatMessage, LlmProviderKind, LlmProviderProfile,
    };

    #[test]
    fn parses_ollama_ndjson_chunks_and_done() {
        let (c1, d1) = parse_ollama_stream_line(r#"{"message":{"content":"Hallo "},"done":false}"#);
        let (c2, d2) = parse_ollama_stream_line(r#"{"message":{"content":"Welt"},"done":true}"#);
        assert_eq!(c1.as_deref(), Some("Hallo "));
        assert!(!d1);
        assert_eq!(c2.as_deref(), Some("Welt"));
        assert!(d2);
    }

    #[test]
    fn parses_openai_sse_delta_and_done() {
        let (c1, d1) = parse_openai_sse_line(
            r#"data: {"choices":[{"delta":{"content":"fn main()"}}]}"#,
        );
        let (c2, d2) = parse_openai_sse_line("data: [DONE]");
        assert_eq!(c1.as_deref(), Some("fn main()"));
        assert!(!d1);
        assert!(c2.is_none());
        assert!(d2);
    }

    #[test]
    fn parses_anthropic_sse_delta_and_stop() {
        let (c1, d1) = parse_anthropic_sse_line(
            r#"data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"Hallo Claude"}}"#,
        );
        let (c2, d2) = parse_anthropic_sse_line(r#"data: {"type":"message_stop"}"#);
        assert_eq!(c1.as_deref(), Some("Hallo Claude"));
        assert!(!d1);
        assert!(c2.is_none());
        assert!(d2);
    }

    #[test]
    fn merges_consecutive_anthropic_user_messages_and_resolves_auto_model() {
        let prof = LlmProviderProfile {
            name: "Anthropic Claude".into(),
            kind: LlmProviderKind::Anthropic,
            base_url: "https://api.anthropic.com".into(),
            model: "auto".into(),
            api_key_env: "ANTHROPIC_API_KEY".into(),
            api_key: String::new(),
        };
        let msgs = vec![
            ChatMessage { role: "system".into(), content: "Regeln".into() },
            ChatMessage { role: "user".into(), content: "Aufgabe".into() },
            ChatMessage { role: "user".into(), content: "Tool-Ergebnis".into() },
        ];
        let body = build_anthropic_body(&prof, &msgs, true);
        assert_eq!(body["model"].as_str(), Some("claude-sonnet-4-20250514"));
        assert_eq!(body["stream"].as_bool(), Some(true));
        assert_eq!(body["messages"].as_array().map(|a| a.len()), Some(1));
        assert!(body["messages"][0]["content"].as_str().unwrap_or("").contains("Tool-Ergebnis"));
    }
}

#[cfg(test)]
#[path = "streaming_compat_tests.rs"]
mod streaming_compat_tests;
