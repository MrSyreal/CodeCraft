use std::collections::{BTreeSet, HashMap};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::thread;
use serde_json::{json, Value};
use super::protocol::{handle_dap_incoming, read_dap_message, write_dap_message};
use super::resolve::{detect_adapter_for_file, resolve_debug_target};
use super::{DapClient, DapSharedState};

impl DapClient {
    pub fn is_running(&self) -> bool {
        self.shared.lock().map(|s| s.running).unwrap_or(false) && self.stdin.is_some()
    }

    fn send_request(&mut self, command: &str, args: Value) -> Option<u64> {
        let stdin = self.stdin.as_mut()?;
        let seq = self.next_seq;
        self.next_seq += 1;
        let payload = json!({
            "seq": seq,
            "type": "request",
            "command": command,
            "arguments": args
        });
        if write_dap_message(stdin, &payload) {
            Some(seq)
        } else {
            None
        }
    }

    pub fn start(
        &mut self,
        workspace: Option<&Path>,
        active_file: &Path,
        breakpoints: &HashMap<PathBuf, BTreeSet<usize>>,
    ) -> Result<String, String> {
        self.stop();
        let Some((adapter_label, bin, args)) = detect_adapter_for_file(active_file) else {
            return Err(
                "Kein DAP-Adapter (lldb-dap, codelldb, gdb, debugpy) für diesen Dateityp gefunden."
                    .into(),
            );
        };
        let target = resolve_debug_target(workspace, active_file);
        let ext = active_file
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        if ext == "rs" && target == active_file {
            return Err(
                "No compiled debug binary in target/debug/ (run `cargo build` first) / Kein Debug-Binary unter target/debug/ gefunden (erst `cargo build` ausführen)."
                    .into(),
            );
        }

        let mut cmd = Command::new(bin);
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        if let Some(ws) = workspace {
            cmd.current_dir(ws);
        }
        let mut child = cmd.spawn().map_err(|e| {
            format!(
                "DAP adapter '{}' failed to start ({}) — check PATH or launch.json / DAP-Adapter '{}' konnte nicht gestartet werden: {}",
                bin, e, bin, e
            )
        })?;
        let stdin = child.stdin.take().ok_or("DAP stdin failed / fehlgeschlagen")?;
        let stdout = child.stdout.take().ok_or("DAP stdout failed / fehlgeschlagen")?;

        self.adapter_name = adapter_label.to_string();
        self.child = Some(child);
        self.stdin = Some(stdin);
        self.next_seq = 1;
        if let Ok(mut st) = self.shared.lock() {
            *st = DapSharedState {
                running: true,
                ..DapSharedState::default()
            };
        }

        let shared_reader = Arc::clone(&self.shared);
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            while let Some(msg) = read_dap_message(&mut reader) {
                if let Ok(mut st) = shared_reader.lock() {
                    handle_dap_incoming(&msg, &mut st);
                }
            }
            if let Ok(mut st) = shared_reader.lock() {
                st.running = false;
            }
        });

        let _ = self.send_request(
            "initialize",
            json!({
                "clientID": "codecraft",
                "clientName": "CodeCraft IDE",
                "adapterID": adapter_label,
                "linesStartAt1": true,
                "columnsStartAt1": true,
                "pathFormat": "path"
            }),
        );

        let cwd = workspace
            .unwrap_or_else(|| active_file.parent().unwrap_or_else(|| Path::new(".")))
            .to_string_lossy()
            .to_string();
        let _ = self.send_request(
            "launch",
            json!({
                "program": target.to_string_lossy(),
                "cwd": cwd,
                "stopOnEntry": false
            }),
        );

        for (bp_path, lines) in breakpoints {
            if lines.is_empty() {
                continue;
            }
            let _preset = bp_path.extension().and_then(|e| e.to_str()).and_then(super::presets::preset_for_extension);
            let bps: Vec<Value> = lines.iter().map(|&ln| super::presets::build_breakpoint_payload(ln, None, None)).collect();
            let _ = self.send_request(
                "setBreakpoints",
                json!({
                    "source": { "path": bp_path.to_string_lossy() },
                    "breakpoints": bps
                }),
            );
        }

        let _ = self.send_request("configurationDone", json!({}));
        Ok(format!(
            "DAP gestartet ({}) → {}",
            adapter_label,
            target
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("target")
        ))
    }

    pub fn continue_exec(&mut self) {
        let tid = self
            .shared
            .lock()
            .ok()
            .and_then(|s| s.stopped_thread_id)
            .unwrap_or(1);
        let _ = self.send_request("continue", json!({ "threadId": tid }));
    }

    pub fn step_over(&mut self) {
        let tid = self
            .shared
            .lock()
            .ok()
            .and_then(|s| s.stopped_thread_id)
            .unwrap_or(1);
        let _ = self.send_request("next", json!({ "threadId": tid }));
    }

    pub fn step_into(&mut self) {
        let tid = self
            .shared
            .lock()
            .ok()
            .and_then(|s| s.stopped_thread_id)
            .unwrap_or(1);
        let _ = self.send_request("stepIn", json!({ "threadId": tid }));
    }

    pub fn step_out(&mut self) {
        let tid = self
            .shared
            .lock()
            .ok()
            .and_then(|s| s.stopped_thread_id)
            .unwrap_or(1);
        let _ = self.send_request("stepOut", json!({ "threadId": tid }));
    }

    pub fn expand_variable(&mut self, vref: i64) {
        if vref <= 0 {
            return;
        }
        if let Some(seq) = self.send_request("variables", json!({ "variablesReference": vref })) {
            if let Ok(mut st) = self.shared.lock() {
                st.pending_child_vars.insert(seq, vref);
            }
        }
    }

    pub fn evaluate_watch(&mut self, expr: &str) {
        let frame_id = self.shared.lock().ok().and_then(|s| s.top_frame_id);
        let mut args = json!({ "expression": expr, "context": "watch" });
        if let Some(fid) = frame_id {
            args["frameId"] = json!(fid);
        }
        if let Some(seq) = self.send_request("evaluate", args) {
            if let Ok(mut st) = self.shared.lock() {
                st.pending_evals.insert(seq, expr.to_string());
            }
        }
    }


    pub fn sync_breakpoints(&mut self, path: &std::path::Path, lines: &std::collections::BTreeSet<usize>) {
        if !self.is_running() {
            return;
        }
        let bps: Vec<Value> = lines
            .iter()
            .map(|&ln| super::presets::build_breakpoint_payload(ln, None, None))
            .collect();
        let _ = self.send_request(
            "setBreakpoints",
            json!({
                "source": { "path": path.to_string_lossy() },
                "breakpoints": bps
            }),
        );
    }

    pub fn stop(&mut self) {
        if self.stdin.is_some() {
            let _ = self.send_request("disconnect", json!({ "terminateDebuggee": true }));
        }
        self.stdin = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Ok(mut st) = self.shared.lock() {
            st.running = false;
            st.stopped_thread_id = None;
            st.current_line = None;
        }
    }

    pub fn poll(
        &mut self,
        debug: &mut crate::debug::DebugState,
        terminal_lines: &mut Vec<String>,
    ) -> Option<(PathBuf, usize)> {
        let (need_stack, need_scopes, need_vars, jump) = {
            let Ok(mut st) = self.shared.lock() else {
                return None;
            };
            if !st.output_lines.is_empty() {
                terminal_lines.append(&mut st.output_lines);
            }
            if !st.call_stack.is_empty() || !st.running {
                debug.call_stack = st.call_stack.clone();
                debug.call_stack_locations = st.call_stack_locations.clone();
            }
            if !st.variables.is_empty() || !st.running {
                debug.variables = st.variables.clone();
                debug.var_refs = st.var_refs.clone();
            }
            if !st.expanded_vars.is_empty() || !st.running {
                debug.expanded_vars = st.expanded_vars.clone();
            }
            for (expr, val) in st.watch_updates.drain(..) {
                if let Some(slot) = debug.watch_results.iter_mut().find(|(k, _)| k == &expr) {
                    slot.1 = val;
                } else {
                    debug.watch_results.push((expr, val));
                }
            }
            if st.running {
                debug.active = true;
                debug.current_line = st.current_line.clone();
            } else if debug.engine.ends_with("dap") || debug.engine == "debugpy" || debug.engine == "codelldb" {
                debug.active = false;
                debug.current_line = None;
            }
            let jump = if st.line_changed {
                st.line_changed = false;
                st.current_line.clone()
            } else {
                None
            };
            (
                st.need_stack_for_thread.take(),
                st.need_scopes_for_frame.take(),
                st.need_vars_for_ref.take(),
                jump,
            )
        };

        if let Some(tid) = need_stack {
            if let Some(seq) = self.send_request(
                "stackTrace",
                json!({ "threadId": tid, "startFrame": 0, "levels": 20 }),
            ) {
                if let Ok(mut st) = self.shared.lock() {
                    st.pending_stack_req = seq;
                }
            }
        }
        if let Some(fid) = need_scopes {
            if let Some(seq) = self.send_request("scopes", json!({ "frameId": fid })) {
                if let Ok(mut st) = self.shared.lock() {
                    st.pending_scopes_req = seq;
                }
            }
        }
        if let Some(vref) = need_vars {
            if let Some(seq) = self.send_request("variables", json!({ "variablesReference": vref })) {
                if let Ok(mut st) = self.shared.lock() {
                    st.pending_vars_req = seq;
                }
            }
        }
        jump
    }
}

