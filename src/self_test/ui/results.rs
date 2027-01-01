use eframe::egui::{self, Color32, RichText};

use crate::model::CodeCraftModel;
use crate::self_test::TestStatus;

pub(super) fn render_summary_counts(ui: &mut egui::Ui, m: &CodeCraftModel) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    if let Some(ref rep) = m.self_test_report {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("✓ {} Bestanden", rep.passed()))
                    .monospace()
                    .strong()
                    .color(Color32::from_rgb(115, 210, 130)),
            );
            ui.label(RichText::new("·").color(Color32::from_rgb(110, 110, 110)));
            ui.label(
                RichText::new(format!("⚠ {} Warnungen", rep.warned()))
                    .monospace()
                    .strong()
                    .color(if rep.warned() > 0 {
                        Color32::from_rgb(230, 195, 90)
                    } else {
                        Color32::from_rgb(155, 155, 155)
                    }),
            );
            ui.label(RichText::new("·").color(Color32::from_rgb(110, 110, 110)));
            ui.label(
                RichText::new(if is_en { format!("× {} Failed", rep.failed()) } else { format!("× {} Fehler", rep.failed()) })
                    .monospace()
                    .strong()
                    .color(if rep.failed() > 0 {
                        Color32::from_rgb(244, 120, 110)
                    } else {
                        Color32::from_rgb(155, 155, 155)
                    }),
            );
            ui.label(
                RichText::new(format!("({} ms)", rep.total_ms))
                    .size(11.0_f32)
                    .color(Color32::from_rgb(150, 150, 150)),
            );
        });
    } else {
        ui.label(
            RichText::new("Noch kein Self-Test-Report vorhanden — klicke rechts auf '▶ Tests'.")
                .color(Color32::from_rgb(160, 160, 160)),
        );
    }
}

pub(super) fn render_summary_progress(ui: &mut egui::Ui, m: &CodeCraftModel, width: f32) {
    if let Some(ref rep) = m.self_test_report {
        let frac = (rep.parity_score_pct.min(100) as f32) / 100.0_f32;
        ui.add(
            egui::ProgressBar::new(frac)
                .desired_width(width.max(180.0_f32))
                .desired_height(15.0_f32)
                .text(format!("Parity Audit-Score: {} %", rep.parity_score_pct)),
        );
    }
}

