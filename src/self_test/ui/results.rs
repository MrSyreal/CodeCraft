
use eframe::egui::{self, Color32, RichText};

use crate::model::CodeCraftModel;

use crate::self_test::*;


pub(super) fn render_results(ui: &mut egui::Ui, m: &CodeCraftModel) {
            if let Some(ref rep) = m.self_test_report {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("✓ {} Bestanden", rep.passed()))
                            .strong()
                            .color(Color32::from_rgb(115, 210, 130)),
                    );
                    ui.label(
                        RichText::new(format!("⚠ {} Warnungen", rep.warned()))
                            .strong()
                            .color(Color32::from_rgb(230, 195, 90)),
                    );
                    ui.label(
                        RichText::new(format!("✗ {} Fehler", rep.failed()))
                            .strong()
                            .color(Color32::from_rgb(244, 120, 110)),
                    );
                    ui.label(RichText::new(format!("({} ms)", rep.total_ms)).color(Color32::from_rgb(150, 150, 150)));
                });
                ui.add_space(4.0);
                ui.add(
                    egui::ProgressBar::new(rep.parity_score_pct as f32 / 100.0)
                        .text(format!("Parity Audit-Score: {} %", rep.parity_score_pct)),
                );
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("qa_cases_scroll")
                    .show(ui, |ui| {
                        for c in &rep.cases {
                            let (badge, col) = match c.status {
                                TestStatus::Pass => ("✓ PASS", Color32::from_rgb(115, 210, 130)),
                                TestStatus::Warn => ("⚠ WARN", Color32::from_rgb(230, 195, 90)),
                                TestStatus::Fail => ("✗ FAIL", Color32::from_rgb(244, 120, 110)),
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
                                        .size(11.0)
                                        .color(Color32::from_rgb(140, 140, 140)),
                                );
                            });
                            ui.label(
                                RichText::new(format!("    {}", c.detail))
                                    .size(11.5)
                                    .color(Color32::from_rgb(180, 180, 180)),
                            );
                            ui.add_space(3.0);
                        }

                        if !rep.missing_ide_features.is_empty() {
                            ui.add_space(6.0);
                            ui.collapsing(
                                format!("Offene IDE-Features ({})", rep.missing_ide_features.len()),
                                |ui| {
                                    for f in &rep.missing_ide_features {
                                        ui.label(format!("• {}", f));
                                    }
                                },
                            );
                        }
                        if !rep.missing_settings.is_empty() {
                            ui.collapsing(
                                format!("Noch nicht in Einstellungen gebündelt ({})", rep.missing_settings.len()),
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
            } else {
                ui.label("Klicke auf '▶ Alle Tests & Audits ausführen', um CodeCraft komplett zu prüfen.");
            }
}
