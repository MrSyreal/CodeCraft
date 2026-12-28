use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui;
use serde_json::json;

use crate::completions::language_slug;

use crate::lsp::*;
use crate::lsp::protocol::*;

fn sync_doc_before_request(server: &mut LspServerHandle, uri: &str, content: &str) {
    let h = hash_content(content);
    match server.opened_docs.get(uri).copied() {
        None => {
            let notif = json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didOpen",
                "params": {
                    "textDocument": {
                        "uri": uri,
                        "languageId": server.lsp_lang_id,
                        "version": 1,
                        "text": content
                    }
                }
            });
            let _ = write_lsp_message(&mut server.stdin, &notif);
            server.opened_docs.insert(uri.to_string(), (1, h));
        }
        Some((ver, old_h)) if old_h != h => {
            let next_ver = ver + 1;
            let notif = json!({
                "jsonrpc": "2.0",
                "method": "textDocument/didChange",
                "params": {
                    "textDocument": { "uri": uri, "version": next_ver },
                    "contentChanges": [{ "text": content }]
                }
            });
            let _ = write_lsp_message(&mut server.stdin, &notif);
            server.opened_docs.insert(uri.to_string(), (next_ver, h));
        }
        _ => {}
    }
}

impl LspClient {
    pub fn request_formatting(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        sync_doc_before_request(server, &uri, content);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_format_id = req_id;
            st.pending_format_path = Some(path.to_path_buf());
            st.format_edits = None;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/formatting",
            "params": {
                "textDocument": { "uri": uri },
                "options": { "tabSize": 4, "insertSpaces": true }
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn take_formatting(&self, lang: &str) -> Option<(PathBuf, Vec<LspTextEdit>)> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.format_edits.take();
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn request_rename(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
        line_1based: usize,
        col_1based: usize,
        new_name: &str,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        sync_doc_before_request(server, &uri, content);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_rename_id = req_id;
            st.rename_edits = None;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/rename",
            "params": {
                "textDocument": { "uri": uri },
                "position": {
                    "line": line_1based.saturating_sub(1),
                    "character": col_1based.saturating_sub(1)
                },
                "newName": new_name
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn take_rename(&self, lang: &str) -> Option<HashMap<PathBuf, Vec<LspTextEdit>>> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.rename_edits.take();
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn request_references(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        sync_doc_before_request(server, &uri, content);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_refs_id = req_id;
            st.references_result = None;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/references",
            "params": {
                "textDocument": { "uri": uri },
                "position": {
                    "line": line_1based.saturating_sub(1),
                    "character": col_1based.saturating_sub(1)
                },
                "context": { "includeDeclaration": true }
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn take_references(&self, lang: &str) -> Option<Vec<(PathBuf, usize, usize)>> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.references_result.take();
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn request_code_actions(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        sync_doc_before_request(server, &uri, content);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_actions_id = req_id;
            st.code_actions_result = None;
        }
        let ln = line_1based.saturating_sub(1);
        let ch = col_1based.saturating_sub(1);
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/codeAction",
            "params": {
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": ln, "character": ch },
                    "end": { "line": ln, "character": ch }
                },
                "context": { "diagnostics": [] }
            }
        });
        let _ = write_lsp_message(&mut server.stdin, &req);
    }

    pub fn take_code_actions(&self, lang: &str) -> Option<Vec<LspCodeAction>> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.code_actions_result.take();
            }
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    pub fn request_implementations(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return };
        let uri = path_to_uri(path);
        sync_doc_before_request(server, &uri, content);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_impl_id = req_id;
            st.implementations_result = None;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/implementation",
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

    pub fn take_implementations(&self, lang: &str) -> Option<Vec<(PathBuf, usize, usize)>> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.implementations_result.take();
            }
        }
        None
    }
}
