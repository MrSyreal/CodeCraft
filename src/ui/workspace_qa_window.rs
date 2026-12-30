use crate::diagnostics::workspace_qa::{
    format_markdown_report, run_workspace_qa, StageStatus, WorkspaceQaOptions,
};
use crate::model::CodeCraftModel;
use crate::sandbox::worktree::{
    apply_worktree_to_workspace, create_worktree_session, diff_summary, discard_worktree,
    verify_worktree,
};
use crate::ui::settings::prefs::IdePrefs;
use eframe::egui::{self, Color32, RichText};
use std::path::PathBuf;

fn active_workspace(m: &CodeCraftModel) -> PathBuf {
    m.workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")))
}

fn status_color(status: StageStatus) -> Color32 {
    match status {
        StageStatus::Pass => Color32::from_rgb(78, 195, 115),
        StageStatus::Warn => Color32::from_rgb(230, 180, 70),
        StageStatus::Fail => Color32::from_rgb(225, 85, 85),
        StageStatus::Skipped => Color32::from_rgb(145, 150, 160),
    }
}

fn run_qa_for_current_target(m: &mut CodeCraftModel) {
    let opts = WorkspaceQaOptions::from_live_settings();
    let rep = if let Some(sess) = &m.active_worktree {
        verify_worktree(sess, &opts)
    } else {
        run_workspace_qa(&active_workspace(m), &opts)
    };
    m.status_message = format!(
        "QA [{}] — {} ({} Stufen)",
        rep.overall.badge(),
        rep.project_kind.label(),
        rep.stages.len()
    );
    m.last_workspace_qa = Some(rep);
}

fn apply_active_worktree(m: &mut CodeCraftModel) {
    let Some(sess) = m.active_worktree.take() else {
        return;
    };
    match apply_worktree_to_workspace(&sess) {
        Ok(files) => {
            crate::controller::refresh_explorer(m);
            m.status_message = format!(
                "✅ Worktree übernommen ({} Datei(en) aktualisiert)",
                files.len()
            );
        }
        Err(e) => {
            m.status_message = format!("❌ Worktree-Übernahme fehlgeschlagen: {e}");
            m.active_worktree = Some(sess);
        }
    }
}

fn discard_active_worktree(m: &mut CodeCraftModel) {
    let Some(sess) = m.active_worktree.take() else {
        return;
    };
    match discard_worktree(&sess) {
        Ok(()) => m.status_message = "🗑 Worktree-Sandbox verworfen.".into(),
        Err(e) => m.status_message = format!("⚠ Verwerfen: {e}"),
    }
}

/// Kompaktes Worktree-Banner direkt im Agent-Chat-Panel, sobald eine isolierte Session aktiv ist.
pub fn render_chat_banner(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let Some(sess) = m.active_worktree.clone() else {
        return;
    };
    let diff = diff_summary(&sess).unwrap_or_default();
    let lbl_verify = m.strings.t("qa_win.wt_verify").to_string();
    let lbl_apply = m.strings.t("qa_win.wt_apply").to_string();
    let lbl_discard = m.strings.t("qa_win.wt_discard").to_string();
    let lbl_open = m.strings.t("qa_win.open_btn").to_string();

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(
                Color32::from_rgb(95, 185, 245),
                format!("🛡 {} ({})", sess.backend.label(), diff.changed_files.len()),
            );
            if !diff.stat_text.is_empty() {
                ui.label(RichText::new(diff.stat_text.lines().last().unwrap_or("")).small());
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.small_button(format!("🧪 {}", lbl_verify)).clicked() {
                run_qa_for_current_target(m);
                m.show_workspace_qa = true;
            }
            if ui.small_button(format!("✅ {}", lbl_apply)).clicked() {
                apply_active_worktree(m);
            }
            if ui.small_button(format!("🗑 {}", lbl_discard)).clicked() {
                discard_active_worktree(m);
            }
            if ui.small_button(format!("📋 {}", lbl_open)).clicked() {
                m.show_workspace_qa = true;
            }
        });
    });
}

