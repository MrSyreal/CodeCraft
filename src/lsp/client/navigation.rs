use std::path::{Path, PathBuf};

use eframe::egui;
use serde_json::json;

use crate::completions::language_slug;

use crate::lsp::*;
use crate::lsp::protocol::*;


impl LspClient {
    pub fn request_hover(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return; };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return; };
        let uri = path_to_uri(path);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_hover_id = req_id;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/hover",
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

    pub fn current_hover(&self, lang: &str) -> Option<String> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(st) = h.shared.lock() {
                return st.hover_text.clone();
            }
        }
        None
    }

    pub fn clear_hover(&self, lang: &str) {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                st.hover_text = None;
            }
        }
    }

    #[allow(dead_code)]
    pub fn request_definition(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        line_1based: usize,
        col_1based: usize,
    ) {
        let Some(path) = file_path else { return; };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else { return; };
        let uri = path_to_uri(path);
        let req_id = server.next_id;
        server.next_id += 1;
        if let Ok(mut st) = server.shared.lock() {
            st.pending_def_id = req_id;
            st.definition_target = None;
        }
        let req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "textDocument/definition",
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

    #[allow(dead_code)]
    pub fn take_definition(&self, lang: &str) -> Option<(PathBuf, usize, usize)> {
        let slug = language_slug(lang);
        if let Some(ServerSlot::Running(h)) = self.servers.get(slug) {
            if let Ok(mut st) = h.shared.lock() {
                return st.definition_target.take();
            }
        }
        None
    }
}
