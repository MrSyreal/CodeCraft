use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use eframe::egui;
use serde_json::{json, Value};

use crate::completions::{detect_language, language_slug, CompletionItem, CompletionKind};

struct ServerSpec {
    display_name: &'static str,
    commands: &'static [(&'static str, &'static [&'static str])],
    lsp_lang_id: &'static str,
}

fn server_spec_for_slug(slug: &str) -> Option<ServerSpec> {
    Some(match slug {
        "rust" => ServerSpec {
            display_name: "rust-analyzer",
            commands: &[("rust-analyzer", &[])],
            lsp_lang_id: "rust",
        },
        "python" => ServerSpec {
            display_name: "pyright / pylsp",
            commands: &[
                ("pyright-langserver", &["--stdio"]),
                ("basedpyright-langserver", &["--stdio"]),
                ("pylsp", &[]),
            ],
            lsp_lang_id: "python",
        },
        "c" => ServerSpec {
            display_name: "clangd",
            commands: &[("clangd", &[])],
            lsp_lang_id: "c",
        },
        "cpp" => ServerSpec {
            display_name: "clangd",
            commands: &[("clangd", &[])],
            lsp_lang_id: "cpp",
        },
        "javascript" | "jsx" => ServerSpec {
            display_name: "typescript-language-server",
            commands: &[("typescript-language-server", &["--stdio"])],
            lsp_lang_id: "javascript",
        },
        "typescript" | "tsx" => ServerSpec {
            display_name: "typescript-language-server",
            commands: &[("typescript-language-server", &["--stdio"])],
            lsp_lang_id: "typescript",
        },
        "go" => ServerSpec {
            display_name: "gopls",
            commands: &[("gopls", &[])],
            lsp_lang_id: "go",
        },
        "zig" => ServerSpec {
            display_name: "zls",
            commands: &[("zls", &[])],
            lsp_lang_id: "zig",
        },
        "lua" => ServerSpec {
            display_name: "lua-language-server",
            commands: &[("lua-language-server", &[])],
            lsp_lang_id: "lua",
        },
        "bash" | "zsh" => ServerSpec {
            display_name: "bash-language-server",
            commands: &[("bash-language-server", &["start"])],
            lsp_lang_id: "shellscript",
        },
        "html" => ServerSpec {
            display_name: "vscode-html-language-server",
            commands: &[("vscode-html-language-server", &["--stdio"])],
            lsp_lang_id: "html",
        },
        "css" | "scss" | "less" => ServerSpec {
            display_name: "vscode-css-language-server",
            commands: &[("vscode-css-language-server", &["--stdio"])],
            lsp_lang_id: "css",
        },
        "json" | "jsonc" => ServerSpec {
            display_name: "vscode-json-language-server",
            commands: &[("vscode-json-language-server", &["--stdio"])],
            lsp_lang_id: "json",
        },
        _ => return None,
    })
}

fn path_to_uri(path: &Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    format!("file://{}", abs.to_string_lossy())
}

