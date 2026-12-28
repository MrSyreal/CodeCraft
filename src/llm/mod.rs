pub mod capabilities;
mod client;
mod presets;
mod streaming;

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
                let trimmed = val.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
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


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,    // "system", "user", "assistant"
    pub content: String,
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


pub use client::{fetch_profile_models, send_chat_request, test_profile_connection};
pub use presets::preset_profiles;
pub use streaming::send_chat_request_streaming;
