use crate::browser::{normalize_url, parse_html_blocks, BrowserState};
use crate::db::{default_db_path, is_sql_or_db_path, DbManagerState};
use crate::events::{EventBus, EventKind};
use crate::live_stage::{detect_stage, StageKind, StageTarget};
use crate::self_test::{TestCaseResult, TestStatus};
use crate::events::agent_caps::{default_agent_tool_matrix, is_tool_allowed, AgentPermission};
use crate::requirements::{RequirementKind, RequirementsStore};
use crate::ui::gui_designer::{format_font_size_label, widget_badge, DesignerTargetBadge};
use crate::wizards::{scaffold_wizard, WizardKind};
use super::record;
use std::path::Path;

pub(super) fn run_browser_live_stage_checks(cases: &mut Vec<TestCaseResult>) {
    record(
        cases,
        "Integrität",
        "Hybrid-Browser, Live-Stage, Events, Wizards & DB",
        || {
            let mut b = BrowserState::default();
            b.load_local_html(
                "preview://selftest",
                "<title>Selftest</title><script>x()</script><style>a{}</style><h1>OK</h1><p>Body</p>",
            );
            let blocks = parse_html_blocks(&b.raw_body);
            let url_ok = normalize_url(":8080") == "http://127.0.0.1:8080";
            let targets_ok = [
                StageTarget::Auto,
                StageTarget::DesktopNative,
                StageTarget::BrowserApp,
                StageTarget::Android,
                StageTarget::Server,
                StageTarget::Docker,
                StageTarget::Tests,
                StageTarget::Wasm,
                StageTarget::Cli,
                StageTarget::EmbeddedIoT,
            ]
            .iter()
            .all(|&tgt| {
                let plan = detect_stage(Some(Path::new("/tmp/app.py")), "print(1)", None, tgt);
                match tgt {
                    StageTarget::Android => plan.kind == StageKind::AndroidDevice,
                    StageTarget::Docker => plan.kind == StageKind::Container,
                    StageTarget::Tests => plan.kind == StageKind::TestRunner,
                    StageTarget::Cli => plan.kind == StageKind::CliProgram,
                    StageTarget::Server => plan.kind == StageKind::WebServer,
                    _ => !plan.label.is_empty(),
                }
            });

            let mut bus = EventBus::default();
            bus.emit(EventKind::FileSaved, "selftest", "saved");
            bus.emit(EventKind::DbQueryExecuted, "selftest", "SELECT 1");
            let events_ok = bus.len() == 2 && bus.recent(1)[0].kind == EventKind::DbQueryExecuted;

            let tmp = std::env::temp_dir().join("cc_selftest_wizard_db");
            let _ = std::fs::create_dir_all(&tmp);
            let md_path = tmp.join("reqs_check.md");
            let mut exp_store = RequirementsStore::default();
            let _ = exp_store.add_requirement(RequirementKind::Functional, "Export", "Writes markdown");
            let audit_line = crate::events::agent_caps::format_policy_audit("read_file", &Ok(()));
            let exp_ok = exp_store.export_markdown(&md_path).is_ok()
                && md_path.exists()
                && audit_line.starts_with("policy ALLOW:");
            let _ = std::fs::remove_dir_all(&tmp);
            let _ = std::fs::create_dir_all(&tmp);
            let wiz_ok = scaffold_wizard(&tmp, WizardKind::SqliteApp, "demo_db")
                .map(|entry| entry.exists() && tmp.join("demo_db/.codecraft/run.json").exists())
                .unwrap_or(false);

            let mut db = DbManagerState::default();
            db.discover_workspace(&tmp);
            let db_ok = !db.connections.is_empty()
                && is_sql_or_db_path(Path::new("test.sqlite3"))
                && default_db_path(&tmp) == tmp.join("app.db");
            let _ = std::fs::remove_dir_all(&tmp);

            let mut reqs = RequirementsStore::default();
            let rid = reqs.add_requirement(RequirementKind::Functional, "Live-Stage", "Runs 10 targets");
            let report = reqs.analyze();
            let matrix = default_agent_tool_matrix();
            let read_ok = matrix.iter().find(|t| t.name == "read_file").is_some_and(|t| is_tool_allowed(t, AgentPermission::ReadOnly, false));
            let reset_blocked = matrix.iter().find(|t| t.name == "git_reset_hard").is_some_and(|t| !is_tool_allowed(t, AgentPermission::WorkspaceWrite, false));
            let gui_ok = format_font_size_label(0.0, "Auto") == "Auto"
                && widget_badge("button") == "[BTN]"
                && !DesignerTargetBadge::RustEgui.label().is_empty();
            let req_ok = rid == "FR-001" && report.total == 1 && read_ok && reset_blocked && gui_ok;
            let ok = blocks.len() == 2 && url_ok && targets_ok && events_ok && wiz_ok && db_ok && req_ok && exp_ok;
            let detail = if ok {
                "Browser, 10 Live-Stage-Ziele, EventBus, Wizard-Scaffolding & DB-Discovery OK".into()
            } else {
                format!(
                    "blocks={}, url={url_ok}, targets={targets_ok}, events={events_ok}, wiz={wiz_ok}, db={db_ok}",
                    blocks.len()
                )
            };
            (if ok { TestStatus::Pass } else { TestStatus::Fail }, detail)
        },
    );
}
