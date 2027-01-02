use eframe::egui::{self, RichText};
#[cfg(feature = "maintainer-qa")]
use eframe::egui::{Color32, Margin, Rounding, Stroke};

#[cfg(feature = "maintainer-qa")]
use crate::controller;
#[cfg(feature = "maintainer-qa")]
use crate::editor::EditorTab;
use crate::model::CodeCraftModel;

use crate::self_test::*;
#[cfg(feature = "maintainer-qa")]
use crate::self_test::scanner::qa_picker;

#[cfg(feature = "maintainer-qa")]
mod ai_tab;
#[cfg(feature = "maintainer-qa")]
mod snippet_audit_ui;
#[cfg(feature = "maintainer-qa")]
mod qa_picker;
mod results;

#[cfg(feature = "maintainer-qa")]
fn open_qa_file_in_editor(m: &mut CodeCraftModel, pb: std::path::PathBuf) {
    if let Some(ws) = m.workspace_root.as_deref() {
        m.lsp.start_for_file(&pb, ws);
    }
    if let Some(idx) = m.tabs.iter().position(|t| t.path.as_ref() == Some(&pb)) {
        m.active_tab = idx;
        m.welcome_active = false;
    } else if let Ok(tab) = EditorTab::from_file(pb) {
        m.tabs.push(tab);
        let idx = m.tabs.len() - 1;
        m.active_tab = idx;
        m.welcome_active = false;
        m.status_message = m.tabs[idx].title.clone();
    }
    m.ensure_groups();
    if !m.groups.is_empty() {
        let g_idx = m.active_group.min(m.groups.len() - 1);
        let g = &mut m.groups[g_idx];
        if let Some(pos) = g.tabs.iter().position(|&t| t == m.active_tab) {
            g.active_tab = pos;
        } else {
            g.tabs.push(m.active_tab);
            g.active_tab = g.tabs.len() - 1;
        }
    }
}

#[cfg(feature = "maintainer-qa")]
pub(super) fn qa_card_frame(ctx: &egui::Context) -> egui::Frame {
    let th = crate::ui::theme::current(ctx);
    egui::Frame::none()
        .fill(th.bg_input)
        .stroke(Stroke::new(1.0_f32, th.border))
        .rounding(Rounding::same(6.0_f32))
        .inner_margin(Margin::same(10.0_f32))
}

#[cfg(feature = "maintainer-qa")]
fn append_custom_note(prompt: &mut String, custom_note: &str) {
    let trimmed = custom_note.trim();
    if !trimmed.is_empty() {
        prompt.push_str("\n\n### Zusätzlicher Nutzer-Fokus / Änderungswunsch:\n");
        prompt.push_str(trimmed);
        prompt.push('\n');
    }
}

