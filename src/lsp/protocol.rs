use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::ChildStdin;

use serde_json::Value;

use crate::completions::{CompletionItem, CompletionKind};


pub(super) fn path_to_uri(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    format!("file://{}", abs.to_string_lossy())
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
        2 | 3 | 4 => CompletionKind::Function,
        7 | 8 | 9 | 13 | 22 | 25 => CompletionKind::Type,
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
    Some(PathBuf::from(raw.replace("%20", " ")))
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

