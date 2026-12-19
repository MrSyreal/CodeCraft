use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum LlmProviderKind {
    Ollama,
    OpenAiCompat, // OpenAI, OpenRouter, Gemini, Groq, LM Studio, vLLM, DeepSeek
    Anthropic,    // natives /v1/messages-Format
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmProviderProfile {
    pub name: String,
    pub kind: LlmProviderKind,
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    #[serde(default)]
    pub api_key: String,
}

impl LlmProviderProfile {
    pub fn resolved_api_key(&self) -> Option<String> {
        if !self.api_key.trim().is_empty() {
            return Some(self.api_key.trim().to_string());
        }
        if !self.api_key_env.trim().is_empty() {
            if let Ok(val) = std::env::var(self.api_key_env.trim()) {
                if !val.trim().is_empty() {
                    return Some(val);
                }
            }
        }
        None
    }

    pub fn is_ready(&self) -> bool {
        match self.kind {
            LlmProviderKind::Ollama => true,
            LlmProviderKind::OpenAiCompat | LlmProviderKind::Anthropic => {
                self.resolved_api_key().is_some()
            }
        }
    }

    pub fn kind_badge(&self) -> &'static str {
        match self.kind {
            LlmProviderKind::Ollama => "Ollama",
            LlmProviderKind::OpenAiCompat => "OpenAI-API",
            LlmProviderKind::Anthropic => "Anthropic",
        }
    }
}

#[allow(dead_code)]
pub fn default_profiles() -> Vec<LlmProviderProfile> {
    vec![
        LlmProviderProfile {
            name: "Ollama Lokal".into(),
            kind: LlmProviderKind::Ollama,
            base_url: "http://127.0.0.1:11434".into(),
            model: "qwen2.5-coder:7b".into(),
            api_key_env: String::new(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "OpenRouter (alle Modelle)".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://openrouter.ai/api/v1".into(),
            model: "anthropic/claude-sonnet-4".into(),
            api_key_env: "OPENROUTER_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "OpenAI".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o".into(),
            api_key_env: "OPENAI_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "Google Gemini".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai".into(),
            model: "gemini-2.5-pro".into(),
            api_key_env: "GEMINI_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "Anthropic Claude".into(),
            kind: LlmProviderKind::Anthropic,
            base_url: "https://api.anthropic.com".into(),
            model: "claude-sonnet-4-20250514".into(),
            api_key_env: "ANTHROPIC_API_KEY".into(),
            api_key: String::new(),
        },
    ]
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,    // "system", "user", "assistant"
    pub content: String,
}

/// Sendet eine Chat-Anfrage an das gewählte Profil (Ollama, OpenAI-kompatibel oder Anthropic).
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
                "stream": false
            });
            let resp = ureq::post(&url)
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
            let body = serde_json::json!({
                "model": profile.model,
                "messages": messages
            });
            let mut req = ureq::post(&url).set("Content-Type", "application/json");
            if let Some(key) = profile.resolved_api_key() {
                req = req.set("Authorization", &format!("Bearer {}", key));
            }
            let resp = req
                .send_json(body)
                .map_err(|e| match e {
                    ureq::Error::Status(code, r) => {
                        let body = r.into_string().unwrap_or_default();
                        format!("OpenAI-API-Fehler {} ({}): {}", code, url, body)
                    }
                    other => format!("OpenAI-API-Fehler ({}): {}", url, other),
                })?;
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

            let mut system_parts = Vec::new();
            let mut user_msgs = Vec::new();
            for m in messages {
                if m.role == "system" {
                    system_parts.push(m.content.as_str());
                } else {
                    user_msgs.push(serde_json::json!({
                        "role": m.role,
                        "content": m.content
                    }));
                }
            }

            let mut body = serde_json::json!({
                "model": profile.model,
                "max_tokens": 4096,
                "messages": user_msgs
            });
            if !system_parts.is_empty() {
                body["system"] = serde_json::Value::String(system_parts.join("\n\n"));
            }

            let resp = ureq::post(&url)
                .set("Content-Type", "application/json")
                .set("x-api-key", &key)
                .set("anthropic-version", "2023-06-01")
                .send_json(body)
                .map_err(|e| format!("Anthropic-Fehler ({}): {}", url, e))?;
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


pub fn providers_config_path() -> std::path::PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| std::path::PathBuf::from(h).join(".config")))
        .unwrap_or_else(|_| std::path::PathBuf::from("."));
    base.join("codecraft").join("providers.json")
}

pub fn load_profiles() -> Vec<LlmProviderProfile> {
    let path = providers_config_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(parsed) = serde_json::from_str::<Vec<LlmProviderProfile>>(&content) {
            if !parsed.is_empty() {
                return parsed;
            }
        }
    }
    let defaults = vec![preset_profiles().remove(0)]; // default_profiles_only_ollama
    let _ = save_profiles(&defaults);
    defaults
}

pub fn save_profiles(profiles: &[LlmProviderProfile]) -> Result<(), String> {
    let path = providers_config_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(profiles).map_err(|e| e.to_string())?;
    std::fs::write(&path, json).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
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


pub fn preset_profiles() -> Vec<LlmProviderProfile> {
    vec![
        LlmProviderProfile {
            name: "Ollama Lokal".into(),
            kind: LlmProviderKind::Ollama,
            base_url: "http://127.0.0.1:11434".into(),
            model: "qwen2.5-coder:7b".into(),
            api_key_env: String::new(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "OpenRouter (alle Modelle)".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://openrouter.ai/api/v1".into(),
            model: "anthropic/claude-sonnet-4".into(),
            api_key_env: "OPENROUTER_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "OpenAI".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.openai.com/v1".into(),
            model: "gpt-4o".into(),
            api_key_env: "OPENAI_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "Google Gemini".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://generativelanguage.googleapis.com/v1beta/openai".into(),
            model: "gemini-2.5-pro".into(),
            api_key_env: "GEMINI_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "Anthropic Claude".into(),
            kind: LlmProviderKind::Anthropic,
            base_url: "https://api.anthropic.com".into(),
            model: "claude-sonnet-4-20250514".into(),
            api_key_env: "ANTHROPIC_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "Groq".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.groq.com/openai/v1".into(),
            model: "llama-3.3-70b-versatile".into(),
            api_key_env: "GROQ_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "DeepSeek".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.deepseek.com/v1".into(),
            model: "deepseek-chat".into(),
            api_key_env: "DEEPSEEK_API_KEY".into(),
            api_key: String::new(),
        },
    ]
}
