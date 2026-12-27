use super::{LlmProviderKind, LlmProviderProfile};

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
            model: "gemini-2.5-flash".into(),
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
            model: "gemini-2.5-flash".into(),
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
        LlmProviderProfile {
            name: "Mistral AI".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.mistral.ai/v1".into(),
            model: "codestral-latest".into(),
            api_key_env: "MISTRAL_API_KEY".into(),
            api_key: String::new(),
        },
        LlmProviderProfile {
            name: "xAI (Grok)".into(),
            kind: LlmProviderKind::OpenAiCompat,
            base_url: "https://api.x.ai/v1".into(),
            model: "grok-3-mini".into(),
            api_key_env: "XAI_API_KEY".into(),
            api_key: String::new(),
        },
    ]
}


