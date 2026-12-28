use eframe::egui;
use crate::self_test::{TestCaseResult, TestStatus};
#[allow(unused_imports)]
use super::super::{read_file_or_empty, record};
#[allow(unused_imports)]
use super::temp_workflow_dir;

pub(super) fn run_build_workflow_checks(cases: &mut Vec<TestCaseResult>) {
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

}
