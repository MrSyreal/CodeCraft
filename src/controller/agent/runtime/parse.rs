use crate::agent::{AgentStep, ToolCall};

fn strip_think_blocks(raw: &str) -> String {
    let mut out = raw.to_string();
    while let Some(start) = out.find("<think>") {
        if let Some(rel_end) = out[start..].find("</think>") {
            let end = start + rel_end + "</think>".len();
            out.replace_range(start..end, "");
        } else {
            out.truncate(start);
            break;
        }
    }
    out
}

fn unwrap_tool_call_tags(raw: &str) -> String {
    raw.replace("<tool_call>", "")
        .replace("</tool_call>", "")
}

fn normalize_tool_call_value(val: &serde_json::Value) -> Option<ToolCall> {
    let obj = val.as_object()?;
    let tool = obj
        .get("tool")
        .or_else(|| obj.get("name"))
        .or_else(|| obj.get("function"))
        .and_then(|v| v.as_str())?
        .trim();
    if tool.is_empty() || tool == "null" || tool == "none" {
        return None;
    }
    let raw_args = if let Some(a) = obj
        .get("args")
        .or_else(|| obj.get("arguments"))
        .or_else(|| obj.get("params"))
    {
        a.clone()
    } else {
        // Abgeflachte Parameter (z. B. {"tool": "list_dir", "path": "."}) in args sammeln
        let mut map = serde_json::Map::new();
        for (k, v) in obj {
            if k != "tool" && k != "name" && k != "function" {
                map.insert(k.clone(), v.clone());
            }
        }
        serde_json::Value::Object(map)
    };
    // Manche Modelle (z. B. Qwen/OpenAI-Compat) liefern arguments als JSON-String
    let mut args = match raw_args {
        serde_json::Value::String(s) => serde_json::from_str::<serde_json::Value>(s.trim())
            .unwrap_or(serde_json::Value::String(s)),
        other => other,
    };
    if let Some(map) = args.as_object_mut() {
        if !map.contains_key("path") {
            for alias in ["file_path", "filepath", "filename", "file"] {
                if let Some(v) = map.get(alias).cloned() {
                    map.insert("path".to_string(), v);
                    break;
                }
            }
        }
    }
    Some(ToolCall {
        tool: tool.to_string(),
        args,
    })
}

pub fn parse_agent_step(raw: &str) -> Option<AgentStep> {
    let cleaned = unwrap_tool_call_tags(&strip_think_blocks(raw));
    let trimmed = cleaned.trim();
    if let Ok(step) = serde_json::from_str::<AgentStep>(trimmed) {
        return Some(step);
    }
    for (idx, _) in trimmed.match_indices('{') {
        let mut stream =
            serde_json::Deserializer::from_str(&trimmed[idx..]).into_iter::<AgentStep>();
        if let Some(Ok(step)) = stream.next() {
            return Some(step);
        }
    }
    // Fallback: abgeflachte Tool-Parameter (Gemini/OpenAI) oder nacktes ToolCall-JSON ohne AgentStep-Rahmen
    for (idx, _) in trimmed.match_indices('{') {
        let mut stream =
            serde_json::Deserializer::from_str(&trimmed[idx..]).into_iter::<serde_json::Value>();
        if let Some(Ok(val)) = stream.next() {
            if let Some(obj) = val.as_object() {
                if obj.contains_key("thought") || obj.contains_key("action") {
                    let thought = obj
                        .get("thought")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let action = obj.get("action").and_then(normalize_tool_call_value);
                    if action.is_some() || !thought.is_empty() {
                        return Some(AgentStep { thought, action });
                    }
                }
                if let Some(call) = normalize_tool_call_value(&val) {
                    let prefix = trimmed[..idx]
                        .trim()
                        .trim_end_matches("```json")
                        .trim_end_matches("```")
                        .trim();
                    let thought = if prefix.is_empty()
                        || (prefix.starts_with("[Auto-Tool:") && prefix.ends_with(']'))
                    {
                        format!("Running {} / Führe {} aus.", call.tool, call.tool)
                    } else {
                        prefix.to_string()
                    };
                    return Some(AgentStep {
                        thought,
                        action: Some(call),
                    });
                }
            }
        }
    }
    None
}

pub(super) fn check_agent_loop_guard(
    step_count: usize,
    max_steps: usize,
    loop_guard_enabled: bool,
    recent_calls: &[String],
    call_sig: &str,
) -> Result<(), String> {
    if step_count >= max_steps {
        return Err(format!(
            "⏹ Max-Steps-Limit erreicht / Max steps reached ({} Tool-Schritte). Agenten-Loop zum Schutz gestoppt.",
            max_steps
        ));
    }
    if loop_guard_enabled {
        let consecutive_repeat = recent_calls
            .last()
            .map(|last| last == call_sig)
            .unwrap_or(false);
        let repeated_count = recent_calls.iter().filter(|c| c.as_str() == call_sig).count();
        if consecutive_repeat || repeated_count >= 2 {
            return Err(format!(
                "⏹ Schleifenerkennung / Loop guard: identischer Tool-Aufruf '{}' wiederholt. Gestoppt.",
                call_sig.chars().take(120).collect::<String>()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod parse_step_tests;
