use std::collections::HashMap;
use std::io::BufReader;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui;
use serde_json::json;

use crate::completions::{detect_language, language_slug};

use crate::lsp::*;
use crate::lsp::protocol::*;
use crate::lsp::servers::*;


fn is_server_dead(h: &mut LspServerHandle) -> bool {
    if let Ok(Some(_)) = h.child.try_wait() {
        return true;
    }
    h.shared.lock().map(|st| st.reader_closed).unwrap_or(false)
}

impl LspClient {
    pub(super) fn ensure_server(
        &mut self,
        slug: &str,
        workspace_root: Option<&Path>,
        ctx: Option<&egui::Context>,
    ) -> Option<&mut LspServerHandle> {
        let mut needs_respawn = false;
        if let Some(ServerSlot::Running(h)) = self.servers.get_mut(slug) {
            if is_server_dead(h) {
                needs_respawn = true;
            }
        }
        if needs_respawn && !crate::ui::settings::live::lsp_auto_recovery_live() {
            self.servers.remove(slug);
            self.servers.insert(
                slug.to_string(),
                ServerSlot::Unavailable("LSP-Server abgestürzt (Auto-Recovery deaktiviert)".to_string()),
            );
            return None;
        }
        if needs_respawn {
            self.servers.remove(slug);
            let now = Instant::now();
            let entry = self.restart_counts.entry(slug.to_string()).or_insert((0, now));
            if now.duration_since(entry.1) > Duration::from_secs(60) {
                *entry = (0, now);
            }
            if entry.0 >= 3 {
                self.servers.insert(
                    slug.to_string(),
                    ServerSlot::Unavailable(
                        "LSP-Server mehrfach abgestürzt (Auto-Recovery pausiert)".to_string(),
                    ),
                );
                return None;
            }
            let backoff = Duration::from_secs(1 << entry.0);
            if entry.0 > 0 && now.duration_since(entry.1) < backoff {
                return None;
            }
            entry.0 += 1;
            entry.1 = now;
            self.last_recovery_notice = Some(format!(
                "LSP '{}' neu gestartet (Versuch {}/3)",
                slug, entry.0
            ));
        }

        if !self.servers.contains_key(slug) {
            let Some(spec) = server_spec_for_slug(slug) else {
                self.servers.insert(
                    slug.to_string(),
                    ServerSlot::Unavailable(
                        "No LSP profile / Kein LSP-Profil hinterlegt (JSON library active / JSON-Library aktiv)"
                            .to_string(),
                    ),
                );
                return None;
            };

            let remote_cfg = super::super::remote::load_remote_config(workspace_root);
            let mut spawned: Option<(String, Child)> = None;
            for (bin, args) in spec.commands {
                let mut cmd = if let Some(ref rcfg) = remote_cfg {
                    super::super::remote::build_ssh_lsp_command(rcfg, bin, args)
                } else {
                    let mut c = Command::new(bin);
                    c.args(*args)
                        .stdin(Stdio::piped())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::null());
                    if let Some(ws) = workspace_root {
                        c.current_dir(ws);
                    }
                    c
                };
                if let Ok(child) = cmd.spawn() {
                    let label = match &remote_cfg {
                        Some(rcfg) => format!("{}@{}", bin, rcfg.host),
                        None => (*bin).to_string(),
                    };
                    spawned = Some((label, child));
                    break;
                }
            }

            let Some((bin_name, mut child)) = spawned else {
                let bins: Vec<&str> = spec.commands.iter().map(|(b, _)| *b).collect();
                self.servers.insert(
                    slug.to_string(),
                    ServerSlot::Unavailable(format!(
                        "{} not found / nicht installiert ({}) — JSON fallback active",
                        spec.display_name,
                        bins.join(", ")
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
                                } else if id == st.pending_format_id {
                                    let edits = parse_text_edits(result);
                                    if !edits.is_empty() {
                                        if let Some(p) = st.pending_format_path.clone() {
                                            st.format_edits = Some((p, edits));
                                        }
                                    }
                                } else if id == st.pending_rename_id {
                                    let map = parse_workspace_edit(result);
                                    if !map.is_empty() {
                                        st.rename_edits = Some(map);
                                    }
                                } else if id == st.pending_refs_id {
                                    st.references_result = Some(parse_references_result(result));
                                } else if id == st.pending_impl_id {
                                    st.implementations_result = Some(parse_references_result(result));
                                } else if id == st.pending_actions_id {
                                    st.code_actions_result = Some(parse_code_actions_result(result));
                                } else if id == st.pending_doc_symbols_id {
                                    st.doc_symbols_uri = st.pending_doc_symbols_uri.clone();
                                    st.doc_symbols = super::features::parse_document_symbols(result);
                                } else if id == st.pending_sig_help_id {
                                    st.sig_help = super::features::parse_signature_help(result);
                                } else if id == st.pending_inlay_id {
                                    st.inlay_hints_uri = st.pending_inlay_uri.clone();
                                    st.inlay_hints = super::features::parse_inlay_hints(result);
                                }
                            }
                            if let Some(c) = &ctx_opt {
                                c.request_repaint();
                            }
                        }
                    }
                }
                if let Ok(mut st) = shared_reader.lock() {
                    st.reader_closed = true;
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
                            },
                            "documentSymbol": {
                                "hierarchicalDocumentSymbolSupport": true
                            },
                            "signatureHelp": {
                                "signatureInformation": {
                                    "parameterInformation": {
                                        "labelOffsetSupport": false
                                    }
                                }
                            },
                            "inlayHint": {}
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


    pub fn restart_server(&mut self, slug: &str) {
        self.servers.remove(slug);
        self.restart_counts.remove(slug);
    }

    pub fn take_recovery_notice(&mut self) -> Option<String> {
        self.last_recovery_notice.take()
    }

    pub fn poll(&mut self) {
        let mut collected = Vec::new();
        let mut any_running = false;
        for slot in self.servers.values_mut() {
            if let ServerSlot::Running(h) = slot {
                if !is_server_dead(h) {
                    any_running = true;
                }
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

}

#[cfg(test)]
mod lifecycle_recovery_tests {
    use super::*;

    #[test]
    fn restart_server_clears_slot_and_recovery_notice() {
        let mut client = LspClient {
            last_recovery_notice: Some("restarted".to_string()),
            ..Default::default()
        };
        assert_eq!(client.take_recovery_notice().as_deref(), Some("restarted"));
        assert!(client.take_recovery_notice().is_none());
        client.restart_server("rust");
        assert!(!client.active);
    }
}
