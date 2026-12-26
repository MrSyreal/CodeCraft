use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui;

use crate::self_test::{TestCaseResult, TestStatus};
use super::{read_file_or_empty, record};

fn temp_workflow_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("codecraft_st_{}_{}", tag, nanos));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub(super) fn run_workflow_checks(cases: &mut Vec<TestCaseResult>) {
    // 1. Build-Profile & .vscode/tasks.json Discovery
    record(
        cases,
        "Build / Diagnostics",
        "Build-Profile & .vscode/tasks.json Auto-Discovery",
        || {
            let dir = temp_workflow_dir("profiles");
            let vscode = dir.join(".vscode");
            let _ = std::fs::create_dir_all(&vscode);
            let _ = std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\n");
            let tasks_json = r#"{
                "version": "2.0.0",
                "tasks": [
                    { "label": "custom-check", "type": "shell", "command": "cargo", "args": ["check", "--workspace"] }
                ]
            }"#;
            let _ = std::fs::write(vscode.join("tasks.json"), tasks_json);

            let parsed = crate::diagnostics::parse_tasks_json_str(tasks_json);
            let profiles = crate::diagnostics::discover_build_profiles(&dir);
            let _ = std::fs::remove_dir_all(&dir);

            let has_task = profiles.iter().any(|p| p.label == "Task: custom-check" && p.command == "cargo check --workspace");
            let has_cargo = profiles.iter().any(|p| p.command == "cargo test");
            if parsed.len() == 1 && has_task && has_cargo {
                (
                    TestStatus::Pass,
                    format!("{} Profile erkannt (inkl. .vscode/tasks.json & Cargo-Toolchain)", profiles.len()),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Profil-Discovery unvollständig (parsed={}, total={})", parsed.len(), profiles.len()),
                )
            }
        },
    );

    // 2. Multi-File ChangeSet Apply & Rollback
    record(
        cases,
        "Diff / Rollback",
        "Multi-File ChangeSet: Apply, Stats & atomares Rollback",
        || {
            let dir = temp_workflow_dir("changeset");
            let existing = dir.join("main.rs");
            let created = dir.join("sub").join("helper.rs");
            let _ = std::fs::write(&existing, "fn a() {}\n");

            let mut cs = crate::diff::ChangeSet::new("Self-Test Refactor");
            cs.add_file_change(existing.clone(), "fn b() {}\n".into(), Some("Test".into()));
            cs.add_file_change(created.clone(), "pub const N: usize = 1;\n".into(), None);

            let (files, added, removed) = cs.stats();
            let applied = cs.apply_all().unwrap_or(0);
            let disk_ok = std::fs::read_to_string(&existing).unwrap_or_default() == "fn b() {}\n"
                && created.exists();
            let reverted = cs.rollback_all().unwrap_or(0);
            let restored_ok = std::fs::read_to_string(&existing).unwrap_or_default() == "fn a() {}\n"
                && !created.exists();
            let _ = std::fs::remove_dir_all(&dir);

            if files == 2 && added == 2 && removed == 1 && applied == 2 && disk_ok && reverted == 2 && restored_ok {
                (
                    TestStatus::Pass,
                    "2 Dateien angewendet (+2/-1) & exakt zurückgerollt (neue Datei entfernt)".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("ChangeSet-Check fehlgeschlagen (applied={}, reverted={}, restored={})", applied, reverted, restored_ok),
                )
            }
        },
    );

    // 3. Agent Guardrail: Rollback + Tab-Synchronisation
    record(
        cases,
        "Agent / Guardrails",
        "Agent-ChangeSet Rollback & Editor-Tab-Synchronisation",
        || {
            let dir = temp_workflow_dir("tab_sync");
            let file = dir.join("demo.rs");
            let _ = std::fs::write(&file, "let x = 1;\n");

            let ctx = egui::Context::default();
            let mut m = crate::model::CodeCraftModel {
                workspace_root: Some(dir.clone()),
                ..Default::default()
            };
            crate::controller::open_file_at_line(&mut m, &ctx, &file, Some(1));

            let mut cs = crate::diff::ChangeSet::new("Agent: demo.rs");
            cs.add_file_change(file.clone(), "let x = 42;\n".into(), None);
            let apply_ok = cs.apply_all().is_ok();
            for tab in &mut m.tabs {
                if tab.path.as_deref() == Some(file.as_path()) {
                    tab.content = "let x = 42;\n".into();
                    tab.dirty = false;
                }
            }
            m.last_agent_changeset = Some(cs);

            crate::controller::rollback_last_agent_changeset(&mut m);
            let tab_synced = m
                .tabs
                .iter()
                .find(|t| t.path.as_deref() == Some(file.as_path()))
                .map(|t| t.content == "let x = 1;\n" && !t.dirty)
                .unwrap_or(false);
            let disk_synced = std::fs::read_to_string(&file).unwrap_or_default() == "let x = 1;\n";
            let cleared = m.last_agent_changeset.is_none();
            let _ = std::fs::remove_dir_all(&dir);

            if apply_ok && tab_synced && disk_synced && cleared {
                (
                    TestStatus::Pass,
                    "Rollback synchronisiert Datei auf Platte, offenen Editor-Tab & ChangeSet-State".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Tab-Sync fehlerhaft (tab={}, disk={}, cleared={})", tab_synced, disk_synced, cleared),
                )
            }
        },
    );

    // 4. Agent Slash-Command /compact
    record(
        cases,
        "Agent / Kontext",
        "Slash-Command '/compact' kürzt Chat-Verlauf ohne LLM-Call",
        || {
            let mut m = crate::model::CodeCraftModel::default();
            for i in 0..8 {
                m.chat_history.push(crate::model::ChatMessage {
                    role: "Du".into(),
                    text: format!("Nachricht {}", i),
                });
            }
            crate::controller::send_agent_message(&mut m, Some("/compact".into()));
            if m.chat_history.len() == 2 && !m.agent_busy {
                (
                    TestStatus::Pass,
                    "8 Chat-Nachrichten sauber auf 2 gekürzt, Agent bleibt idle".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Unerwarteter Zustand nach /compact (len={}, busy={})", m.chat_history.len(), m.agent_busy),
                )
            }
        },
    );

    // 5. Lern-Layer & Kontext-Budget Verdrahtung
    record(
        cases,
        "Lern-Layer & UX",
        "Lern-Modus (Default aus), Kontext-Budget & Erklär-Hooks",
        || {
            let default_off = !crate::model::CodeCraftModel::default().learning_mode;
            let chat_ui = read_file_or_empty("src/ui/chat");
            let diag_ui = read_file_or_empty("src/ui/bottom_panel/diagnostics_tabs.rs");
            let dispatch = read_file_or_empty("src/controller/agent/prompt/dispatch.rs");

            let checks = [
                ("Default learning_mode=false", default_off),
                ("Lern-Modus Toggle", chat_ui.contains("m.learning_mode")),
                ("Kontext-Budget", chat_ui.contains("Kontext:") && chat_ui.contains("budget_tok")),
                ("Verify/Rollback/Warum?", chat_ui.contains("Verify (Check)") && chat_ui.contains("Rollback") && chat_ui.contains("Warum?")),
                ("Diagnose-Erklären", diag_ui.contains("Erklären")),
                ("System-Prompt Lern-Layer", dispatch.contains("LERN-MODUS AKTIV")),
            ];
            let missing: Vec<&str> = checks.iter().filter(|(_, ok)| !ok).map(|(n, _)| *n).collect();
            if missing.is_empty() {
                (
                    TestStatus::Pass,
                    "Alle 6 Phase-3/4-Hooks aktiv (Profi-Default unberührt)".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Fehlende Hooks: {}", missing.join(", ")),
                )
            }
        },
    );

    // 6. Compiler-Parser (Rust/GCC/Python) & Asynchroner Build-Runner
    record(
        cases,
        "Build / Diagnostics",
        "Compiler-Parser (Rust/GCC/Python) & Async Build-Runner",
        || {
            let dir = temp_workflow_dir("diag_runner");
            let sample = concat!(
                "error[E0382]: borrow of moved value: `s`\n",
                " --> src/main.rs:14:9\n",
                "  = help: consider cloning the value\n",
                "main.c:12:5: warning: unused variable 'x'\n",
                "  File \"app.py\", line 7, in <module>\n",
                "NameError: name 'foo' is not defined\n"
            );
            let parsed = crate::diagnostics::parse_compiler_output(sample, &dir);
            let has_rust = parsed.iter().any(|d| d.line == 14 && d.suggestion.is_some());
            let has_gcc = parsed.iter().any(|d| d.line == 12);
            let has_py = parsed.iter().any(|d| d.line == 7);

            // Echter asynchroner Durchlauf über start_build() + poll()
            let mut state = crate::diagnostics::BuildDiagnosticsState::default();
            let cmd = "printf 'error[E0425]: cannot find value `x`\n --> src/lib.rs:3:5\n  = help: check name\n' >&2; exit 1".to_string();
            state.start_build(dir.clone(), cmd);

            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
            while state.running && std::time::Instant::now() < deadline {
                state.poll();
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            state.poll();

            let (errs, warns) = state.counts();
            let async_ok = !state.running
                && errs >= 1
                && state.items.iter().any(|d| d.line == 3 && d.suggestion.is_some());
            let _ = std::fs::remove_dir_all(&dir);

            if has_rust && has_gcc && has_py && async_ok {
                (
                    TestStatus::Pass,
                    format!(
                        "Parser (Rust/GCC/Python: {} Treffer) & Async-Runner ({} Fehler, {} Warnungen) OK",
                        parsed.len(),
                        errs,
                        warns
                    ),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!(
                        "Diagnose-Check unvollständig (rust={}, gcc={}, py={}, async_ok={}, errs={})",
                        has_rust, has_gcc, has_py, async_ok, errs
                    ),
                )
            }
        },
    );

    // 7. Diagnose-Sprung: Geparster Compiler-Fehler öffnet Zieldatei im Editor
    record(
        cases,
        "Build / Navigation",
        "Diagnose-Sprung öffnet Zieldatei aus Build-Fehler",
        || {
            let dir = temp_workflow_dir("diag_jump");
            let src_dir = dir.join("src");
            let _ = std::fs::create_dir_all(&src_dir);
            let target = src_dir.join("lib.rs");
            let _ = std::fs::write(&target, "fn one() {}\nfn two() {}\nfn three() {}\n");

            let out = "error[E0425]: cannot find value `y`\n --> src/lib.rs:3:5\n";
            let items = crate::diagnostics::parse_compiler_output(out, &dir);

            let ctx = egui::Context::default();
            let mut m = crate::model::CodeCraftModel {
                workspace_root: Some(dir.clone()),
                ..Default::default()
            };

            let jumped = if let Some(first) = items.first() {
                crate::controller::open_file_at_line(&mut m, &ctx, &first.file, Some(first.line));
                m.tabs.iter().any(|t| t.path.as_deref() == Some(target.as_path()))
            } else {
                false
            };
            let _ = std::fs::remove_dir_all(&dir);

            if jumped {
                (
                    TestStatus::Pass,
                    "Geparster Build-Fehler (src/lib.rs:3) öffnet Zieldatei exakt im Editor".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Diagnose-Sprung fehlgeschlagen (parsed_items={})", items.len()),
                )
            }
        },
    );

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
