use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, ChildStdin};
use std::sync::{Arc, Mutex};


use crate::completions::CompletionItem;


mod client;
mod protocol;
mod servers;

#[derive(Default)]
struct LspSharedState {
    initialized: bool,
    pending_completion_id: u64,
    pending_completion_uri: String,
    completions_uri: String,
    completions: Vec<CompletionItem>,
    diagnostics: HashMap<String, (usize, usize)>,
    diagnostic_messages: HashMap<String, Vec<String>>,
    diagnostic_entries: HashMap<String, Vec<(usize, u64, String)>>,
    pending_hover_id: u64,
    hover_text: Option<String>,
    pending_def_id: u64,
    definition_target: Option<(PathBuf, usize, usize)>,
}

struct LspServerHandle {
    server_name: String,
    lsp_lang_id: &'static str,
    child: Child,
    stdin: ChildStdin,
    next_id: u64,
    opened_docs: HashMap<String, (i32, u64)>,
    last_req: Option<(String, usize, usize, u64)>,
    shared: Arc<Mutex<LspSharedState>>,
}

impl Drop for LspServerHandle {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

enum ServerSlot {
    Running(LspServerHandle),
    Unavailable(String),
}

pub struct LspClient {
    pub language: String,
    pub diagnostics: Vec<String>,
    pub active: bool,
    servers: HashMap<String, ServerSlot>,
}

impl Default for LspClient {
    fn default() -> Self {
        Self {
            language: "keiner".to_string(),
            diagnostics: Vec::new(),
            active: false,
            servers: HashMap::new(),
        }
    }
}

