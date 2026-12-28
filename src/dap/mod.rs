mod client;
pub mod presets;
mod protocol;
mod resolve;

use std::collections::HashMap;
use std::path::PathBuf;
#[cfg(test)]
use std::path::Path;
use std::process::{Child, ChildStdin};
use std::sync::{Arc, Mutex};

#[allow(unused_imports)]
pub(crate) use protocol::{read_dap_message, write_dap_message};
#[allow(unused_imports)]
pub(crate) use resolve::{parse_launch_json_program, resolve_cargo_binary};
#[cfg(test)]
use protocol::handle_dap_incoming;
#[cfg(test)]
use serde_json::json;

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
    call_stack_locations: Vec<Option<(PathBuf, usize)>>,
    variables: Vec<(String, String)>,
    var_refs: HashMap<String, i64>,
    pending_child_vars: HashMap<u64, i64>,
    expanded_vars: HashMap<i64, Vec<(String, String)>>,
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
