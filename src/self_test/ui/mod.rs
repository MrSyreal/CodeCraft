use eframe::egui::{self, RichText};
#[cfg(feature = "maintainer-qa")]
use eframe::egui::Color32;

#[cfg(feature = "maintainer-qa")]
use crate::controller;
#[cfg(feature = "maintainer-qa")]
use crate::editor::EditorTab;
use crate::model::CodeCraftModel;

use crate::self_test::*;
#[cfg(feature = "maintainer-qa")]
use crate::self_test::scanner::qa_picker;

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

pub fn render_self_test_window(m: &mut CodeCraftModel, ctx: &egui::Context) {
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
    let mut open_file_path: Option<std::path::PathBuf> = None;
    #[cfg(feature = "maintainer-qa")]
    let mut rescan_root: Option<std::path::PathBuf> = None;

    let win_title = if cfg!(feature = "maintainer-qa") {
        "CodeCraft QA, Parity-Audit & KI-Audit (Strg+Alt+T)"
    } else {
        "CodeCraft System-Self-Test (Nur Diagnose · Strg+Alt+T)"
    };

    egui::Window::new(win_title)
        .open(&mut open)
        .default_width(820.0)
        .default_height(640.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut live_links = is_live_link_check_enabled();
                if ui
                    .checkbox(&mut live_links, "Live-Link-Check (HTTP)")
                    .on_hover_text("Externe URLs beim Self-Test live per HTTP prüfen")
                    .changed()
                {
                    set_live_link_check(live_links);
                }
                if ui.button("▶ Alle Tests ausführen").clicked() {
                    trigger_rerun = true;
                }
                #[cfg(not(feature = "maintainer-qa"))]
                ui.label(
                    RichText::new("Nur Diagnose-Check (keine automatischen Änderungen).")
                        .size(11.0)
                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                );
                #[cfg(feature = "maintainer-qa")]
                if m.self_test_report.is_some() {
                    if ui
                        .button(RichText::new("✦ Gesamt-Audit an KI").color(Color32::from_rgb(255, 214, 102)))
                        .clicked()
                    {
                        trigger_ai = Some(AiAuditFocus::Full);
                    }
                    if ui.button("📐 Layout optimieren").clicked() {
                        trigger_ai = Some(AiAuditFocus::Layout);
                    }
                    if ui.button("⚙ Einstellungen & Lücken").clicked() {
                        trigger_ai = Some(AiAuditFocus::SettingsAndGaps);
                    }
                    if ui.button("🤖 Agent-Chat verbessern").clicked() {
                        trigger_ai = Some(AiAuditFocus::AgentChat);
                    }
                    if ui.button("🚀 Public-Readiness").clicked() {
                        trigger_ai = Some(AiAuditFocus::PublicReadiness);
                    }
                    if ui
                        .button(RichText::new("⚡ Selbst-Optimierung (KI)").color(Color32::from_rgb(120, 230, 160)))
                        .on_hover_text("Sammelt Clippy-Warnungen, große Dateien & langsame Checks und startet eine fokussierte KI-Optimierung")
                        .clicked()
                    {
                        trigger_self_optimize = true;
                    }
                    if m.last_agent_changeset.is_some()
                        && ui
                            .button(RichText::new("🛡 Auto-Verify & Guard").color(Color32::from_rgb(130, 195, 255)))
                            .on_hover_text("Prüft das letzte Agent-ChangeSet mit cargo check + Self-Test und rollt bei Fehler automatisch zurück")
                            .clicked()
                    {
                        trigger_auto_guard = true;
                    }
                }
            });
            ui.separator();

            #[cfg(feature = "maintainer-qa")]
            {
                qa_picker::render_qa_picker(ui, m, &self_root, ws_has_src, &mut open_file_path, &mut rescan_root);
                ui.separator();
            }
            results::render_results(ui, m);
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
        if trigger_self_optimize {
            let rep = m.self_test_report.clone().unwrap_or_else(run_full_self_test);
            let prompt = build_self_optimize_prompt(&rep);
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
                let mut prompt = build_ai_qa_prompt(rep, focus);
                let files_section = build_selected_files_prompt_section();
                prompt.push_str(&files_section);
                m.show_right_chat = true;
                controller::send_agent_message(m, Some(prompt));
                m.status_message = if files_section.is_empty() {
                    "QA-Audit an KI-Agenten gesendet (Chat geöffnet).".into()
                } else {
                    "QA-Audit inkl. ausgewählter Dateien an KI-Agenten gesendet.".into()
                };
            }
        }
    }
}