pub fn render_self_test_window(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    let shortcut = ctx.input(|i| i.modifiers.command && i.modifiers.alt && i.key_pressed(egui::Key::T));
    if shortcut {
        m.self_test_visible = true;
        m.self_test_report = Some(run_full_self_test());
    }

    if !m.self_test_visible {
        return;
    }

    #[cfg(feature = "maintainer-qa")]
    let (self_root, ws_has_src) = {
        let self_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let ws_has_src = m
            .workspace_root
            .as_ref()
            .map(|w| w != &self_root && w.join("src").is_dir())
            .unwrap_or(false);

        let needs_init = qa_picker().lock().map(|st| !st.initialized).unwrap_or(false);
        if needs_init {
            let init_root = if self_root.join("src").is_dir() {
                self_root.clone()
            } else if let Some(ref ws) = m.workspace_root {
                ws.clone()
            } else {
                self_root.clone()
            };
            let scanned = scan_qa_files(&init_root);
            if let Ok(mut st) = qa_picker().lock() {
                st.root = init_root;
                st.files = scanned;
                st.initialized = true;
            }
        }
        (self_root, ws_has_src)
    };

    let mut open = m.self_test_visible;
    let mut trigger_rerun = false;
    #[cfg(feature = "maintainer-qa")]
    let mut trigger_self_optimize = false;
    #[cfg(feature = "maintainer-qa")]
    let mut trigger_auto_guard = false;
    #[cfg(feature = "maintainer-qa")]
    let mut trigger_ai: Option<AiAuditFocus> = None;
    #[cfg(feature = "maintainer-qa")]
    let mut trigger_custom_prompt = false;
    #[cfg(feature = "maintainer-qa")]
    let mut open_file_path: Option<std::path::PathBuf> = None;
    #[cfg(feature = "maintainer-qa")]
    let mut rescan_root: Option<std::path::PathBuf> = None;

    #[cfg(feature = "maintainer-qa")]
    let tab_id = egui::Id::new("qa_window_active_tab");
    #[cfg(feature = "maintainer-qa")]
    let note_id = egui::Id::new("qa_window_custom_note");
    #[cfg(feature = "maintainer-qa")]
    let auto_fix_id = egui::Id::new("qa_window_audit_auto_fix");
    #[cfg(feature = "maintainer-qa")]
    let mut active_tab: u8 = ctx.data_mut(|d| *d.get_temp_mut_or(tab_id, 0u8));
    #[cfg(feature = "maintainer-qa")]
    let mut custom_note: String = ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(note_id).clone());
    #[cfg(feature = "maintainer-qa")]
    let mut audit_auto_fix: bool = ctx.data_mut(|d| *d.get_temp_mut_or(auto_fix_id, true));

    let win_title = if cfg!(feature = "maintainer-qa") {
        "CodeCraft QA, Parity-Audit & KI-Audit (Strg+Alt+T)"
    } else {
        "CodeCraft System-Self-Test (Nur Diagnose · Strg+Alt+T)"
    };

    let screen = ctx.screen_rect();
    let max_w = (screen.width() - 48.0_f32).max(520.0_f32);
    let max_h = (screen.height() - 64.0_f32).max(400.0_f32);
    let def_w = 880.0_f32.min(max_w);
    let def_h = 660.0_f32.min(max_h);

    egui::Window::new(win_title)
        .open(&mut open)
        .default_size([def_w, def_h])
        .min_width(520.0_f32)
        .min_height(380.0_f32)
        .max_width(max_w)
        .max_height(max_h)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(format!("🧪 {}", m.strings.t("qa_win.open_btn"))).clicked() {
                    m.show_workspace_qa = true;
                }
            });
            ui.separator();
            let content_w = ui.available_width();

            // Kopfzeile 1: Ampel links, Schnell-Buttons rechts (ohne ProgressBar-Konflikt)
            ui.horizontal(|ui| {
                results::render_summary_counts(ui, m);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    #[cfg(feature = "maintainer-qa")]
                    if m.self_test_report.is_some()
                        && ui
                            .button(
                                RichText::new("📋 Audit-Report")
                                    .strong()
                                    .color(Color32::from_rgb(120, 230, 160)),
                            )
                            .on_hover_text(t("Generates a read-only Markdown audit report (no automatic code edits)", "Erzeugt einen Read-Only Markdown-Audit-Bericht (kein automatisches Umschreiben)"))
                            .clicked()
                    {
                        trigger_self_optimize = true;
                    }
                    if let Some(rep) = m.self_test_report.as_ref() {
                        if ui
                            .button("📋 Bug-Report")
                            .on_hover_text(t("Copies anonymized system & self-test data for a GitHub issue", "Kopiert anonymisierte System- & Self-Test-Daten für ein GitHub-Issue"))
                            .clicked()
                        {
                            ctx.copy_text(build_bug_report_markdown(rep));
                            m.status_message = t("Bug report diagnostics copied to clipboard.", "Bug-Report-Diagnose in die Zwischenablage kopiert.").into();
                        }
                    }
                    if ui
                        .button("▶ Tests")
                        .on_hover_text(t("Re-run all local self-tests", "Alle lokalen Self-Tests neu ausführen"))
                        .clicked()
                    {
                        trigger_rerun = true;
                    }
                });
            });

            // Kopfzeile 2: Parity-Balken sauber über die Innenbreite
            ui.add_space(4.0_f32);
            results::render_summary_progress(ui, m, content_w);
            ui.add_space(6.0_f32);

            #[cfg(feature = "maintainer-qa")]
            {
                let (sel_count, total_count, sel_tokens) = qa_picker()
                    .lock()
                    .map(|st| {
                        let toks: usize = st
                            .files
                            .iter()
                            .filter(|e| st.selected.contains(&e.rel_path))
                            .map(|e| e.approx_tokens)
                            .sum();
                        (st.selected.len(), st.files.len(), toks)
                    })
                    .unwrap_or((0, 0, 0));

                // 3 klare Tabs
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut active_tab, 0, "Tests & Score");
                    ui.selectable_value(&mut active_tab, 1, "KI-Audit & Auto-Fix");
                    ui.selectable_value(
                        &mut active_tab,
                        2,
                        format!("Dateien ({} / {})", sel_count, total_count),
                    );
                });
                ui.separator();

                match active_tab {
                    0 => {
                        ui.horizontal_wrapped(|ui| {
                            let mut live_links = is_live_link_check_enabled();
                            if ui
                                .checkbox(&mut live_links, "Live-Link-Check (HTTP)")
                                .on_hover_text(t("Verify external URLs live via HTTP during self-test", "Externe URLs beim Self-Test live per HTTP prüfen"))
                                .changed()
                            {
                                set_live_link_check(live_links);
                            }
                            if ui.small_button(t("▶ Re-run all tests", "▶ Alle Tests neu ausführen")).clicked() {
                                trigger_rerun = true;
                            }
                        });
                        ui.add_space(4.0_f32);
                        results::render_results(ui, m);
                    }
                    1 => {
                        ai_tab::render_ai_tab(
                            ui,
                            ctx,
                            m,
                            &mut ai_tab::AiTabState {
                            active_tab: &mut active_tab,
                            custom_note: &mut custom_note,
                            audit_auto_fix: &mut audit_auto_fix,
                            sel_count,
                            sel_tokens,
                            trigger_custom_prompt: &mut trigger_custom_prompt,
                            trigger_self_optimize: &mut trigger_self_optimize,
                            trigger_auto_guard: &mut trigger_auto_guard,
                            trigger_ai: &mut trigger_ai,
                            },
                        );
                    }
                    _ => {
                        qa_picker::render_qa_picker(
                            ui,
                            m,
                            &self_root,
                            ws_has_src,
                            &mut open_file_path,
                            &mut rescan_root,
                        );
                    }
                }
            }

            #[cfg(not(feature = "maintainer-qa"))]
            {
                ui.horizontal_wrapped(|ui| {
                    let mut live_links = is_live_link_check_enabled();
                    if ui
                        .checkbox(&mut live_links, "Live-Link-Check (HTTP)")
                        .on_hover_text(t("Verify external URLs live via HTTP during self-test", "Externe URLs beim Self-Test live per HTTP prüfen"))
                        .changed()
                    {
                        set_live_link_check(live_links);
                    }
                    ui.label(
                        RichText::new(t("Diagnostics check only (no automatic changes).", "Nur Diagnose-Check (keine automatischen Änderungen)."))
                            .size(11.0_f32)
                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
                    );
                });
                ui.separator();
                results::render_results(ui, m);
            }
        });

    #[cfg(feature = "maintainer-qa")]
    ctx.data_mut(|d| {
        d.insert_temp(tab_id, active_tab);
        d.insert_temp(note_id, custom_note.clone());
        d.insert_temp(auto_fix_id, audit_auto_fix);
    });

    m.self_test_visible = open;

    #[cfg(feature = "maintainer-qa")]
    {
        if let Some(target_root) = rescan_root {
            let scanned = scan_qa_files(&target_root);
            let valid: std::collections::BTreeSet<String> =
                scanned.iter().map(|e| e.rel_path.clone()).collect();
            if let Ok(mut st) = qa_picker().lock() {
                st.root = target_root;
                st.files = scanned;
                st.selected.retain(|p| valid.contains(p));
                st.initialized = true;
            }
        }
        if let Some(path) = open_file_path {
            open_qa_file_in_editor(m, path);
        }
    }
    if trigger_rerun {
        m.self_test_report = Some(run_full_self_test());
    }
    #[cfg(feature = "maintainer-qa")]
    {
        if trigger_custom_prompt {
            let rep = m.self_test_report.clone().unwrap_or_else(run_full_self_test);
            let files_section = build_selected_files_prompt_section();
            let mut prompt = format!(
                "Du bist der CodeCraft QA- & Refactoring-Assistent.\n\
                 Aktueller Self-Test-Status: {} PASS, {} WARN, {} FAIL ({} ms, Parity {} %).\n\
                 Gehe konkret auf den folgenden Änderungswunsch ein. Prüfe betroffene Stellen per read_file und nutze für Code-Änderungen gezielt edit_file.\n\n\
                 ### Individueller Wunsch / Auftrag:\n{}\n",
                rep.passed(),
                rep.warned(),
                rep.failed(),
                rep.total_ms,
                rep.parity_score_pct,
                custom_note.trim()
            );
            prompt.push_str(&files_section);
            m.self_test_report = Some(rep);
            m.show_right_chat = true;
            controller::send_agent_message(m, Some(prompt));
            m.status_message = "Individueller QA-Auftrag an KI-Agenten gesendet.".into();
        }
        if trigger_self_optimize {
            let rep = m.self_test_report.clone().unwrap_or_else(run_full_self_test);
            let mut prompt = build_self_optimize_prompt(&rep);
            append_custom_note(&mut prompt, &custom_note);
            let files_section = build_selected_files_prompt_section();
            prompt.push_str(&files_section);
            m.self_test_report = Some(rep);
            m.show_right_chat = true;
            controller::send_agent_message(m, Some(prompt));
            m.status_message = "KI-Selbst-Optimierung (Clippy + Performance + Modularisierung) gestartet.".into();
        }
        if trigger_auto_guard {
            verify_and_guard_last_changeset(m);
        }
        if let Some(focus) = trigger_ai {
            if let Some(ref rep) = m.self_test_report {
                let mut prompt = build_ai_qa_prompt_with_mode(rep, focus, audit_auto_fix);
                append_custom_note(&mut prompt, &custom_note);
                let files_section = build_selected_files_prompt_section();
                if files_section.is_empty() {
                    let overview = crate::self_test::scanner::build_focus_files_overview(focus);
                    prompt.push_str(&overview);
                } else {
                    prompt.push_str(&files_section);
                }
                m.show_right_chat = true;
                controller::send_agent_message(m, Some(prompt));
                m.status_message = match (audit_auto_fix, files_section.is_empty()) {
                    (true, true) => t("QA audit (Analysis + Top-1 Fix) sent to AI agent.", "QA-Audit (Analyse + Top-1-Fix) an KI-Agenten gesendet.").into(),
                    (true, false) => t("QA audit (Analysis + Top-1 Fix incl. files) sent to AI agent.", "QA-Audit (Analyse + Top-1-Fix inkl. Dateien) an KI-Agenten gesendet.").into(),
                    (false, true) => t("QA audit (Analysis Only / Plan) sent to AI agent.", "QA-Audit (Nur Analyse / Plan) an KI-Agenten gesendet.").into(),
                    (false, false) => t("QA audit (Analysis Only incl. files) sent to AI agent.", "QA-Audit (Nur Analyse inkl. Dateien) an KI-Agenten gesendet.").into(),
                };
            }
        }
    }
}