fn hash_content(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn clean_lsp_snippet(raw: &str) -> String {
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

fn map_lsp_kind(kind: u64) -> CompletionKind {
    match kind {
        2 | 3 | 4 => CompletionKind::Function,
        7 | 8 | 9 | 13 | 22 | 25 => CompletionKind::Type,
        14 => CompletionKind::Keyword,
        15 => CompletionKind::Snippet,
        _ => CompletionKind::Variable,
    }
}

fn parse_completion_result(result: &Value) -> Vec<CompletionItem> {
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


fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let raw = uri.strip_prefix("file://")?;
    Some(PathBuf::from(raw.replace("%20", " ")))
}

fn parse_hover_result(result: &Value) -> Option<String> {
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

fn parse_definition_result(result: &Value) -> Option<(PathBuf, usize, usize)> {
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

fn read_lsp_message<R: BufRead>(reader: &mut R) -> Option<Value> {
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

fn write_lsp_message(stdin: &mut ChildStdin, payload: &Value) -> bool {
    let Ok(body) = serde_json::to_string(payload) else {
        return false;
    };
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    stdin.write_all(header.as_bytes()).is_ok()
        && stdin.write_all(body.as_bytes()).is_ok()
        && stdin.flush().is_ok()
}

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

impl LspClient {
    fn ensure_server(
        &mut self,
        slug: &str,
        workspace_root: Option<&Path>,
        ctx: Option<&egui::Context>,
    ) -> Option<&mut LspServerHandle> {
        if !self.servers.contains_key(slug) {
            let Some(spec) = server_spec_for_slug(slug) else {
                self.servers.insert(
                    slug.to_string(),
                    ServerSlot::Unavailable("Kein LSP-Profil hinterlegt (JSON-Library aktiv)".to_string()),
                );
                return None;
            };

            let mut spawned: Option<(String, Child)> = None;
            for (bin, args) in spec.commands {
                let mut cmd = Command::new(bin);
                cmd.args(*args)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::null());
                if let Some(ws) = workspace_root {
                    cmd.current_dir(ws);
                }
                if let Ok(child) = cmd.spawn() {
                    spawned = Some(((*bin).to_string(), child));
                    break;
                }
            }

            let Some((bin_name, mut child)) = spawned else {
                self.servers.insert(
                    slug.to_string(),
                    ServerSlot::Unavailable(format!(
                        "{} nicht installiert (JSON-Library aktiv)",
                        spec.display_name
                    )),
                );
                return None;
            };

            let Some(mut stdin) = child.stdin.take() else {
                let _ = child.kill();
                return None;
            };
            let Some(stdout) = child.stdout.take() else {
                let _ = child.kill();
                return None;
            };

            let shared = Arc::new(Mutex::new(LspSharedState::default()));
            let shared_reader = Arc::clone(&shared);
            let ctx_opt = ctx.cloned();

            thread::spawn(move || {
                let mut reader = BufReader::new(stdout);
                while let Some(msg) = read_lsp_message(&mut reader) {
                    if let Some(method) = msg.get("method").and_then(|v| v.as_str()) {
                        if method == "textDocument/publishDiagnostics" {
                            if let Some(params) = msg.get("params") {
                                if let (Some(uri), Some(diags)) = (
                                    params.get("uri").and_then(|v| v.as_str()),
                                    params.get("diagnostics").and_then(|v| v.as_array()),
                                ) {
                                    let file_short = uri.rsplit('/').next().unwrap_or(uri);
                                    let mut errs = 0usize;
                                    let mut warns = 0usize;
                                    let mut lines = Vec::new();
                                    let mut entries = Vec::new();
                                    for d in diags {
                                        let sev = match d.get("severity").and_then(|v| v.as_u64()) {
                                            Some(1) => {
                                                errs += 1;
                                                "Fehler"
                                            }
                                            Some(2) => {
                                                warns += 1;
                                                "Warnung"
                                            }
                                            _ => "Info",
                                        };
                                        let ln = d
                                            .pointer("/range/start/line")
                                            .and_then(|v| v.as_u64())
                                            .unwrap_or(0)
                                            + 1;
                                        let text = d
                                            .get("message")
                                            .and_then(|v| v.as_str())
                                            .unwrap_or("")
                                            .lines()
                                            .next()
                                            .unwrap_or("");
                                        let sev_code = d.get("severity").and_then(|v| v.as_u64()).unwrap_or(3);
                                        entries.push((ln as usize, sev_code, text.to_string()));
                                        lines.push(format!("Zeile {}: [{}] {} ({})", ln, sev, text, file_short));
                                    }
                                    if let Ok(mut st) = shared_reader.lock() {
                                        st.diagnostics.insert(uri.to_string(), (errs, warns));
                                        st.diagnostic_messages.insert(uri.to_string(), lines);
                                        st.diagnostic_entries.insert(uri.to_string(), entries);
                                    }
                                    if let Some(c) = &ctx_opt {
                                        c.request_repaint();
                                    }
                                }
                            }
                        }
                    } else if let Some(id) = msg.get("id").and_then(|v| v.as_u64()) {
                        if id == 1 {
                            if let Ok(mut st) = shared_reader.lock() {
                                st.initialized = true;
                            }
                            if let Some(c) = &ctx_opt {
                                c.request_repaint();
                            }
                        } else if let Some(result) = msg.get("result") {
                            if let Ok(mut st) = shared_reader.lock() {
                                if id == st.pending_completion_id {
                                    st.completions_uri = st.pending_completion_uri.clone();
                                    st.completions = parse_completion_result(result);
                                } else if id == st.pending_hover_id {
                                    st.hover_text = parse_hover_result(result);
                                } else if id == st.pending_def_id {
                                    st.definition_target = parse_definition_result(result);
                                }
                            }
                            if let Some(c) = &ctx_opt {
                                c.request_repaint();
                            }
                        }
                    }
                }
            });

            let root_uri = workspace_root.map(path_to_uri);
            let init_req = json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "initialize",
                "params": {
                    "processId": std::process::id(),
                    "rootUri": root_uri,
                    "capabilities": {
                        "textDocument": {
                            "completion": {
                                "completionItem": {
                                    "snippetSupport": false
                                }
                            }
                        }
                    }
                }
            });
            let _ = write_lsp_message(&mut stdin, &init_req);
            let initialized_notif = json!({
                "jsonrpc": "2.0",
                "method": "initialized",
                "params": {}
            });
            let _ = write_lsp_message(&mut stdin, &initialized_notif);

            self.language = bin_name.clone();
            self.active = true;
            self.servers.insert(
                slug.to_string(),
                ServerSlot::Running(LspServerHandle {
                    server_name: bin_name,
                    lsp_lang_id: spec.lsp_lang_id,
                    child,
                    stdin,
                    next_id: 2,
                    opened_docs: HashMap::new(),
                    last_req: None,
                    shared,
                }),
            );
        }

        match self.servers.get_mut(slug) {
            Some(ServerSlot::Running(h)) => Some(h),
            _ => None,
        }
    }

    pub fn start_for_file(&mut self, file: &Path, workspace: &Path) {
        let lang = detect_language(None, Some(file), "");
        let slug = language_slug(&lang);
        if let Some(h) = self.ensure_server(slug, Some(workspace), None) {
            self.language = h.server_name.clone();
            self.active = true;
        }
    }

    pub fn poll(&mut self) {
        let mut collected = Vec::new();
        let mut any_running = false;
        for slot in self.servers.values() {
            if let ServerSlot::Running(h) = slot {
                any_running = true;
                if let Ok(st) = h.shared.lock() {
                    for msgs in st.diagnostic_messages.values() {
                        collected.extend(msgs.iter().cloned());
                    }
                }
            }
        }
        self.active = any_running;
        self.diagnostics = collected;
    }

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
