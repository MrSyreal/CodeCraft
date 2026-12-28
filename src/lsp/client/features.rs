use std::path::Path;

use eframe::egui;
use serde_json::{json, Value};

use crate::completions::language_slug;
use crate::lsp::protocol::{path_to_uri, write_lsp_message};
use crate::lsp::{LspClient, LspDocumentSymbol, LspInlayHint, ServerSlot};

fn symbol_kind_tag(kind: u64) -> &'static str {
    match kind {
        2 | 3 => "mod",
        5 => "cls",
        6 => "mth",
        9 => "ctor",
        10 => "enum",
        11 => "iface",
        12 => "fn",
        14 => "const",
        23 => "struct",
        26 => "type",
        _ => "sym",
    }
}

pub(super) fn parse_document_symbols(val: &Value) -> Vec<LspDocumentSymbol> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    fn visit(items: &[Value], depth: usize, out: &mut Vec<LspDocumentSymbol>) {
        for item in items {
            let Some(name) = item.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let kind = symbol_kind_tag(item.get("kind").and_then(|v| v.as_u64()).unwrap_or(0));
            let pos = item
                .pointer("/selectionRange/start")
                .or_else(|| item.pointer("/range/start"))
                .or_else(|| item.pointer("/location/range/start"));
            let line_1based = pos.and_then(|p| p.get("line")).and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
            let col_1based = pos.and_then(|p| p.get("character")).and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
            out.push(LspDocumentSymbol {
                name: name.to_string(),
                kind,
                line_1based,
                col_1based,
                depth,
            });
            if let Some(children) = item.get("children").and_then(|v| v.as_array()) {
                if depth < 4 {
                    visit(children, depth + 1, out);
                }
            }
        }
    }
    visit(arr, 0, &mut out);
    out
}

pub(super) fn parse_signature_help(val: &Value) -> Option<String> {
    let sigs = val.get("signatures").and_then(|v| v.as_array())?;
    if sigs.is_empty() {
        return None;
    }
    let active_idx = val.get("activeSignature").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let sig = sigs.get(active_idx).or_else(|| sigs.first())?;
    let label = sig.get("label").and_then(|v| v.as_str())?.trim();
    if label.is_empty() {
        return None;
    }
    let param_idx = sig
        .get("activeParameter")
        .or_else(|| val.get("activeParameter"))
        .and_then(|v| v.as_u64())
        .map(|n| n as usize);
    let active_param = param_idx.and_then(|idx| {
        let p = sig.get("parameters")?.as_array()?.get(idx)?;
        match p.get("label")? {
            Value::String(s) => Some(s.trim().to_string()),
            Value::Array(pair) if pair.len() == 2 => {
                let s = pair[0].as_u64()? as usize;
                let e = pair[1].as_u64()? as usize;
                let utf16: Vec<u16> = label.encode_utf16().collect();
                (s < e && e <= utf16.len()).then(|| String::from_utf16_lossy(&utf16[s..e]))
            }
            _ => None,
        }
    });
    match active_param {
        Some(p) if !p.is_empty() => Some(format!("{}  [{}]", label, p)),
        _ => Some(label.to_string()),
    }
}

pub(super) fn parse_inlay_hints(val: &Value) -> Vec<LspInlayHint> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in arr {
        let line_1based = item.pointer("/position/line").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
        let col_1based = item.pointer("/position/character").and_then(|v| v.as_u64()).unwrap_or(0) as usize + 1;
        let label = match item.get("label") {
            Some(Value::String(s)) => s.trim().to_string(),
            Some(Value::Array(parts)) => parts
                .iter()
                .filter_map(|p| p.get("value").and_then(|v| v.as_str()))
                .collect::<String>()
                .trim()
                .to_string(),
            _ => String::new(),
        };
        if !label.is_empty() {
            out.push(LspInlayHint {
                line_1based,
                col_1based,
                label,
            });
        }
    }
    out.sort_by_key(|h| (h.line_1based, h.col_1based));
    out
}

