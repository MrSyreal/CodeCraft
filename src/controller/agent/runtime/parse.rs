use crate::agent::{AgentStep, ToolCall};

fn normalize_tool_call_value(val: &serde_json::Value) -> Option<ToolCall> {
    let obj = val.as_object()?;
    let tool = obj.get("tool")?.as_str()?.trim();
    if tool.is_empty() || tool == "null" || tool == "none" {
        return None;
    }
    let args = if let Some(a) = obj
        .get("args")
        .or_else(|| obj.get("arguments"))
        .or_else(|| obj.get("params"))
    {
        a.clone()
    } else {
        // Abgeflachte Parameter (z. B. {"tool": "list_dir", "path": "."}) in args sammeln
        let mut map = serde_json::Map::new();
        for (k, v) in obj {
            if k != "tool" {
                map.insert(k.clone(), v.clone());
            }
        }
        serde_json::Value::Object(map)
    };
    let mut args = args;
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
    let trimmed = raw.trim();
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
                        format!("Führe {} aus.", call.tool)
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
            "⏹ Max-Steps-Limit erreicht ({} Tool-Schritte in diesem Auftrag). Agenten-Loop zum Schutz vor Endlosschleifen & API-Kosten gestoppt.",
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
                "⏹ Schleifenerkennung aktiv: identischer Tool-Aufruf '{}' wurde wiederholt. Agenten-Loop automatisch gestoppt.",
                call_sig.chars().take(120).collect::<String>()
            ));
        }
    }
    Ok(())
}


#[cfg(test)]
mod parse_step_tests {
    use super::*;

    #[test]
    fn parses_bare_tool_call_after_auto_tool_prefix() {
        let raw = "[Auto-Tool: read_file]\n{\"args\":{\"start_line\":17,\"end_line\":120,\"path\":\"src/ui/chat/composer.rs\"},\"tool\":\"read_file\"}";
        let step = parse_agent_step(raw).expect("bare ToolCall should parse");
        let action = step.action.expect("action expected");
        assert_eq!(action.tool, "read_file");
        assert_eq!(action.args["path"], "src/ui/chat/composer.rs");
        assert_eq!(action.args["start_line"], 17);
    }

    #[test]
    fn parses_flattened_gemini_action_args() {
        let raw = r#"{"thought":"List workspace files.","action":{"tool":"list_dir","path":"."}}"#;
        let step = parse_agent_step(raw).expect("flattened action args should parse");
        assert_eq!(step.thought, "List workspace files.");
        let action = step.action.expect("action expected");
        assert_eq!(action.tool, "list_dir");
        assert_eq!(action.args["path"], ".");
    }

    #[test]
    fn loop_guard_blocks_max_steps_and_repeats() {
        let mut recent = vec!["list_dir:{\"path\":\".\"}".to_string()];
        // Direkt wiederholter identischer Call -> Block (wenn Loop-Guard aktiv), OK (wenn aus)
        assert!(check_agent_loop_guard(1, 8, true, &recent, "list_dir:{\"path\":\".\"}").is_err());
        assert!(check_agent_loop_guard(1, 8, false, &recent, "list_dir:{\"path\":\".\"}").is_ok());
        // Anderer Call -> OK
        assert!(check_agent_loop_guard(1, 8, true, &recent, "read_file:{\"path\":\"src/llm.rs\"}").is_ok());
        // Max-Steps erreicht -> Block
        recent.push("read_file:{\"path\":\"src/llm.rs\"}".to_string());
        assert!(check_agent_loop_guard(8, 8, true, &recent, "search_workspace:{\"query\":\"foo\"}").is_err());
    }
}
