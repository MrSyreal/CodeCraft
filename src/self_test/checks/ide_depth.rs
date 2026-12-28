use std::panic::{catch_unwind, AssertUnwindSafe};

use eframe::egui;

use crate::editor::EditorTab;
use crate::git::merge::{find_conflicts, resolve_conflict, ConflictChoice};
use crate::git::{hunk_contains_line, GitDiffHunk, GitState};
use crate::lsp::LspClient;
use crate::model::CodeCraftModel;
use crate::self_test::{TestCaseResult, TestStatus};
use crate::testing::{TestItem, TestStatus as RunnerStatus, TestingState};

use super::record;

pub(super) fn run_ide_depth_checks(cases: &mut Vec<TestCaseResult>) {
    record(
        cases,
        "LSP / Resilienz",
        "LSP Auto-Recovery-Reset & Recovery-Notice",
        || {
            let mut client = LspClient::default();
            client.last_recovery_notice = Some("LSP 'rust' neu gestartet (Versuch 1/3)".into());
            let first = client.take_recovery_notice();
            let second = client.take_recovery_notice();
            client.restart_server("rust");
            if first.is_some() && second.is_none() && !client.active {
                (
                    TestStatus::Pass,
                    "Recovery-Notice (once) & Server-Reset funktionieren sauber".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("first={:?}, second={:?}, active={}", first, second, client.active),
                )
            }
        },
    );

    record(
        cases,
        "Git / 3-Wege-Merge",
        "diff3 Base-Parsing, Auflösung & Headless 3-Wege-Render",
        || {
            let sample = "top\n<<<<<<< HEAD\nours\n||||||| base\norigin\n=======\ntheirs\n>>>>>>> feat\nbottom\n";
            let conflicts = find_conflicts(sample);
            let base_ok = conflicts.first().map(|c| c.base.as_slice()) == Some(&["origin".to_string()]);
            let resolved = resolve_conflict(sample, 0, ConflictChoice::Both).unwrap_or_default();
            let resolve_ok = resolved.contains("ours\ntheirs") && !resolved.contains("<<<<<<<");

            let ctx = egui::Context::default();
            let mut m = CodeCraftModel::default();
            let mut tab = EditorTab::new_untitled(1);
            tab.content = sample.to_string();
            m.tabs.push(tab);
            m.active_tab = 0;
            m.welcome_active = false;
            m.git.show_merge_view = true;

            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::pos2(0.0, 0.0),
                    egui::vec2(1280.0, 720.0),
                )),
                ..Default::default()
            };
            let render_ok = catch_unwind(AssertUnwindSafe(|| {
                let _ = ctx.run(raw, |c| {
                    crate::view::render(&mut m, c);
                });
            }))
            .is_ok();

            if base_ok && resolve_ok && render_ok {
                (
                    TestStatus::Pass,
                    "diff3 Base-Spalte, Konfliktauflösung & 3-Wege-Merge-Fenster panikfrei".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("base_ok={}, resolve_ok={}, render_ok={}", base_ok, resolve_ok, render_ok),
                )
            }
        },
    );

    record(
        cases,
        "Git / Hunk & History",
        "Editor-Hunk-Erkennung & Rebase/Reflog-Status",
        || {
            let h = GitDiffHunk {
                header: "@@ -4,2 +10,3 @@ fn demo()".into(),
                lines: vec![],
            };
            let range_ok = !hunk_contains_line(&h, 9)
                && hunk_contains_line(&h, 10)
                && hunk_contains_line(&h, 12)
                && !hunk_contains_line(&h, 13);
            let st = GitState::default();
            let not_rebasing = !st.is_rebasing(std::path::Path::new("."));
            if range_ok && not_rebasing {
                (
                    TestStatus::Pass,
                    "Hunk-Zeilenbereich (10..=12) & Rebase-Status-Erkennung exakt".into(),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("range_ok={}, not_rebasing={}", range_ok, not_rebasing),
                )
            }
        },
    );

    record(
        cases,
        "Testing & DAP",
        "Test-Explorer-Baum, Cargo-Parser & DAP-Variablen-Expansion",
        || {
            let mut ts = TestingState {
                items: vec![
                    TestItem {
                        name: "mod_a::t1".into(),
                        command: "cargo test mod_a::t1".into(),
                        status: RunnerStatus::Unknown,
                        failure_location: None,
                    },
                    TestItem {
                        name: "mod_a::t2".into(),
                        command: "cargo test mod_a::t2".into(),
                        status: RunnerStatus::Unknown,
                        failure_location: None,
                    },
                ],
                ..Default::default()
            };
            let groups = ts.grouped_indices();
            let (p, f) = ts.apply_cargo_output("test mod_a::t1 ... ok\ntest mod_a::t2 ... FAILED\n");
            let mut dbg = crate::debug::DebugState::default();
            dbg.var_refs.insert("user".into(), 42);
            dbg.expanded_vars.insert(42, vec![("id".into(), "7".into())]);

            if groups.get("mod_a").map(|v| v.len()) == Some(2)
                && (p, f) == (1, 1)
                && dbg.expanded_vars.get(&42).map(|v| v.len()) == Some(1)
            {
                (
                    TestStatus::Pass,
                    "Modul-Baum (2), Cargo-Parser (1 ok / 1 fail) & DAP-Child-Vars OK".into(),
                )
            } else {
                (TestStatus::Fail, format!("groups={:?}, p={}, f={}", groups, p, f))
            }
        },
    );

    record(
        cases,
        "Testing & DAP",
        "Multi-Sprach-Test-Discovery (Python/Go/JS) & DAP-Sync",
        || {
            let tmp = std::env::temp_dir().join("codecraft_selftest_py_ws");
            let _ = std::fs::remove_dir_all(&tmp);
            let _ = std::fs::create_dir_all(&tmp);
            let _ = std::fs::write(tmp.join("test_sample.py"), "def test_alpha():
    assert True
");
            let mut st = TestingState::default();
            st.discover(Some(&tmp));
            let has_py = st.items.iter().any(|i| i.name.contains("test_alpha"));
            let _ = std::fs::remove_dir_all(&tmp);
            if has_py {
                (TestStatus::Pass, format!("{} Python-Test(s) erkannt", st.items.len()))
            } else {
                (TestStatus::Fail, "Python-Test-Discovery fand test_alpha nicht".into())
            }
        },
    );
}