/// Zentrales Projekt-QA- & Worktree-Center (verfügbar in allen Builds).
pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.show_workspace_qa {
        return;
    }

    let title = format!("🧪 {}", m.strings.t("qa_win.title"));
    let mut open = m.show_workspace_qa;

    egui::Window::new(title)
        .id(egui::Id::new("codecraft_workspace_qa_window"))
        .open(&mut open)
        .default_size([760.0, 560.0])
        .resizable(true)
        .show(ctx, |ui| {
            let mut p = IdePrefs::get(ctx);
            let before = p.clone();

            let lbl_hyg = m.strings.t("settings.qa.check_hygiene").to_string();
            let lbl_bld = m.strings.t("settings.qa.check_build").to_string();
            let lbl_tst = m.strings.t("settings.qa.check_tests").to_string();
            let lbl_ff = m.strings.t("settings.qa.fail_fast").to_string();
            let lbl_wt = m.strings.t("settings.qa.worktree_isolation").to_string();
            let lbl_rep = m.strings.t("settings.qa.write_report").to_string();
            let lbl_r_off = m.strings.t("settings.qa.report_off").to_string();
            let lbl_r_fail = m.strings.t("settings.qa.report_on_fail").to_string();
            let lbl_r_all = m.strings.t("settings.qa.report_always").to_string();

            // 1. Was & Wie prüfen (direkt synchron mit den Einstellungen)
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.qa_check_hygiene, &lbl_hyg);
                    ui.checkbox(&mut p.qa_check_build, &lbl_bld);
                    ui.checkbox(&mut p.qa_check_tests, &lbl_tst);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.qa_fail_fast, &lbl_ff);
                    ui.checkbox(&mut p.qa_worktree_isolation, &lbl_wt);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(&lbl_rep);
                    for (id, lbl) in [
                        ("off", lbl_r_off.as_str()),
                        ("on_fail", lbl_r_fail.as_str()),
                        ("always", lbl_r_all.as_str()),
                    ] {
                        if ui.selectable_label(p.qa_write_report == id, lbl).clicked() {
                            p.qa_write_report = id.to_string();
                        }
                    }
                });
            });

            if p != before {
                p.set(ctx, m);
            }

            ui.add_space(6.0);

            // 2. Worktree-Sandbox-Steuerung
            let lbl_wt_hdr = m.strings.t("qa_win.wt_header").to_string();
            let lbl_wt_none = m.strings.t("qa_win.wt_none").to_string();
            let lbl_wt_new = m.strings.t("qa_win.wt_create").to_string();
            let lbl_wt_ver = m.strings.t("qa_win.wt_verify").to_string();
            let lbl_wt_app = m.strings.t("qa_win.wt_apply").to_string();
            let lbl_wt_dis = m.strings.t("qa_win.wt_discard").to_string();

            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(format!("🛡 {}", lbl_wt_hdr));
                if let Some(sess) = m.active_worktree.clone() {
                    let diff = diff_summary(&sess).unwrap_or_default();
                    ui.label(format!(
                        "{} · {} ({} Datei(en))",
                        sess.backend.label(),
                        sess.sandbox_path.display(),
                        diff.changed_files.len()
                    ));
                    if !diff.stat_text.is_empty() {
                        ui.label(RichText::new(&diff.stat_text).monospace().small());
                    }
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(format!("🧪 {}", lbl_wt_ver)).clicked() {
                            run_qa_for_current_target(m);
                        }
                        if ui.button(format!("✅ {}", lbl_wt_app)).clicked() {
                            apply_active_worktree(m);
                        }
                        if ui.button(format!("🗑 {}", lbl_wt_dis)).clicked() {
                            discard_active_worktree(m);
                        }
                    });
                } else {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&lbl_wt_none);
                        if ui.button(format!("➕ {}", lbl_wt_new)).clicked() {
                            let ws = active_workspace(m);
                            match create_worktree_session(&ws, "manual") {
                                Ok(sess) => {
                                    m.status_message = format!(
                                        "🛡 Worktree bereit ({})",
                                        sess.backend.label()
                                    );
                                    m.active_worktree = Some(sess);
                                }
                                Err(e) => m.status_message = format!("❌ Worktree: {e}"),
                            }
                        }
                    });
                }
            });

            ui.add_space(6.0);

            // 3. Aktionsleiste
            let lbl_run = m.strings.t("qa_win.run_now").to_string();
            let lbl_ai = m.strings.t("qa_win.send_to_ai").to_string();
            let lbl_copy = m.strings.t("qa_win.copy_md").to_string();

            ui.horizontal_wrapped(|ui| {
                if ui.button(format!("▶ {}", lbl_run)).clicked() {
                    run_qa_for_current_target(m);
                }
                if let Some(rep) = m.last_workspace_qa.clone() {
                    if ui.button(format!("🤖 {}", lbl_ai)).clicked() {
                        let md = format_markdown_report(&rep);
                        m.show_right_chat = true;
                        crate::controller::send_agent_message(
                            m,
                            Some(format!(
                                "Analysiere diesen Projekt-QA-Report, behebe alle Befunde sauber und verifiziere das Ergebnis erneut per workspace_qa:\n\n{md}"
                            )),
                        );
                    }
                    if ui.button(format!("📋 {}", lbl_copy)).clicked() {
                        ctx.copy_text(format_markdown_report(&rep));
                        m.status_message = "QA-Report als Markdown kopiert.".into();
                    }
                }
            });

            ui.separator();

            // 4. Report-Ansicht
            let lbl_no_rep = m.strings.t("qa_win.no_report").to_string();
            let lbl_find = m.strings.t("qa_win.findings").to_string();

            egui::ScrollArea::vertical().show(ui, |ui| {
                let Some(rep) = &m.last_workspace_qa else {
                    ui.label(&lbl_no_rep);
                    return;
                };
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(
                        status_color(rep.overall),
                        RichText::new(format!("[{}]", rep.overall.badge())).strong(),
                    );
                    ui.label(format!(
                        "{} · Sandbox: {} · {} Profile",
                        rep.project_kind.label(),
                        rep.sandbox_backend,
                        rep.detected_profiles
                    ));
                });
                if let Some(md_p) = &rep.report_md_path {
                    ui.label(RichText::new(format!("Report: {md_p}")).small());
                }
                ui.add_space(4.0);
                for st in &rep.stages {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            status_color(st.status),
                            RichText::new(format!("[{}]", st.status.badge())).strong(),
                        );
                        ui.strong(&st.stage);
                        ui.label(format!("({} ms) — {}", st.duration_ms, st.summary));
                    });
                    if !st.findings.is_empty() {
                        ui.indent(st.stage.as_str(), |ui| {
                            ui.label(RichText::new(&lbl_find).small().strong());
                            for f in &st.findings {
                                ui.label(RichText::new(format!("• {f}")).monospace().small());
                            }
                        });
                    }
                }
            });
        });

    m.show_workspace_qa = open;
}
