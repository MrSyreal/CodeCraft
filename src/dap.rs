use std::collections::{BTreeSet, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{json, Value};

#[derive(Default)]
struct DapSharedState {
    running: bool,
    stopped_thread_id: Option<i64>,
    top_frame_id: Option<i64>,
    pending_stack_req: u64,
    pending_scopes_req: u64,
    pending_vars_req: u64,
    pending_evals: HashMap<u64, String>,
    call_stack: Vec<String>,
    variables: Vec<(String, String)>,
    watch_updates: Vec<(String, String)>,
    current_line: Option<(PathBuf, usize)>,
    line_changed: bool,
    output_lines: Vec<String>,
    need_stack_for_thread: Option<i64>,
    need_scopes_for_frame: Option<i64>,
    need_vars_for_ref: Option<i64>,
}

pub struct DapClient {
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    next_seq: u64,
    pub adapter_name: String,
    shared: Arc<Mutex<DapSharedState>>,
}

impl Default for DapClient {
    fn default() -> Self {
        Self {
            child: None,
            stdin: None,
            next_seq: 1,
            adapter_name: String::new(),
            shared: Arc::new(Mutex::new(DapSharedState::default())),
        }
    }
}

impl Drop for DapClient {
    fn drop(&mut self) {
        self.stop();
    }
}

pub(crate) fn read_dap_message<R: BufRead>(reader: &mut R) -> Option<Value> {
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

pub(crate) fn write_dap_message<W: Write>(writer: &mut W, payload: &Value) -> bool {
    let Ok(body) = serde_json::to_string(payload) else {
        return false;
    };
    let header = format!("Content-Length: {}\r\n\r\n", body.len());
    writer.write_all(header.as_bytes()).is_ok()
        && writer.write_all(body.as_bytes()).is_ok()
        && writer.flush().is_ok()
}

fn command_exists(bin: &str) -> bool {
    Command::new("which")
        .arg(bin)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn detect_adapter_for_file(file: &Path) -> Option<(&'static str, &'static str, &'static [&'static str])> {
    let ext = file.extension()?.to_str()?.to_lowercase();
    match ext.as_str() {
        "rs" | "c" | "cpp" | "cc" | "h" | "hpp" => {
            if command_exists("lldb-dap") {
                Some(("lldb-dap", "lldb-dap", &[]))
            } else if command_exists("lldb-vscode") {
                Some(("lldb-vscode", "lldb-vscode", &[]))
            } else if command_exists("codelldb") {
                Some(("codelldb", "codelldb", &[]))
            } else if command_exists("gdb") {
                Some(("gdb-dap", "gdb", &["-i=dap"]))
            } else {
                None
            }
        }
        "py" => {
            let py = if cfg!(target_os = "windows") { "py" } else { "python3" };
            let has_debugpy = Command::new(py)
                .args(["-c", "import debugpy"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if has_debugpy {
                Some(("debugpy", py, &["-m", "debugpy.adapter"]))
            } else {
                None
            }
        }
        _ => None,
    }
}

pub(crate) fn parse_launch_json_program(launch_txt: &str, workspace: &Path) -> Option<PathBuf> {
    let val: Value = serde_json::from_str(launch_txt).ok()?;
    let configs = val.get("configurations")?.as_array()?;
    let first = configs.first()?;
    let raw = first.get("program")?.as_str()?;
    let ws_str = workspace.to_string_lossy();
    let expanded = raw.replace("${workspaceFolder}", &ws_str);
    Some(PathBuf::from(expanded))
}

pub(crate) fn resolve_cargo_binary(workspace: &Path) -> Option<PathBuf> {
    let toml = std::fs::read_to_string(workspace.join("Cargo.toml")).ok()?;
    let mut in_package = false;
    for line in toml.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_package = t == "[package]";
            continue;
        }
        if in_package && t.starts_with("name") {
            if let Some((_, rhs)) = t.split_once('=') {
                let name = rhs.trim().trim_matches('"').trim_matches('\'');
                if !name.is_empty() {
                    let candidate = workspace.join("target").join("debug").join(name);
                    if candidate.is_file() {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    None
}

fn resolve_debug_target(workspace: Option<&Path>, active_file: &Path) -> PathBuf {
    if let Some(ws) = workspace {
        let launch_path = ws.join(".vscode").join("launch.json");
        if let Ok(txt) = std::fs::read_to_string(&launch_path) {
            if let Some(prog) = parse_launch_json_program(&txt, ws) {
                if prog.is_file() {
                    return prog;
                }
            }
        }
        if active_file.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Some(bin) = resolve_cargo_binary(ws) {
                return bin;
            }
        }
    }
    active_file.to_path_buf()
}

fn handle_dap_incoming(msg: &Value, st: &mut DapSharedState) {
    let msg_type = msg.get("type").and_then(|v| v.as_str()).unwrap_or("");
    if msg_type == "event" {
        let ev = msg.get("event").and_then(|v| v.as_str()).unwrap_or("");
        match ev {
            "stopped" => {
                let tid = msg
                    .pointer("/body/threadId")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(1);
                let reason = msg
                    .pointer("/body/reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("stopped");
                st.stopped_thread_id = Some(tid);
                st.need_stack_for_thread = Some(tid);
                st.output_lines
                    .push(format!("[DAP] Angehalten ({}, Thread {})", reason, tid));
            }
            "output" => {
                if let Some(out) = msg.pointer("/body/output").and_then(|v| v.as_str()) {
                    for line in out.lines() {
                        if !line.trim().is_empty() {
                            st.output_lines.push(format!("[DAP] {}", line));
                        }
                    }
                }
            }
            "terminated" | "exited" => {
                st.running = false;
                st.stopped_thread_id = None;
                st.current_line = None;
                st.output_lines.push("[DAP] Debug-Sitzung beendet.".into());
            }
            _ => {}
        }
    } else if msg_type == "response" {
        let req_seq = msg.get("request_seq").and_then(|v| v.as_u64()).unwrap_or(0);
        let ok = msg.get("success").and_then(|v| v.as_bool()).unwrap_or(false);
        if !ok {
            if let Some(err) = msg.get("message").and_then(|v| v.as_str()) {
                st.output_lines.push(format!("[DAP Fehler] {}", err));
            }
            return;
        }
        if req_seq == st.pending_stack_req && req_seq != 0 {
            if let Some(frames) = msg.pointer("/body/stackFrames").and_then(|v| v.as_array()) {
                st.call_stack.clear();
                for (i, f) in frames.iter().enumerate() {
                    let name = f.get("name").and_then(|v| v.as_str()).unwrap_or("<frame>");
                    let line = f.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    let src = f.pointer("/source/path").and_then(|v| v.as_str()).unwrap_or("");
                    let short = Path::new(src)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(src);
                    st.call_stack.push(format!("#{} {} ({}:{})", i, name, short, line));
                    if i == 0 {
                        if let Some(fid) = f.get("id").and_then(|v| v.as_i64()) {
                            st.top_frame_id = Some(fid);
                            st.need_scopes_for_frame = Some(fid);
                        }
                        if !src.is_empty() && line > 0 {
                            st.current_line = Some((PathBuf::from(src), line));
                            st.line_changed = true;
                        }
                    }
                }
            }
        } else if req_seq == st.pending_scopes_req && req_seq != 0 {
            if let Some(scopes) = msg.pointer("/body/scopes").and_then(|v| v.as_array()) {
                if let Some(first) = scopes.first() {
                    if let Some(vref) = first.get("variablesReference").and_then(|v| v.as_i64()) {
                        if vref > 0 {
                            st.need_vars_for_ref = Some(vref);
                        }
                    }
                }
            }
        } else if req_seq == st.pending_vars_req && req_seq != 0 {
            if let Some(vars) = msg.pointer("/body/variables").and_then(|v| v.as_array()) {
                st.variables.clear();
                for v in vars.iter().take(40) {
                    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("?");
                    let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
                    st.variables.push((name.to_string(), val.to_string()));
                }
            }
        } else if let Some(expr) = st.pending_evals.remove(&req_seq) {
            let res = msg
                .pointer("/body/result")
                .and_then(|v| v.as_str())
                .unwrap_or("(kein Wert)");
            st.watch_updates.push((expr, res.to_string()));
        }
    }
}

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
                "Kein kompiliertes Debug-Binary unter target/debug/ gefunden (erst `cargo build` ausführen)."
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
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("DAP-Adapter '{}' konnte nicht gestartet werden: {}", bin, e))?;
        let stdin = child.stdin.take().ok_or("DAP stdin fehlgeschlagen")?;
        let stdout = child.stdout.take().ok_or("DAP stdout fehlgeschlagen")?;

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
            let bps: Vec<Value> = lines.iter().map(|&ln| json!({ "line": ln })).collect();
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
            }
            if !st.variables.is_empty() || !st.running {
                debug.variables = st.variables.clone();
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

#[cfg(test)]
mod dap_tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn dap_message_roundtrip() {
        let mut buf = Vec::new();
        let msg = json!({ "seq": 1, "type": "request", "command": "initialize" });
        assert!(write_dap_message(&mut buf, &msg));
        let mut cursor = Cursor::new(buf);
        let parsed = read_dap_message(&mut cursor).expect("DAP message parsed");
        assert_eq!(parsed["command"], "initialize");
    }

    #[test]
    fn parses_launch_json_with_workspace_placeholder() {
        let launch = r#"{ "configurations": [{ "program": "${workspaceFolder}/target/debug/demo" }] }"#;
        let prog = parse_launch_json_program(launch, Path::new("/tmp/ws")).unwrap();
        assert_eq!(prog, PathBuf::from("/tmp/ws/target/debug/demo"));
    }

    #[test]
    fn handles_stopped_stack_and_variables_events() {
        let mut st = DapSharedState {
            running: true,
            ..DapSharedState::default()
        };
        handle_dap_incoming(
            &json!({ "type": "event", "event": "stopped", "body": { "reason": "breakpoint", "threadId": 7 } }),
            &mut st,
        );
        assert_eq!(st.stopped_thread_id, Some(7));
        assert_eq!(st.need_stack_for_thread, Some(7));

        st.pending_stack_req = 10;
        handle_dap_incoming(
            &json!({
                "type": "response",
                "request_seq": 10,
                "success": true,
                "body": {
                    "stackFrames": [{
                        "id": 42,
                        "name": "main",
                        "line": 12,
                        "source": { "path": "/tmp/main.rs" }
                    }]
                }
            }),
            &mut st,
        );
        assert_eq!(st.call_stack.len(), 1);
        assert_eq!(st.current_line, Some((PathBuf::from("/tmp/main.rs"), 12)));
        assert_eq!(st.need_scopes_for_frame, Some(42));

        st.pending_vars_req = 12;
        handle_dap_incoming(
            &json!({
                "type": "response",
                "request_seq": 12,
                "success": true,
                "body": { "variables": [{ "name": "count", "value": "42" }] }
            }),
            &mut st,
        );
        assert_eq!(st.variables, vec![("count".to_string(), "42".to_string())]);
    }
}
