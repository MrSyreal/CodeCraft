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
fn parses_qwen_tool_call_tag_with_think_block_and_stringified_args() {
    let raw = r#"<think>Ich prüfe kurz {"irrelevant": true} im Kopf.</think>
<tool_call>
{"name": "read_file", "arguments": "{\"file_path\": \"src/main.rs\", \"start_line\": 1}"}
</tool_call>"#;
    let step = parse_agent_step(raw).expect("Qwen tool_call should parse");
    let action = step.action.expect("action expected");
    assert_eq!(action.tool, "read_file");
    assert_eq!(action.args["path"], "src/main.rs");
    assert_eq!(action.args["start_line"], 1);
}

#[test]
fn loop_guard_blocks_max_steps_and_repeats() {
    let mut recent = vec!["list_dir:{\"path\":\".\"}".to_string()];
    assert!(check_agent_loop_guard(1, 8, true, &recent, "list_dir:{\"path\":\".\"}").is_err());
    assert!(check_agent_loop_guard(1, 8, false, &recent, "list_dir:{\"path\":\".\"}").is_ok());
    assert!(check_agent_loop_guard(1, 8, true, &recent, "read_file:{\"path\":\"src/llm.rs\"}").is_ok());
    recent.push("read_file:{\"path\":\"src/llm.rs\"}".to_string());
    assert!(check_agent_loop_guard(8, 8, true, &recent, "search_workspace:{\"query\":\"foo\"}").is_err());
}
