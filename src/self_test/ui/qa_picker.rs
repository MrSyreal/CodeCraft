use eframe::egui::{self, Color32, RichText};

use crate::model::CodeCraftModel;
use crate::self_test::scanner::{focus_matches_file, qa_picker};
use crate::self_test::*;

pub(super) fn render_qa_picker(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    self_root: &std::path::PathBuf,
    ws_has_src: bool,
    open_file_path: &mut Option<std::path::PathBuf>,
    rescan_root: &mut Option<std::path::PathBuf>,
) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    let Ok(mut guard) = qa_picker().lock() else {
        return;
    };
    let st = &mut *guard;

    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("Quelle: {}", st.root.display()))
                .size(11.5_f32)
                .color(Color32::from_rgb(165, 165, 165)),
        );
        if ui.small_button("↻ Neu scannen").clicked() {
            *rescan_root = Some(st.root.clone());
        }
        if ws_has_src {
            if let Some(ref ws) = m.workspace_root {
                if st.root == *self_root {
                    if ui.small_button("→ Workspace scannen").clicked() {
                        *rescan_root = Some(ws.clone());
                    }
                } else if ui.small_button("→ CodeCraft scannen").clicked() {
                    *rescan_root = Some(self_root.clone());
                }
            }
        }
    });

    ui.add_space(4.0_f32);
    let filter_w = (ui.available_width() - 80.0_f32).clamp(180.0_f32, 620.0_f32);
    ui.horizontal(|ui| {
        ui.label("Filter:");
        let f_resp = ui.add(
            egui::TextEdit::singleline(&mut st.filter)
                .hint_text("Dateiname, Bereich oder Befund (z. B. chat, unwrap, QA)...")
                .desired_width(filter_w),
        );
        crate::ui::clipboard_menu::attach_text_edit_context_menu(&f_resp, &mut st.filter, false);
        if !st.filter.is_empty() && ui.small_button("×").clicked() {
            st.filter.clear();
        }
    });

    let filter_lc = st.filter.trim().to_lowercase();
    let matches_filter = |e: &QaFileEntry| -> bool {
        if filter_lc.is_empty() {
            return true;
        }
        e.rel_path.to_lowercase().contains(&filter_lc)
            || e.area_label.to_lowercase().contains(&filter_lc)
            || e.findings.iter().any(|f| f.to_lowercase().contains(&filter_lc))
    };

    ui.add_space(4.0_f32);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new("Schnellauswahl:").size(11.0_f32));
        if ui.small_button(t("All", "Alle")).clicked() {
            for e in st.files.iter().filter(|e| matches_filter(e)) {
                st.selected.insert(e.rel_path.clone());
            }
        }
        if ui.small_button(t("None", "Keine")).clicked() {
            st.selected.clear();
        }
        if ui.small_button("Mit Befunden").clicked() {
            st.selected.clear();
            for e in st.files.iter().filter(|e| !e.findings.is_empty()) {
                st.selected.insert(e.rel_path.clone());
            }
        }
        for (label, focus) in [
            ("Layout", AiAuditFocus::Layout),
            (t("Settings", "Einstellungen"), AiAuditFocus::SettingsAndGaps),
            ("Agent-Chat", AiAuditFocus::AgentChat),
            ("Public-Ready", AiAuditFocus::PublicReadiness),
            ("Sicherheit", AiAuditFocus::Security),
            ("Performance", AiAuditFocus::Performance),
            ("Refactoring", AiAuditFocus::Refactoring),
            ("Editor/LSP", AiAuditFocus::EditorLsp),
            ("UX/i18n", AiAuditFocus::UxI18n),
            ("Git/Sync", AiAuditFocus::GitDiffSync),
            ("Build/DAP", AiAuditFocus::BuildTerminalDebug),
            ("Tests", AiAuditFocus::TestCoverage),
            (t("Stability", "Stabilität"), AiAuditFocus::ErrorStability),
        ] {
            if ui.small_button(label).clicked() {
                st.selected.clear();
                for e in st.files.iter().filter(|e| focus_matches_file(focus, e)) {
                    st.selected.insert(e.rel_path.clone());
                }
            }
        }
    });

    let (sel_lines, sel_tokens) = st
        .files
        .iter()
        .filter(|e| st.selected.contains(&e.rel_path))
        .fold((0usize, 0usize), |(l, t), e| (l + e.lines, t + e.approx_tokens));

    ui.add_space(4.0_f32);
    ui.horizontal_wrapped(|ui| {
        ui.checkbox(&mut st.include_content, t("Attach file contents with line numbers", "Dateiinhalte mit Zeilennummern anhängen"));
        let budget_col = if st.include_content && sel_tokens > 6000 {
            Color32::from_rgb(230, 195, 90)
        } else {
            Color32::from_rgb(160, 160, 160)
        };
        let warn_suffix = if st.include_content && sel_tokens > 6000 {
            " (groß — ggf. weniger wählen oder 16k/32k-Modell)"
        } else {
            ""
        };
        ui.label(
            RichText::new(format!(
                "~{} Zeilen · ~{} Tokens{}",
                sel_lines, sel_tokens, warn_suffix
            ))
            .size(11.0_f32)
            .color(budget_col),
        );
    });

    ui.separator();

    let list_h = (ui.available_height() - 26.0_f32).max(160.0_f32);
    egui::ScrollArea::vertical()
        .id_salt("qa_files_scroll")
        .max_height(list_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let row_w = (ui.available_width() - 12.0_f32).max(260.0_f32);
            let left_w = (row_w - 72.0_f32).max(180.0_f32);
            let mut shown = 0usize;
            for entry in &st.files {
                if !matches_filter(entry) {
                    continue;
                }
                shown += 1;
                let mut checked = st.selected.contains(&entry.rel_path);
                ui.horizontal(|ui| {
                    ui.allocate_ui(egui::vec2(left_w, 0.0_f32), |ui| {
                        ui.horizontal(|ui| {
                            if ui.checkbox(&mut checked, "").changed() {
                                if checked {
                                    st.selected.insert(entry.rel_path.clone());
                                } else {
                                    st.selected.remove(&entry.rel_path);
                                }
                            }
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    let path_resp = ui.add(
                                        egui::Label::new(
                                            RichText::new(&entry.rel_path)
                                                .monospace()
                                                .size(11.5_f32)
                                                .color(Color32::from_rgb(225, 225, 225)),
                                        )
                                        .sense(egui::Sense::click()),
                                    );
                                    path_resp.context_menu(|ui| {
                                        if ui.button("Relativen Pfad kopieren").clicked() {
                                            ui.ctx().copy_text(entry.rel_path.clone());
                                            ui.close_menu();
                                        }
                                        if ui.button("Absoluten Pfad kopieren").clicked() {
                                            ui.ctx().copy_text(st.root.join(&entry.rel_path).display().to_string());
                                            ui.close_menu();
                                        }
                                        ui.separator();
                                        if ui.button(t("Open in Editor", "Im Editor öffnen")).clicked() {
                                            *open_file_path = Some(st.root.join(&entry.rel_path));
                                            ui.close_menu();
                                        }
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "[{}] · {} Z.",
                                            entry.area_label, entry.lines
                                        ))
                                        .size(10.5_f32)
                                        .color(Color32::from_rgb(150, 150, 150)),
                                    );
                                });
                                if !entry.findings.is_empty() {
                                    let badge_col = if entry.has_leak_hint {
                                        Color32::from_rgb(244, 120, 110)
                                    } else {
                                        Color32::from_rgb(230, 195, 90)
                                    };
                                    ui.label(
                                        RichText::new(entry.findings.join(" · "))
                                            .size(10.5_f32)
                                            .color(badge_col),
                                    );
                                }
                            });
                        });
                    });
                    if ui.small_button(t("Open", "Öffnen")).clicked() {
                        *open_file_path = Some(st.root.join(&entry.rel_path));
                    }
                });
                ui.separator();
            }
            if shown == 0 {
                ui.label(
                    RichText::new(t("No .rs files match the current filter.", "Keine .rs-Dateien passen zum aktuellen Filter."))
                        .color(Color32::from_rgb(150, 150, 150)),
                );
            }
        });

    ui.label(
        RichText::new(t("Note: 'possibly unguarded (QA)' is a line heuristic — #[cfg] blocks spanning more than 3 lines may still be properly guarded.", "Hinweis: 'ggf. ungeschützt (QA)' ist eine Zeilen-Heuristik — #[cfg]-Blöcke über mehr als 3 Zeilen können trotzdem korrekt geschützt sein."))
            .size(10.0_f32)
            .color(Color32::from_rgb(130, 130, 130)),
    );
}
