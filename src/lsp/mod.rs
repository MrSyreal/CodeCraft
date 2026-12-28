use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, ChildStdin};
use std::sync::{Arc, Mutex};
use std::time::Instant;


use crate::completions::CompletionItem;


mod client;
mod protocol;
pub mod remote;
mod servers;

pub use protocol::apply_text_edits;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspTextEdit {
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub new_text: String,
}

#[derive(Clone, Debug)]
pub struct LspCodeAction {
    pub title: String,
    pub edits: HashMap<PathBuf, Vec<LspTextEdit>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspDocumentSymbol {
    pub name: String,
    pub kind: &'static str,
    pub line_1based: usize,
    pub col_1based: usize,
    pub depth: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LspInlayHint {
    pub line_1based: usize,
    pub col_1based: usize,
    pub label: String,
}

#[derive(Default)]
struct LspSharedState {
    initialized: bool,
    reader_closed: bool,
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
    pending_format_id: u64,
    pending_format_path: Option<PathBuf>,
    format_edits: Option<(PathBuf, Vec<LspTextEdit>)>,
    pending_rename_id: u64,
    rename_edits: Option<HashMap<PathBuf, Vec<LspTextEdit>>>,
    pending_refs_id: u64,
    references_result: Option<Vec<(PathBuf, usize, usize)>>,
    pending_impl_id: u64,
    implementations_result: Option<Vec<(PathBuf, usize, usize)>>,
    pending_actions_id: u64,
    code_actions_result: Option<Vec<LspCodeAction>>,
    pending_doc_symbols_id: u64,
    pending_doc_symbols_uri: String,
    doc_symbols_uri: String,
    doc_symbols: Vec<LspDocumentSymbol>,
    pending_sig_help_id: u64,
    sig_help: Option<String>,
    pending_inlay_id: u64,
    pending_inlay_uri: String,
    inlay_hints_uri: String,
    inlay_hints: Vec<LspInlayHint>,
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
    restart_counts: HashMap<String, (u32, Instant)>,
    pub last_recovery_notice: Option<String>,
}

impl Default for LspClient {
    fn default() -> Self {
        Self {
            language: "keiner".to_string(),
            diagnostics: Vec::new(),
            active: false,
            servers: HashMap::new(),
            restart_counts: HashMap::new(),
            last_recovery_notice: None,
        }
    }
}

