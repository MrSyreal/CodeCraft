use super::{ChatMessage, LlmProviderKind, LlmProviderProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelTier {
    Small,
    Medium,
    Large,
}

impl ModelTier {
    pub fn badge(self) -> &'static str {
        match self {
            ModelTier::Small => "Small (<=7B)",
            ModelTier::Medium => "Medium (8B-20B)",
            ModelTier::Large => "Large / Cloud",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelCapabilities {
    pub tier: ModelTier,
    pub max_context_chars: usize,
    pub max_active_file_chars: usize,
    pub max_history_messages: usize,
    pub allow_multi_file_pipeline: bool,
    pub max_write_ops_per_turn: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetReport {
    pub trimmed_messages: usize,
    pub truncated_chars: usize,
    pub total_chars: usize,
    pub budget_chars: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateDecision {
    Allow,
    BlockWriteLimit { max_writes: usize },
}

fn is_local_endpoint(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.contains("127.0.0.1")
        || lower.contains("localhost")
        || lower.contains("0.0.0.0")
        || lower.contains("::1")
        || lower.contains("192.168.")
        || lower.contains("10.")
}

fn parse_param_billions(model: &str) -> Option<f32> {
    let lower = model.to_ascii_lowercase();
    for token in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '.') {
        if let Some(num_str) = token.strip_suffix('b') {
            if !num_str.is_empty() && num_str.chars().all(|c| c.is_ascii_digit() || c == '.') {
                if let Ok(val) = num_str.parse::<f32>() {
                    if val > 0.1 && val < 2000.0 {
                        return Some(val);
                    }
                }
            }
        }
    }
    None
}

pub fn classify_profile(profile: &LlmProviderProfile) -> ModelCapabilities {
    let is_local =
        profile.kind == LlmProviderKind::Ollama || is_local_endpoint(&profile.base_url);
    let tier = if !is_local {
        ModelTier::Large
    } else if let Some(b) = parse_param_billions(&profile.model) {
        if b <= 7.5 {
            ModelTier::Small
        } else if b <= 22.0 {
            ModelTier::Medium
        } else {
            ModelTier::Large
        }
    } else {
        let lower = profile.model.to_ascii_lowercase();
        if lower.contains("tiny") || lower.contains("mini") || lower.contains("nano") {
            ModelTier::Small
        } else {
            ModelTier::Medium
        }
    };

    match tier {
        ModelTier::Small => ModelCapabilities {
            tier,
            max_context_chars: 14_000,
            max_active_file_chars: 4_000,
            max_history_messages: 6,
            allow_multi_file_pipeline: true,
            max_write_ops_per_turn: crate::ui::settings::live::multi_ai_max_write_ops(),
        },
        ModelTier::Medium => ModelCapabilities {
            tier,
            max_context_chars: 40_000,
            max_active_file_chars: 12_000,
            max_history_messages: 14,
            allow_multi_file_pipeline: true,
            max_write_ops_per_turn: crate::ui::settings::live::multi_ai_max_write_ops(),
        },
        ModelTier::Large => ModelCapabilities {
            tier,
            max_context_chars: 120_000,
            max_active_file_chars: 32_000,
            max_history_messages: 30,
            allow_multi_file_pipeline: true,
            max_write_ops_per_turn: crate::ui::settings::live::multi_ai_max_write_ops(),
        },
    }
}

pub fn safe_truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

pub fn enforce_context_budget(
    messages: &mut Vec<ChatMessage>,
    caps: &ModelCapabilities,
) -> BudgetReport {
    let mut trimmed_messages = 0usize;
    let mut truncated_chars = 0usize;

    let max_total_msgs = caps.max_history_messages.saturating_add(2);
    while messages.len() > max_total_msgs && messages.len() > 2 {
        messages.remove(1);
        trimmed_messages += 1;
    }

    let sum_len = |msgs: &[ChatMessage]| -> usize { msgs.iter().map(|m| m.content.len()).sum() };
    while sum_len(messages) > caps.max_context_chars && messages.len() > 2 {
        messages.remove(1);
        trimmed_messages += 1;
    }

    if sum_len(messages) > caps.max_context_chars && messages.len() >= 2 {
        let sys_len = messages[0].content.len();
        let allowed_last = caps.max_context_chars.saturating_sub(sys_len).max(1024);
        if let Some(last) = messages.last_mut() {
            if last.content.len() > allowed_last {
                let before = last.content.len();
                let cut = safe_truncate_utf8(&last.content, allowed_last);
                let cut_len = cut.len();
                let trimmed = format!("{}\n\n[... context trimmed to model budget ...]", cut);
                last.content = trimmed;
                truncated_chars = before.saturating_sub(cut_len);
            }
        }
    }

    BudgetReport {
        trimmed_messages,
        truncated_chars,
        total_chars: sum_len(messages),
        budget_chars: caps.max_context_chars,
    }
}


pub fn apply_budget_with_notice(
    messages: &mut Vec<ChatMessage>,
    caps: &ModelCapabilities,
    notice_tpl: &str,
) -> Option<String> {
    let rep = enforce_context_budget(messages, caps);
    if rep.trimmed_messages > 0 || rep.truncated_chars > 0 {
        Some(
            notice_tpl
                .replace("{tier}", caps.tier.badge())
                .replace("{trimmed}", &rep.trimmed_messages.to_string())
                .replace("{chars}", &rep.total_chars.to_string())
                .replace("{budget}", &rep.budget_chars.to_string()),
        )
    } else {
        None
    }
}

pub fn is_write_tool(tool: &str) -> bool {
    matches!(
        tool,
        "write_file" | "edit_file" | "create_file" | "delete_file" | "patch_file" | "apply_patch"
    )
}

pub fn check_tool_gate(
    caps: &ModelCapabilities,
    tool: &str,
    write_ops_so_far: usize,
) -> GateDecision {
    if is_write_tool(tool) && write_ops_so_far >= caps.max_write_ops_per_turn {
        return GateDecision::BlockWriteLimit {
            max_writes: caps.max_write_ops_per_turn,
        };
    }
    GateDecision::Allow
}

#[allow(dead_code)]
pub fn select_model_with_fallback(
    preferred: &str,
    available: &[String],
    task_tier: ModelTier,
) -> Option<String> {
    if available.is_empty() {
        return None;
    }

    let trimmed = preferred.trim();
    if !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case("auto") {
        if let Some(exact) = available.iter().find(|m| m.eq_ignore_ascii_case(trimmed)) {
            return Some(exact.clone());
        }
    }

    let rank = |tier: ModelTier| -> u8 {
        match tier {
            ModelTier::Small => 0,
            ModelTier::Medium => 1,
            ModelTier::Large => 2,
        }
    };

    let target_rank = rank(task_tier);

    available
        .iter()
        .enumerate()
        .min_by_key(|(idx, name)| {
            let candidate_tier = classify_model_name_tier(name);
            let dist = rank(candidate_tier).abs_diff(target_rank);
            (dist, *idx)
        })
        .map(|(_, name)| name.clone())
}

#[allow(dead_code)]
fn classify_model_name_tier(name: &str) -> ModelTier {
    let lower = name.to_ascii_lowercase();
    if lower.contains("70b")
        || lower.contains("72b")
        || lower.contains("32b")
        || lower.contains("30b")
        || lower.contains("opus")
        || lower.contains("sonnet")
        || lower.contains("gpt-4o")
        || lower.contains("o3")
    {
        ModelTier::Large
    } else if lower.contains("14b")
        || lower.contains("16b")
        || lower.contains("20b")
        || lower.contains("24b")
        || lower.contains("gemma2:9b")
        || lower.contains("mistral-small")
    {
        ModelTier::Medium
    } else {
        ModelTier::Small
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(kind: LlmProviderKind, url: &str, model: &str) -> LlmProviderProfile {
        LlmProviderProfile {
            name: "test".into(),
            kind,
            base_url: url.into(),
            model: model.into(),
            api_key_env: String::new(),
            api_key: String::new(),
        }
    }

    #[test]
    fn classifies_local_and_cloud_tiers() {
        let p7 = profile(LlmProviderKind::Ollama, "http://127.0.0.1:11434", "qwen2.5-coder:7b");
        assert_eq!(classify_profile(&p7).tier, ModelTier::Small);
        assert!(classify_profile(&p7).allow_multi_file_pipeline);

        let p14 = profile(LlmProviderKind::Ollama, "http://127.0.0.1:11434", "deepseek-r1:14b");
        assert_eq!(classify_profile(&p14).tier, ModelTier::Medium);

        let p32 = profile(LlmProviderKind::Ollama, "http://127.0.0.1:11434", "qwen2.5-coder:32b");
        assert_eq!(classify_profile(&p32).tier, ModelTier::Large);

        let local_oai = profile(LlmProviderKind::OpenAiCompat, "http://127.0.0.1:1234/v1", "phi3:3.8b");
        assert_eq!(classify_profile(&local_oai).tier, ModelTier::Small);

        let cloud = profile(LlmProviderKind::OpenAiCompat, "https://api.openai.com/v1", "gpt-4o");
        assert_eq!(classify_profile(&cloud).tier, ModelTier::Large);
    }

    #[test]
    fn enforces_context_budget_and_utf8_safety() {
        let p7 = profile(LlmProviderKind::Ollama, "http://127.0.0.1:11434", "qwen2.5-coder:7b");
        let caps = classify_profile(&p7);
        let mut msgs = vec![
            ChatMessage { role: "system".into(), content: "sys".into() },
            ChatMessage { role: "user".into(), content: "ä".repeat(5_000) },
            ChatMessage { role: "assistant".into(), content: "ö".repeat(5_000) },
            ChatMessage { role: "user".into(), content: "ü".repeat(2_000) },
        ];
        let rep = enforce_context_budget(&mut msgs, &caps);
        assert!(rep.trimmed_messages >= 1);
        assert_eq!(msgs[0].role, "system");
        assert!(msgs.last().unwrap().content.starts_with('ü'));
    }

    #[test]
    fn blocks_excessive_writes_for_small_models() {
        let p7 = profile(LlmProviderKind::Ollama, "http://127.0.0.1:11434", "qwen2.5-coder:7b");
        let caps = classify_profile(&p7);
        assert_eq!(check_tool_gate(&caps, "edit_file", 0), GateDecision::Allow);
        assert_eq!(
            check_tool_gate(&caps, "edit_file", 50),
            GateDecision::BlockWriteLimit { max_writes: 50 }
        );
        assert_eq!(check_tool_gate(&caps, "read_file", 5), GateDecision::Allow);
    }

    #[test]
    fn selects_model_with_tier_fallback_when_preferred_missing() {
        let available = vec![
            "qwen2.5-coder:7b".to_string(),
            "Qwen14B-32k:latest".to_string(),
            "deepseek-r1:32b".to_string(),
        ];

        assert_eq!(
            select_model_with_fallback("Qwen14B-32k:latest", &available, ModelTier::Small),
            Some("Qwen14B-32k:latest".to_string())
        );
        assert_eq!(
            select_model_with_fallback("missing-model:latest", &available, ModelTier::Medium),
            Some("Qwen14B-32k:latest".to_string())
        );
        assert_eq!(
            select_model_with_fallback("auto", &available, ModelTier::Large),
            Some("deepseek-r1:32b".to_string())
        );

        let empty: Vec<String> = Vec::new();
        assert_eq!(
            select_model_with_fallback("qwen2.5-coder:7b", &empty, ModelTier::Small),
            None
        );
    }
}
