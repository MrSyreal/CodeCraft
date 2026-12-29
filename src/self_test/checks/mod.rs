mod browser_live_stage;
use std::path::Path;
use std::time::Instant;

use eframe::egui::{self};

use crate::editor_actions::capture_line_shortcuts;

use crate::self_test::*;


mod audits;
mod editor_ui;
mod system;
mod workflow;
mod ui_matrix;
mod subsystems;
mod integrity;
mod ide_depth;
pub use integrity::{is_live_link_check_enabled, set_live_link_check};

pub(super) fn record<F>(cases: &mut Vec<TestCaseResult>, category: &str, name: &str, f: F)
where
    F: FnOnce() -> (TestStatus, String),
{
    let t0 = Instant::now();
    let (status, detail) = f();
    cases.push(TestCaseResult {
        category: category.to_string(),
        name: name.to_string(),
        status,
        detail,
        duration_ms: t0.elapsed().as_millis(),
    });
}

pub(super) fn read_src_bundle() -> String {
    let mut all = String::new();
    let src_dir = Path::new("src");
    if src_dir.exists() {
        for entry in walkdir::WalkDir::new(src_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
        {
            if let Ok(txt) = std::fs::read_to_string(entry.path()) {
                all.push_str(&txt);
                all.push('\n');
            }
        }
    }
    all
}

pub(super) fn read_file_or_empty(path: &str) -> String {
    let p = std::path::Path::new(path);
    if p.is_dir() {
        let mut out = String::new();
        if let Ok(entries) = std::fs::read_dir(p) {
            let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
            paths.sort();
            for ep in paths {
                if ep.is_dir() {
                    if let Some(sub) = ep.to_str() {
                        out.push_str(&read_file_or_empty(sub));
                    }
                } else if ep.extension().and_then(|e| e.to_str()) == Some("rs") {
                    if let Ok(s) = std::fs::read_to_string(&ep) {
                        out.push_str(&s);
                        out.push('\n');
                    }
                }
            }
        }
        out
    } else {
        std::fs::read_to_string(p).unwrap_or_default()
    }
}

pub(super) fn headless_editor_step<F>(
    ctx: &egui::Context,
    id: egui::Id,
    content: &mut String,
    cursor_char: Option<usize>,
    events: Vec<egui::Event>,
    mut after_show: F,
) -> (Option<usize>, bool)
where
    F: FnMut(&egui::Context, &egui::Ui, &egui::text_edit::TextEditOutput, &mut String) -> bool,
{
    let mut raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(1024.0, 768.0),
        )),
        ..Default::default()
    };
    for ev in &events {
        if let egui::Event::Key { modifiers, .. } = ev {
            raw.modifiers = *modifiers;
        }
    }
    raw.events = events;

    let mut changed = false;
    let mut final_cursor = None;

    let _ = ctx.run(raw, |ctx| {
        capture_line_shortcuts(ctx);
        egui::CentralPanel::default().show(ctx, |ui| {
            let te_out = egui::TextEdit::multiline(content)
                .id(id)
                .code_editor()
                .show(ui);

            if let Some(pos) = cursor_char {
                let mut st = te_out.state.clone();
                st.cursor.set_char_range(Some(egui::text::CCursorRange::one(
                    egui::text::CCursor::new(pos),
                )));
                st.store(ctx, id);
                ctx.memory_mut(|m| m.request_focus(id));
            }

            if after_show(ctx, ui, &te_out, content) {
                changed = true;
            }

            if let Some(st) = egui::TextEdit::load_state(ctx, id) {
                if let Some(cr) = st.cursor.char_range() {
                    final_cursor = Some(cr.primary.index);
                }
            }
        });
    });

    (final_cursor, changed)
}


/// Führt den kompletten mehrstufigen Self-Test inkl. Parity-Audit-, Layout-, Settings-, Agent- & Stress-Audit aus.
pub fn run_full_self_test() -> SelfTestReport {
    let start_all = Instant::now();
    let mut cases = Vec::new();
    let thin_languages = editor_ui::run_library_and_editor_checks(&mut cases);
    let (missing_lsp_servers, layout_findings) = system::run_system_and_layout_checks(&mut cases);
    let (parity_score_pct, missing_ide_features, missing_settings, agent_chat_findings) =
        audits::run_parity_and_ux_audits(&mut cases);
    workflow::run_workflow_checks(&mut cases);
    integrity::run_integrity_checks(&mut cases);
    browser_live_stage::run_browser_live_stage_checks(&mut cases);
    ui_matrix::run_ui_matrix_checks(&mut cases);
    subsystems::run_subsystem_checks(&mut cases);
    ide_depth::run_ide_depth_checks(&mut cases);

    SelfTestReport {
        cases,
        total_ms: start_all.elapsed().as_millis(),
        thin_languages,
        missing_lsp_servers,
        parity_score_pct,
        missing_ide_features,
        missing_settings,
        layout_findings,
        agent_chat_findings,
    }
}