pub(super) fn render_results(ui: &mut egui::Ui, m: &CodeCraftModel) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    let Some(ref rep) = m.self_test_report else {
        ui.add_space(8.0_f32);
        ui.label(t("Click '▶ Tests' to run the full CodeCraft check.", "Klicke auf '▶ Tests', um CodeCraft komplett zu prüfen."));
        return;
    };

    let only_issues_id = egui::Id::new("qa_results_only_issues");
    let query_id = egui::Id::new("qa_results_query");
    let mut only_issues = ui.ctx().data_mut(|d| *d.get_temp_mut_or(only_issues_id, false));
    let mut query: String = ui
        .ctx()
        .data_mut(|d| d.get_temp_mut_or_default::<String>(query_id).clone());

    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut only_issues, false, if is_en { format!("All ({})", rep.cases.len()) } else { format!("Alle ({})", rep.cases.len()) });
        ui.selectable_value(
            &mut only_issues,
            true,
            if is_en { format!("Warnings & Failures only ({})", rep.warned() + rep.failed()) } else { format!("Nur Warnungen & Fehler ({})", rep.warned() + rep.failed()) },
        );
        ui.add_space(8.0_f32);
        let q_resp = ui.add(
            egui::TextEdit::singleline(&mut query)
                .hint_text("Checks filtern (z. B. LSP, Layout, Git)...")
                .desired_width(240.0_f32),
        );
        crate::ui::clipboard_menu::attach_text_edit_context_menu(&q_resp, &mut query, false);
        if !query.is_empty() && ui.small_button("×").clicked() {
            query.clear();
        }
    });

    ui.ctx().data_mut(|d| {
        d.insert_temp(only_issues_id, only_issues);
        d.insert_temp(query_id, query.clone());
    });

    ui.add_space(6.0_f32);
    let q_lc = query.trim().to_lowercase();

    egui::ScrollArea::vertical()
        .id_salt("qa_results_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut shown = 0usize;
            for c in &rep.cases {
                if only_issues && c.status == TestStatus::Pass {
                    continue;
                }
                if !q_lc.is_empty()
                    && !c.category.to_lowercase().contains(&q_lc)
                    && !c.name.to_lowercase().contains(&q_lc)
                    && !c.detail.to_lowercase().contains(&q_lc)
                {
                    continue;
                }
                shown += 1;
                let (badge, col) = match c.status {
                    TestStatus::Pass => ("✓ PASS", Color32::from_rgb(115, 210, 130)),
                    TestStatus::Warn => ("⚠ WARN", Color32::from_rgb(230, 195, 90)),
                    TestStatus::Fail => ("× FAIL", Color32::from_rgb(244, 120, 110)),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(badge).monospace().strong().color(col));
                    ui.label(
                        RichText::new(format!("[{}] {}", c.category, c.name))
                            .strong()
                            .color(Color32::from_rgb(225, 225, 225)),
                    );
                    ui.label(
                        RichText::new(format!("({} ms)", c.duration_ms))
                            .size(11.0_f32)
                            .color(Color32::from_rgb(140, 140, 140)),
                    );
                });
                let detail_resp = ui.add(
                    egui::Label::new(
                        RichText::new(format!("    {}", c.detail))
                            .size(11.5_f32)
                            .color(Color32::from_rgb(180, 180, 180)),
                    )
                    .selectable(true),
                );
                detail_resp.context_menu(|ui| {
                    if ui.button(t("Copy result", "Ergebnis kopieren")).clicked() {
                        ui.ctx().copy_text(format!(
                            "{} [{}] {} ({} ms)\n{}",
                            badge, c.category, c.name, c.duration_ms, c.detail
                        ));
                        ui.close_menu();
                    }
                    if ui.button("Gesamten Report kopieren").clicked() {
                        let full = rep
                            .cases
                            .iter()
                            .map(|item| {
                                format!(
                                    "{:?} | [{}] {} ({} ms) — {}",
                                    item.status, item.category, item.name, item.duration_ms, item.detail
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("\n");
                        ui.ctx().copy_text(full);
                        ui.close_menu();
                    }
                });
                ui.add_space(3.0_f32);
            }

            if shown == 0 {
                ui.label(
                    RichText::new(t("No checks match the current filter.", "Keine Checks entsprechen dem aktuellen Filter."))
                        .color(Color32::from_rgb(150, 150, 150)),
                );
            }

            if !rep.missing_ide_features.is_empty() {
                ui.add_space(8.0_f32);
                ui.collapsing(
                    format!("Offene VS-Code-Features ({})", rep.missing_ide_features.len()),
                    |ui| {
                        for f in &rep.missing_ide_features {
                            ui.label(format!("• {}", f));
                        }
                    },
                );
            }
            if !rep.missing_settings.is_empty() {
                ui.collapsing(
                    if is_en { format!("Not yet bundled in Settings ({})", rep.missing_settings.len()) } else { format!("Noch nicht in Einstellungen gebündelt ({})", rep.missing_settings.len()) },
                    |ui| {
                        for s in &rep.missing_settings {
                            ui.label(format!("• {}", s));
                        }
                    },
                );
            }
            if !rep.agent_chat_findings.is_empty() {
                ui.collapsing(
                    format!("KI-Chat & Agenten-Potenzial ({})", rep.agent_chat_findings.len()),
                    |ui| {
                        for a in &rep.agent_chat_findings {
                            ui.label(format!("• {}", a));
                        }
                    },
                );
            }
        });
}
