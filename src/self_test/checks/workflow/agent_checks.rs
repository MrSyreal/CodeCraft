use eframe::egui;
use crate::self_test::{TestCaseResult, TestStatus};
#[allow(unused_imports)]
use super::super::{read_file_or_empty, record};
#[allow(unused_imports)]
use super::temp_workflow_dir;

pub(super) fn run_agent_workflow_checks(cases: &mut Vec<TestCaseResult>) {
    // 8. Agent-Step-Parser: Reines JSON, Codeblock, Fließtext + Klammern vor JSON, kein JSON
    record(
        cases,
        "Agent / Parser",
        "parse_agent_step mit Fließtext, Code-Klammern & Markdown-Fences",
        || {
            let pure = r#"{"thought":"Lese Datei","action":{"tool":"read_file","args":{"path":"Cargo.toml"}}}"#;
            let fenced = concat!(
                "```json\n",
                r#"{"thought":"Fence","action":{"tool":"list_dir","args":{}}}"#,
                "\n```"
            );
            let embedded = concat!(
                "Ich schaue mir das an:\n```rust\nfn demo() { let x = 1; }\n```\n",
                r#"{"thought":"Eingebettet","action":{"tool":"write_file","args":{"path":"a.rs","content":"fn a() {}"}}}"#,
                "\nFertig."
            );
            let plain = "Nur eine normale Antwort ohne JSON-Objekt.";

            let ok_pure = crate::controller::parse_agent_step(pure)
                .and_then(|s| s.action)
                .map(|a| a.tool == "read_file")
                .unwrap_or(false);
            let ok_fenced = crate::controller::parse_agent_step(fenced)
                .and_then(|s| s.action)
                .map(|a| a.tool == "list_dir")
                .unwrap_or(false);
            let ok_embedded = crate::controller::parse_agent_step(embedded)
                .and_then(|s| s.action)
                .map(|a| a.tool == "write_file")
                .unwrap_or(false);
            let ok_plain = crate::controller::parse_agent_step(plain).is_none();

            if ok_pure && ok_fenced && ok_embedded && ok_plain {
                (
                    TestStatus::Pass,
                    "Alle 4 Parser-Fälle (JSON, Fence, Fließtext+Code-Klammern, Plaintext) exakt erkannt".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!(
                        "Parser-Fehler (pure={}, fenced={}, embedded={}, plain_none={})",
                        ok_pure, ok_fenced, ok_embedded, ok_plain
                    ),
                )
            }
        },
    );

    // 9. Smart-Modus Guardrail: write_file landet zwingend in pending_action & Reject lässt Datei unberührt
    record(
        cases,
        "Agent / Guardrails",
        "Smart-Modus erzwingt Bestätigung für write_file & Reject schützt Datei",
        || {
            let dir = temp_workflow_dir("smart_guardrail");
            let file = dir.join("guard.rs");
            let _ = std::fs::write(&file, "fn orig() {}\n");

            let (tx, rx) = std::sync::mpsc::channel();
            let reply = concat!(
                "Vorschlag folgt:\n",
                r#"{"thought":"Ändere guard.rs","action":{"tool":"write_file","args":{"path":"guard.rs","content":"fn hacked() {}"}}}"#
            );
            let _ = tx.send(crate::model::AgentEvent::StageReply {
                role_label: "Coder".into(),
                model_used: "mock".into(),
                text: reply.into(),
                is_final: true,
            });
            drop(tx);

            let ctx = egui::Context::default();
            let mut m = crate::model::CodeCraftModel {
                workspace_root: Some(dir.clone()),
                auto_pilot: false,
                agent_busy: true,
                agent_rx: Some(rx),
                ..Default::default()
            };

            crate::controller::poll_agent(&mut m, &ctx);
            let pending_ok = m
                .pending_action
                .as_ref()
                .map(|p| p.call.tool == "write_file")
                .unwrap_or(false);
            let untouched_before =
                std::fs::read_to_string(&file).unwrap_or_default() == "fn orig() {}\n";

            crate::controller::reject_pending_action(&mut m);
            let cleared_after = m.pending_action.is_none();
            let untouched_after =
                std::fs::read_to_string(&file).unwrap_or_default() == "fn orig() {}\n";
            let _ = std::fs::remove_dir_all(&dir);

            if pending_ok && untouched_before && cleared_after && untouched_after {
                (
                    TestStatus::Pass,
                    "Smart-Modus blockiert Auto-Write, zeigt PendingAction & Reject erhält Originaldatei".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!(
                        "Guardrail fehlerhaft (pending={}, before={}, cleared={}, after={})",
                        pending_ok, untouched_before, cleared_after, untouched_after
                    ),
                )
            }
        },
    );

    // 10. Agent-Abschluss: 'none'-Action beendet Schritt ohne PendingAction
    record(
        cases,
        "Agent / Runtime",
        "Abschluss-Step ('none') setzt workflow_stage=4 ohne PendingAction",
        || {
            let (tx, rx) = std::sync::mpsc::channel();
            let _ = tx.send(crate::model::AgentEvent::StageReply {
                role_label: "Reviewer".into(),
                model_used: "mock".into(),
                text: r#"{"thought":"Alles geprüft und sauber.","action":{"tool":"none","args":{}}}"#.into(),
                is_final: true,
            });
            drop(tx);

            let ctx = egui::Context::default();
            let mut m = crate::model::CodeCraftModel {
                auto_pilot: false,
                agent_busy: true,
                agent_rx: Some(rx),
                ..Default::default()
            };

            crate::controller::poll_agent(&mut m, &ctx);
            let no_pending = m.pending_action.is_none();
            let stage_done = m.workflow_stage == 4;
            let chat_has_thought = m
                .chat_history
                .last()
                .map(|msg| msg.text.contains("Alles geprüft und sauber."))
                .unwrap_or(false);

            if no_pending && stage_done && chat_has_thought {
                (
                    TestStatus::Pass,
                    "Abschluss-Step ohne Tool setzt workflow_stage=4 & schreibt Ergebnis in den Chat".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!(
                        "Abschluss fehlerhaft (no_pending={}, stage_done={}, chat={})",
                        no_pending, stage_done, chat_has_thought
                    ),
                )
            }
        },
    );

    // 11. Agent-Tools: read_file-Zeilenbereich & eindeutiges edit_file
    record(
        cases,
        "Agent / Tools",
        "read_file-Zeilenbereich & gezieltes edit_file (Eindeutigkeits-Guard)",
        || {
            let dir = temp_workflow_dir("edit_file_tool");
            let file = dir.join("sample.rs");
            let orig = "fn a() {}\nfn b() {}\nfn c() {}\nfn b() {}\nfn d() {}\n";
            let _ = std::fs::write(&file, orig);

            let read_res = crate::agent::execute_tool(
                &dir,
                &crate::agent::ToolCall {
                    tool: "read_file".into(),
                    args: serde_json::json!({
                        "path": "sample.rs",
                        "start_line": 2,
                        "end_line": 3
                    }),
                },
            );
            let range_ok = read_res
                .as_ref()
                .map(|txt| txt.contains("fn b() {}") && txt.contains("fn c() {}") && !txt.contains("fn a() {}"))
                .unwrap_or(false);

            // Mehrdeutiger Treffer ("fn b() {}") muss blockiert werden
            let ambig_err = crate::agent::execute_tool(
                &dir,
                &crate::agent::ToolCall {
                    tool: "edit_file".into(),
                    args: serde_json::json!({
                        "path": "sample.rs",
                        "old_text": "fn b() {}",
                        "new_text": "fn b2() {}"
                    }),
                },
            )
            .is_err();

            // Eindeutiger Treffer ("fn c() {}") muss exakt eine Zeile ersetzen
            let edit_ok = crate::agent::execute_tool(
                &dir,
                &crate::agent::ToolCall {
                    tool: "edit_file".into(),
                    args: serde_json::json!({
                        "path": "sample.rs",
                        "old_text": "fn c() {}",
                        "new_text": "fn c_opt() {}"
                    }),
                },
            )
            .is_ok();

            // Whitespace-Fallback (abweichende Einrückung) bei eindeutigem Treffer
            let fuzzy_ok = crate::agent::execute_tool(
                &dir,
                &crate::agent::ToolCall {
                    tool: "edit_file".into(),
                    args: serde_json::json!({
                        "path": "sample.rs",
                        "old_text": "    fn d() {}",
                        "new_text": "fn d_fuzzy() {}"
                    }),
                },
            )
            .is_ok();

            let after = std::fs::read_to_string(&file).unwrap_or_default();
            let content_ok = after == "fn a() {}\nfn b() {}\nfn c_opt() {}\nfn b() {}\nfn d_fuzzy() {}\n";
            let _ = std::fs::remove_dir_all(&dir);

            if range_ok && ambig_err && edit_ok && fuzzy_ok && content_ok {
                (
                    TestStatus::Pass,
                    "read_file(start_line/end_line) & edit_file (inkl. Mehrdeutigkeits-Schutz) exakt".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!(
                        "Tool-Fehler (range={}, ambig_err={}, edit={}, content={})",
                        range_ok, ambig_err, edit_ok, content_ok
                    ),
                )
            }
        },
    );
}
