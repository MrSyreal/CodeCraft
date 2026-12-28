use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ChildStdin;

use serde_json::Value;

use crate::completions::{CompletionItem, CompletionKind};


pub(super) fn path_to_uri(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut s = abs.to_string_lossy().replace('\\', "/");
    if let Some(stripped) = s.strip_prefix("//?/") {
        s = stripped.to_string();
    }
    let encoded = s.replace(' ', "%20");
    if encoded.starts_with('/') {
        format!("file://{}", encoded)
    } else {
        format!("file:///{}", encoded)
    }
}

pub(super) fn hash_content(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

pub(super) fn clean_lsp_snippet(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let chars: Vec<char> = raw.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '$' && i + 1 < chars.len() {
            if chars[i + 1] == '{' {
                if let Some(end) = chars[i + 2..].iter().position(|&c| c == '}') {
                    let inner: String = chars[i + 2..i + 2 + end].iter().collect();
                    if let Some((_, default_txt)) = inner.split_once(':') {
                        out.push_str(default_txt);
                    }
                    i += 3 + end;
                    continue;
                }
            } else if chars[i + 1].is_ascii_digit() {
                i += 2;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub(super) fn map_lsp_kind(kind: u64) -> CompletionKind {
    match kind {
        2..=4 => CompletionKind::Function,
        7..=9 | 13 | 22 | 25 => CompletionKind::Type,
        14 => CompletionKind::Keyword,
        15 => CompletionKind::Snippet,
        _ => CompletionKind::Variable,
    }
}

pub(super) fn parse_completion_result(result: &Value) -> Vec<CompletionItem> {
    let arr = if let Some(a) = result.as_array() {
        a
    } else if let Some(a) = result.get("items").and_then(|v| v.as_array()) {
        a
    } else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(arr.len().min(64));
    for item in arr.iter().take(64) {
        let Some(label) = item.get("label").and_then(|v| v.as_str()) else {
            continue;
        };
        let insert_raw = item
            .get("insertText")
            .and_then(|v| v.as_str())
            .or_else(|| {
                item.get("textEdit")
                    .and_then(|te| te.get("newText"))
                    .and_then(|v| v.as_str())
            })
            .unwrap_or(label);
        let insert_text = clean_lsp_snippet(insert_raw);
        let detail = item
            .get("detail")
            .and_then(|v| v.as_str())
            .map(|s| s.lines().next().unwrap_or(s).to_string())
            .unwrap_or_else(|| "LSP".to_string());
        let kind = item
            .get("kind")
            .and_then(|v| v.as_u64())
            .map(map_lsp_kind)
            .unwrap_or(CompletionKind::Variable);

        out.push(CompletionItem {
            label: label.to_string(),
            insert_text,
            detail,
            kind,
        });
    }
    out
}


pub(super) fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file://")?;
    let decoded = raw.replace("%20", " ");
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
        Some(PathBuf::from(&decoded[1..]))
    } else {
        Some(PathBuf::from(decoded))
    }
}

pub(super) fn parse_hover_result(result: &Value) -> Option<String> {
    let contents = result.get("contents")?;
    if let Some(s) = contents.as_str() {
        return Some(s.trim().to_string());
    }
    if let Some(s) = contents.get("value").and_then(|v| v.as_str()) {
        return Some(s.trim().to_string());
    }
    if let Some(arr) = contents.as_array() {
        let joined: Vec<String> = arr
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .map(|s| s.to_string())
                    .or_else(|| v.get("value").and_then(|x| x.as_str()).map(|s| s.to_string()))
            })
            .collect();
        if !joined.is_empty() {
            return Some(joined.join("\n"));
        }
    }
    None
}

pub(super) fn parse_definition_result(result: &Value) -> Option<(PathBuf, usize, usize)> {
    let loc = if let Some(arr) = result.as_array() {
        arr.first()?
    } else {
        result
    };
    let uri = loc
        .get("uri")
        .or_else(|| loc.get("targetUri"))
        .and_then(|v| v.as_str())?;
    let range = loc
        .get("range")
        .or_else(|| loc.get("targetSelectionRange"))
        .or_else(|| loc.get("targetRange"))?;
    let line = range.pointer("/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
    let col = range.pointer("/start/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
    Some((uri_to_path(uri)?, line, col))
}

pub(super) fn read_lsp_message<R: BufRead>(reader: &mut R) -> Option<Value> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse::<usize>().ok();
            }
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).ok()?;
    serde_json::from_slice(&buf).ok()
}

pub(super) fn write_lsp_message(stdin: &mut ChildStdin, payload: &Value) -> bool {
    let Ok(body) = serde_json::to_string(payload) else {
        return false;
    };
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    stdin.write_all(header.as_bytes()).is_ok()
        && stdin.write_all(body.as_bytes()).is_ok()
        && stdin.flush().is_ok()
}



fn line_col_to_byte_offset(text: &str, target_line: usize, target_col: usize) -> usize {
    let mut byte_idx = 0usize;
    for (ln_idx, raw_line) in text.split_inclusive('\n').enumerate() {
        if ln_idx == target_line {
            let line_no_nl = raw_line.trim_end_matches(['\r', '\n']);
            let mut col = 0usize;
            for (b_off, ch) in line_no_nl.char_indices() {
                if col >= target_col {
                    return byte_idx + b_off;
                }
                col += ch.len_utf16();
            }
            return byte_idx + line_no_nl.len();
        }
        byte_idx += raw_line.len();
    }
    text.len()
}

