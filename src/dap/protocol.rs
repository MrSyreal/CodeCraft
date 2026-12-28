use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use serde_json::Value;
use super::DapSharedState;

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


pub(super) fn handle_dap_incoming(msg: &Value, st: &mut DapSharedState) {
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
                st.call_stack_locations.clear();
                for (i, f) in frames.iter().enumerate() {
                    let name = f.get("name").and_then(|v| v.as_str()).unwrap_or("<frame>");
                    let line = f.get("line").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    let src = f.pointer("/source/path").and_then(|v| v.as_str()).unwrap_or("");
                    let short = Path::new(src)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(src);
                    st.call_stack.push(format!("#{} {} ({}:{})", i, name, short, line));
                    st.call_stack_locations.push((!src.is_empty() && line > 0).then(|| (PathBuf::from(src), line)));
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
                st.var_refs.clear();
                for v in vars.iter().take(40) {
                    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("?");
                    let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
                    let vref = v.get("variablesReference").and_then(|x| x.as_i64()).unwrap_or(0);
                    st.variables.push((name.to_string(), val.to_string()));
                    if vref > 0 {
                        st.var_refs.insert(name.to_string(), vref);
                    }
                }
            }
        } else if let Some(parent_ref) = st.pending_child_vars.remove(&req_seq) {
            if let Some(vars) = msg.pointer("/body/variables").and_then(|v| v.as_array()) {
                let mut children = Vec::new();
                for v in vars.iter().take(40) {
                    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("?");
                    let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
                    children.push((name.to_string(), val.to_string()));
                }
                st.expanded_vars.insert(parent_ref, children);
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

