use std::path::Path;

use eframe::egui;
use serde_json::json;

use crate::completions::{language_slug, CompletionItem};

use crate::lsp::*;
use crate::lsp::protocol::*;


impl LspClient {
    #[allow(clippy::too_many_arguments)]
    pub fn sync_and_complete(
        &mut self,
        ctx: &egui::Context,
        lang: &str,
        workspace_root: Option<&Path>,
        file_path: Option<&Path>,
        content: &str,
        line_1based: usize,
        col_1based: usize,
        should_request: bool,
    ) -> Vec<CompletionItem> {
        let Some(path) = file_path else {
            return Vec::new();
        };
        let slug = language_slug(lang);
        let Some(server) = self.ensure_server(slug, workspace_root, Some(ctx)) else {
            return Vec::new();
        };

        let uri = path_to_uri(path);
        let content_hash = hash_content(content);

        if let Some((ver, prev_hash)) = server.opened_docs.get_mut(&uri) {
            if *prev_hash != content_hash {
                *ver += 1;
                *prev_hash = content_hash;
                let notif = json!({
                    "jsonrpc": "2.0",
                    "method": "textDocument/didChange",
                    "params": {
                        "textDocument": { "uri": uri, "version": *ver },
                        "contentChanges": [{ "text": content }]
                    }
                });
                let _ = write_lsp_message(&mut server.stdin, &notif);
            }
        } else {
            server.opened_docs.insert(uri.clone(), (1, content_hash));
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
        }

        let line0 = line_1based.saturating_sub(1);
        let col0 = col_1based.saturating_sub(1);

        if should_request {
            let key = (uri.clone(), line0, col0, content_hash);
            if server.last_req.as_ref() != Some(&key) {
                server.last_req = Some(key);
                let req_id = server.next_id;
                server.next_id += 1;
                if let Ok(mut st) = server.shared.lock() {
                    st.pending_completion_id = req_id;
                    st.pending_completion_uri = uri.clone();
                }
                let req = json!({
                    "jsonrpc": "2.0",
                    "id": req_id,
                    "method": "textDocument/completion",
                    "params": {
                        "textDocument": { "uri": uri },
                        "position": { "line": line0, "character": col0 }
                    }
                });
                let _ = write_lsp_message(&mut server.stdin, &req);
            }
        }

        if let Ok(st) = server.shared.lock() {
            if st.completions_uri == uri {
                return st.completions.clone();
            }
        }
        Vec::new()
    }

}