/// Wendet eine Liste von LSP-TextEdits sauber von hinten nach vorne auf `content` an.
pub fn apply_text_edits(content: &str, edits: &[crate::lsp::LspTextEdit]) -> String {
    if edits.is_empty() {
        return content.to_string();
    }
    let mut sorted = edits.to_vec();
    sorted.sort_by(|a, b| {
        b.start_line
            .cmp(&a.start_line)
            .then_with(|| b.start_col.cmp(&a.start_col))
            .then_with(|| b.end_line.cmp(&a.end_line))
            .then_with(|| b.end_col.cmp(&a.end_col))
    });
    let mut out = content.to_string();
    for e in sorted {
        let start = line_col_to_byte_offset(&out, e.start_line, e.start_col);
        let end = line_col_to_byte_offset(&out, e.end_line, e.end_col).max(start);
        if start <= out.len() && end <= out.len() {
            out.replace_range(start..end, &e.new_text);
        }
    }
    out
}

pub(super) fn parse_text_edits(val: &Value) -> Vec<crate::lsp::LspTextEdit> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(range) = item.get("range") else { continue };
        let Some(new_text) = item.get("newText").and_then(|v| v.as_str()) else { continue };
        let start_line = range.pointer("/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let start_col = range.pointer("/start/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let end_line = range.pointer("/end/line").and_then(|v| v.as_u64()).unwrap_or(start_line as u64) as usize;
        let end_col = range.pointer("/end/character").and_then(|v| v.as_u64()).unwrap_or(start_col as u64) as usize;
        out.push(crate::lsp::LspTextEdit {
            start_line,
            start_col,
            end_line,
            end_col,
            new_text: new_text.to_string(),
        });
    }
    out
}

pub(super) fn parse_workspace_edit(val: &Value) -> std::collections::HashMap<PathBuf, Vec<crate::lsp::LspTextEdit>> {
    let mut map: std::collections::HashMap<PathBuf, Vec<crate::lsp::LspTextEdit>> =
        std::collections::HashMap::new();
    if let Some(changes) = val.get("changes").and_then(|v| v.as_object()) {
        for (uri, edits_val) in changes {
            if let Some(path) = uri_to_path(uri) {
                let edits = parse_text_edits(edits_val);
                if !edits.is_empty() {
                    map.entry(path).or_default().extend(edits);
                }
            }
        }
    }
    if let Some(doc_changes) = val.get("documentChanges").and_then(|v| v.as_array()) {
        for dc in doc_changes {
            if let (Some(uri), Some(edits_val)) = (
                dc.pointer("/textDocument/uri").and_then(|v| v.as_str()),
                dc.get("edits"),
            ) {
                if let Some(path) = uri_to_path(uri) {
                    let edits = parse_text_edits(edits_val);
                    if !edits.is_empty() {
                        map.entry(path).or_default().extend(edits);
                    }
                }
            }
        }
    }
    map
}

pub(super) fn parse_references_result(val: &Value) -> Vec<(PathBuf, usize, usize)> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for loc in arr {
        let Some(uri) = loc.get("uri").and_then(|v| v.as_str()) else { continue };
        let Some(path) = uri_to_path(uri) else { continue };
        let ln = loc.pointer("/range/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
        let col = loc.pointer("/range/start/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
        out.push((path, ln, col));
    }
    out
}

pub(super) fn parse_code_actions_result(val: &Value) -> Vec<crate::lsp::LspCodeAction> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let Some(title) = item.get("title").and_then(|v| v.as_str()) else { continue };
        if let Some(edit_val) = item.get("edit") {
            let edits = parse_workspace_edit(edit_val);
            if !edits.is_empty() {
                out.push(crate::lsp::LspCodeAction {
                    title: title.to_string(),
                    edits,
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod lsp_edit_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn applies_multiple_lsp_text_edits_in_reverse_order() {
        let src = "fn old_name() {\n    old_name();\n}\n";
        let edits = vec![
            crate::lsp::LspTextEdit {
                start_line: 0,
                start_col: 3,
                end_line: 0,
                end_col: 11,
                new_text: "new_fn".into(),
            },
            crate::lsp::LspTextEdit {
                start_line: 1,
                start_col: 4,
                end_line: 1,
                end_col: 12,
                new_text: "new_fn".into(),
            },
        ];
        assert_eq!(
            apply_text_edits(src, &edits),
            "fn new_fn() {\n    new_fn();\n}\n"
        );
    }

    #[test]
    fn parses_workspace_edit_and_code_actions() {
        let we = json!({
            "documentChanges": [{
                "textDocument": { "uri": "file:///tmp/demo.rs" },
                "edits": [{
                    "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 3 } },
                    "newText": "pub"
                }]
            }]
        });
        let map = parse_workspace_edit(&we);
        assert_eq!(map.len(), 1);

        let actions = json!([{ "title": "Make pub", "edit": we }]);
        let parsed = parse_code_actions_result(&actions);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].title, "Make pub");
    }
}

#[cfg(test)]
#[path = "protocol_uri_tests.rs"]
mod protocol_uri_tests;
