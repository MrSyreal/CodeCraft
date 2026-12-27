use eframe::egui::{self, Color32, RichText};
use crate::controller;
use crate::model::CodeCraftModel;


#[allow(unused_variables)]
pub(super) fn render_testing(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Testen")
                                .size(12.5)
                                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↻").on_hover_text("Tests im Workspace neu erkennen").clicked() {
                                let ws = m.workspace_root.clone();
                                m.testing.discover(ws.as_deref());
                            }
                            if ui.small_button(m.strings.tr("▶ All", "▶ Alle")).on_hover_text(m.strings.tr("Run all detected tests in terminal", "Alle erkannten Tests im Terminal ausführen")).clicked() {
                                if m.testing.items.is_empty() {
                                    let ws = m.workspace_root.clone();
                                    m.testing.discover(ws.as_deref());
                                }
                                if let Some(cmd) = m.testing.run_all_command() {
                                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                                    m.show_bottom_panel = true;
                                    controller::run_terminal_command(m, &cmd);
                                }
                            }
                        });
                    });
                    ui.separator();

                    // Aktionen wie gewohnt
                    if ui.selectable_label(false, "▶ Run Local Tests").clicked() {
                        let ws = m.workspace_root.clone();
                        m.testing.discover(ws.as_deref());
                        if let Some(cmd) = m.testing.run_all_command() {
                            m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                            m.show_bottom_panel = true;
                            controller::run_terminal_command(m, &cmd);
                        }
                    }
                    if ui.selectable_label(false, "📊 Analyze Test Results").clicked() {
                        m.show_bottom_panel = true;
                        let summary = if m.testing.last_summary.is_empty() {
                            "Noch keine Tests erkannt. Klicke auf ↻.".to_string()
                        } else {
                            m.testing.last_summary.clone()
                        };
                        m.terminal_lines.push(format!("{} {}", m.strings.t("sidebar.testing.analysis_prefix"), summary));
                    }

                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(
                        RichText::new("View Evaluation Results").size(11.5).color(crate::ui::theme::current(ui.ctx()).text_bright),
                    )
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new(
                            RichText::new("View Local Evaluation Results").size(11.5).color(crate::ui::theme::current(ui.ctx()).text_bright),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            if m.testing.items.is_empty() {
                                ui.label(
                                    RichText::new(m.strings.tr("No tests loaded. Click ↻ or open a project.", "Keine Tests geladen. Klicke auf ↻ oder öffne ein Projekt."))
                                        .size(11.0)
                                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                );
                            } else {
                                if !m.testing.last_summary.is_empty() {
                                    ui.label(
                                        RichText::new(&m.testing.last_summary)
                                            .size(10.5)
                                            .color(crate::ui::theme::current(ui.ctx()).accent),
                                    );
                                    ui.add_space(2.0);
                                }
                                let mut run_cmd: Option<String> = None;
                                for item in &mut m.testing.items {
                                    let (icon, color) = match item.status {
                                        crate::testing::TestStatus::Passed => ("✔", Color32::from_rgb(115, 201, 145)),
                                        crate::testing::TestStatus::Failed => ("✖", Color32::from_rgb(244, 135, 113)),
                                        crate::testing::TestStatus::Unknown => ("○", crate::ui::theme::current(ui.ctx()).text_bright),
                                    };
                                    let label = format!("{} {}", icon, item.name);
                                    let resp = ui
                                        .selectable_label(false, RichText::new(label).size(11.0).color(color))
                                        .on_hover_text(format!("Befehl: {} (Rechtsklick: Status)", item.command));
                                    if resp.clicked() {
                                        run_cmd = Some(item.command.clone());
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button(m.strings.mark_passed()).clicked() {
                                            item.status = crate::testing::TestStatus::Passed;
                                            ui.close_menu();
                                        }
                                        if ui.button(m.strings.mark_failed()).clicked() {
                                            item.status = crate::testing::TestStatus::Failed;
                                            ui.close_menu();
                                        }
                                        if ui.button(m.strings.reset()).clicked() {
                                            item.status = crate::testing::TestStatus::Unknown;
                                            ui.close_menu();
                                        }
                                    });
                                }
                                if let Some(cmd) = run_cmd {
                                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                                    m.show_bottom_panel = true;
                                    controller::run_terminal_command(m, &cmd);
                                }
                            }
                        });

                        egui::CollapsingHeader::new(
                            RichText::new("View Remote / Ollama Evals").size(11.5).color(crate::ui::theme::current(ui.ctx()).text_muted),
                        )
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(m.strings.t("sidebar.testing.no_remote_foundry"))
                                    .size(10.5)
                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            );
                        });
                    });
                
}