impl LspClient {
    pub fn request_document_symbols(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        if !server.opened_docs.contains_key(&uri) {
            return;
        }
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_doc_symbols_id = req_id;
            st.pending_doc_symbols_uri = uri.clone();
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/documentSymbol",
            "params": { "textDocument": { "uri": uri } }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn current_document_symbols(&self, lang: &str, file_path: Option<&Path>) -> Vec<LspDocumentSymbol> {
        let Some(path) = file_path else { return Vec::new() };
        let slug = language_slug(lang);
        let want_uri = path_to_uri(path);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(st) = h.shared.lock() {
                if st.doc_symbols_uri == want_uri {
                    return st.doc_symbols.clone();
                }
            }
        }
        Vec::new()
    }

    pub fn request_signature_help(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        if !server.opened_docs.contains_key(&uri) {
            return;
        }
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_sig_help_id = req_id;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/signatureHelp",
            "params": {
                "textDocument": { "uri": uri },
                "position": {
                    "line": line_1based.saturating_sub(1),
                    "character": col_1based.saturating_sub(1)
                }
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn current_signature_help(&self, lang: &str) -> Option<String> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(st) = h.shared.lock() {
                return st.sig_help.clone();
            }
        }
        None
    }

    pub fn clear_signature_help(&self, lang: &str) {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                st.sig_help = None;
            }
        }
    }

    pub fn request_inlay_hints(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        total_lines: usize,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        if !server.opened_docs.contains_key(&uri) {
            return;
        }
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_inlay_id = req_id;
            st.pending_inlay_uri = uri.clone();
        }
        let end_line = total_lines.min(5_000);
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/inlayHint",
            "params": {
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": end_line, "character": 0 }
                }
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn current_inlay_hints(&self, lang: &str, file_path: Option<&Path>) -> Vec<LspInlayHint> {
        let Some(path) = file_path else { return Vec::new() };
        let slug = language_slug(lang);
        let want_uri = path_to_uri(path);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(st) = h.shared.lock() {
                if st.inlay_hints_uri == want_uri {
                    return st.inlay_hints.clone();
                }
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hierarchical_document_symbols() {
        let raw = json!([{
            "name": "App",
            "kind": 23,
            "range": { "start": { "line": 2, "character": 0 } },
            "selectionRange": { "start": { "line": 2, "character": 7 } },
            "children": [{
                "name": "run",
                "kind": 6,
                "selectionRange": { "start": { "line": 5, "character": 4 } }
            }]
        }]);
        let syms = parse_document_symbols(&raw);
        assert_eq!(syms.len(), 2);
        assert_eq!(syms[0].kind, "struct");
        assert_eq!(syms[0].line_1based, 3);
        assert_eq!(syms[0].col_1based, 8);
        assert_eq!(syms[1].depth, 1);
        assert_eq!(syms[1].name, "run");
    }

    #[test]
    fn parses_flat_symbol_information() {
        let raw = json!([{
            "name": "helper",
            "kind": 12,
            "location": { "range": { "start": { "line": 9, "character": 3 } } }
        }]);
        let syms = parse_document_symbols(&raw);
        assert_eq!(syms.len(), 1);
        assert_eq!(syms[0].kind, "fn");
        assert_eq!(syms[0].line_1based, 10);
        assert_eq!(syms[0].col_1based, 4);
    }

    #[test]
    fn parses_signature_help_with_offsets_and_strings() {
        let raw = json!({
            "activeSignature": 0,
            "activeParameter": 1,
            "signatures": [{
                "label": "fn add(a: i32, b: i32) -> i32",
                "parameters": [{ "label": "a: i32" }, { "label": [15, 21] }]
            }]
        });
        assert_eq!(
            parse_signature_help(&raw).as_deref(),
            Some("fn add(a: i32, b: i32) -> i32  [b: i32]")
        );
    }

    #[test]
    fn parses_inlay_hints_string_and_parts() {
        let raw = json!([
            { "position": { "line": 4, "character": 8 }, "label": ": usize" },
            { "position": { "line": 2, "character": 12 }, "label": [{ "value": "msg: " }, { "value": "&str" }] }
        ]);
        let hints = parse_inlay_hints(&raw);
        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].line_1based, 3);
        assert_eq!(hints[0].label, "msg: &str");
        assert_eq!(hints[1].line_1based, 5);
        assert_eq!(hints[1].label, ": usize");
    }
}
