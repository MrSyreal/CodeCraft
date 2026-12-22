use std::path::Path;


use crate::completions::language_slug;

use crate::lsp::*;
use crate::lsp::protocol::*;
use crate::lsp::servers::*;


impl LspClient {
    pub fn diagnostic_counts(&self) -> (usize, usize) {
        let mut errs = 0usize;
        let mut warns = 0usize;
        for slot in self.servers.values() {
            if let ServerSlot::Running(h) = slot {
                if let Ok(st) = h.shared.lock() {
                    for &(e, w) in st.diagnostics.values() {
                        errs += e;
                        warns += w;
                    }
                }
            }
        }
        (errs, warns)
    }

    pub fn server_status(&self, lang: &str) -> String {
        let slug = language_slug(lang);
        match self.servers.get(slug) {
            Some(ServerSlot::Running(h)) => {
                let ready = h.shared.lock().map(|s| s.initialized).unwrap_or(false);
                if ready {
                    format!("{} (aktiv)", h.server_name)
                } else {
                    format!("{} (startet...)", h.server_name)
                }
            }
            Some(ServerSlot::Unavailable(reason)) => reason.clone(),
            None => server_spec_for_slug(slug)
                .map(|s| format!("{} (bereit)", s.display_name))
                .unwrap_or_else(|| "JSON-Library (lokal)".to_string()),
        }
    }

    pub fn diagnostics_for_file(&self, file_path: Option<&Path>) -> Vec<(usize, u64, String)> {
        let Some(path) = file_path else {
            return Vec::new();
        };
        let uri = path_to_uri(path);
        for slot in self.servers.values() {
            if let ServerSlot::Running(h) = slot {
                if let Ok(st) = h.shared.lock() {
                    if let Some(entries) = st.diagnostic_entries.get(&uri) {
                        return entries.clone();
                    }
                }
            }
        }
        Vec::new()
    }

}
