use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};

use super::*;

#[allow(unused_variables)]
pub(super) fn render_composer(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, compact: bool, screen_w: f32) {
                // Unten fest verankerter Composer (überlappt niemals den Chat-Verlauf)
                egui::TopBottomPanel::bottom("chat_composer_panel")
                    .resizable(false)
                    .frame(egui::Frame::none().inner_margin(Margin {
                        left: 0.0,
                        right: 0.0,
                        top: 6.0,
                        bottom: 0.0,
                    }))
                    .show_inside(ui, |ui| {
                        let mut do_approve = false;
                        let mut do_reject = false;
                        if let Some(pa) = &m.pending_action {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(38, 44, 54))
                                .stroke(Stroke::new(1.2_f32, ACCENT_BLUE))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("Tool-Anfrage: {}", pa.call.tool)).strong().color(Color32::WHITE));
                                    ui.label(RichText::new(&pa.thought).size(11.0).color(TEXT_BRIGHT));
                                    if pa.call.tool == "write_file" {
                                        let rel = pa.call.args["path"].as_str().unwrap_or("");
                                        let new_content = pa.call.args["content"].as_str().unwrap_or("");
                                        let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                        let old_content = std::fs::read_to_string(ws.join(rel)).unwrap_or_default();
                                        ui.label(RichText::new(format!("{}: {}", m.strings.tr("Diff for", "Diff für"), rel)).size(11.0).color(ACCENT_BLUE));
                                        egui::ScrollArea::vertical().id_salt("diff_card").max_height(130.0).show(ui, |ui| {
                                            for d in crate::diff::compute_diff(&old_content, new_content) {
                                                let col = match d.sign {
                                                    '+' => Color32::from_rgb(137, 209, 133),
                                                    '-' => Color32::from_rgb(244, 135, 113),
                                                    _ => TEXT_MUTED,
                                                };
                                                ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                                            }
                                        });
                                    } else {
                                        ui.monospace(RichText::new(pa.call.args.to_string()).size(10.5).color(TEXT_MUTED));
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new(m.strings.tr("Run", "Ausführen")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                            do_approve = true;
                                        }
                                        if ui.button(m.strings.reject()).clicked() {
                                            do_reject = true;
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }

                        let mut run_install: Option<String> = None;
                        let mut dismiss_install = false;
                        if let Some(sug) = &m.install_suggestion {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(48, 38, 28))
                                .stroke(Stroke::new(1.2_f32, Color32::from_rgb(220, 150, 60)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(&sug.label).strong().color(Color32::WHITE));
                                    ui.monospace(RichText::new(&sug.command).size(10.5).color(TEXT_BRIGHT));
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new("Jetzt installieren").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                            run_install = Some(sug.command.clone());
                                        }
                                        if ui.button(m.strings.skip()).clicked() {
                                            dismiss_install = true;
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        if let Some(cmd) = run_install {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            m.active_pty_mut().send_line(&cmd);
                            m.install_suggestion = None;
                        } else if dismiss_install {
                            m.install_suggestion = None;
                        }
                        if do_approve {
                            controller::approve_pending_action(m);
                        } else if do_reject {
                            controller::reject_pending_action(m);
                        }

                        ui.separator();

                        // Aufgeräumte Aktionsleiste: Befehle-Dropdown + QA-Dropdown (nur privat) + Kontext-Chip
                        let mut trigger_cmd: Option<&'static str> = None;

                        ui.horizontal(|ui| {
                            ui.menu_button(
                                RichText::new(m.strings.tr("⚡ Commands", "⚡ Befehle")).size(11.0).color(TEXT_BRIGHT),
                                |ui| {
                                    ui.set_min_width(240.0);
                                    for (cmd, desc) in [
                                        ("/fix", "Fehler in Datei/Eingabe beheben"),
                                        ("/explain", "Code oder Funktion erklären"),
                                        ("/debug", "Fehlerursache Schritt für Schritt prüfen"),
                                        ("/test", "Tests & Randfälle erstellen"),
                                        ("/refactor", "Code vereinfachen & strukturieren"),
                                        ("/optimize", "Performance & Frame-Zeiten optimieren"),
                                        ("/review", "Code-Review & Sicherheits-Check"),
                                        ("/doc", "Kommentare & Doku ergänzen"),
                                        ("/commit", "Git-Commit-Nachricht vorschlagen"),
                                    ] {
                                        if ui
                                            .button(format!("{:<10} {}", cmd, desc))
                                            .clicked()
                                        {
                                            trigger_cmd = Some(cmd);
                                            ui.close_menu();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button("/compact   Chat-Verlauf kürzen").clicked() {
                                        trigger_cmd = Some("/compact");
                                        ui.close_menu();
                                    }
                                },
                            )
                            .response
                            .on_hover_text(m.strings.tr(
                                "Combines with your input text or the active file",
                                "Kombiniert sich mit deinem Eingabetext oder der aktiven Datei",
                            ));

                            ui.menu_button(
                                RichText::new("🧪 QA & Audit").size(11.0).color(ACCENT_BLUE),
                                |ui| {
                                    ui.set_min_width(240.0);
                                    if ui.button("Self-Test Fenster öffnen (/qa)").clicked() {
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button("✦ Vollständige KI-Analyse").clicked() {
                                        ui.close_menu();
                                    }
                                    if ui.button("Layout- & FPS-Audit").clicked() {
                                        ui.close_menu();
                                    }
                                    if ui.button("Einstellungen & Parity-Audit").clicked() {
                                        ui.close_menu();
                                    }
                                    if ui.button("KI-Chat & Agenten-Audit").clicked() {
                                        ui.close_menu();
                                    }
                                    if ui.button("Public-Export-Check (Privat vs. Public)").clicked() {
                                        ui.close_menu();
                                    }
                                },
                            );

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let active_name = if !m.welcome_active {
                                    m.tabs
                                        .get(m.active_tab)
                                        .map(|t| t.title.as_str())
                                        .unwrap_or("Keine Datei")
                                } else {
                                    "Keine Datei"
                                };
                                let ctx_chip = format!("📄 {} · LSP {}", active_name, m.lsp.diagnostics.len());
                                ui.menu_button(
                                    RichText::new(ctx_chip).size(10.5).color(TEXT_MUTED),
                                    |ui| {
                                        ui.set_min_width(230.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Kontext: Datei / LSP ({}) / Terminal",
                                                m.lsp.diagnostics.len()
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(TEXT_BRIGHT),
                                        );
                                        ui.separator();
                                        let active_path = if !m.welcome_active {
                                            m.tabs
                                                .get(m.active_tab)
                                                .and_then(|t| t.path.as_ref())
                                                .map(|p| p.display().to_string())
                                        } else {
                                            None
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "Aktive Datei: {}",
                                                active_path.as_deref().unwrap_or(active_name)
                                            ))
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                        );
                                        if let Some(path_str) = active_path {
                                            if ui.small_button("📎 Dateipfad in Eingabe einfügen").clicked() {
                                                if !m.chat_input.is_empty() && !m.chat_input.ends_with(' ') {
                                                    m.chat_input.push(' ');
                                                }
                                                m.chat_input.push_str(&format!("@{} ", path_str));
                                                m.focus_chat_input = true;
                                                ui.close_menu();
                                            }
                                        }
                                        if !m.lsp.diagnostics.is_empty() {
                                            if ui.small_button("⚠ LSP-Fehler in Eingabe einfügen").clicked() {
                                                let errs = m
                                                    .lsp
                                                    .diagnostics
                                                    .iter()
                                                    .take(8)
                                                    .cloned()
                                                    .collect::<Vec<_>>()
                                                    .join("\n");
                                                if !m.chat_input.is_empty() && !m.chat_input.ends_with('\n') {
                                                    m.chat_input.push('\n');
                                                }
                                                m.chat_input.push_str(&format!("LSP-Fehler:\n{}\n", errs));
                                                m.focus_chat_input = true;
                                                ui.close_menu();
                                            }
                                        }
                                        ui.label(
                                            RichText::new(
                                                "Bei /fix, /explain, /test usw. wird der Datei- & LSP-Kontext automatisch mitgesendet.",
                                            )
                                            .size(10.0)
                                            .color(TEXT_MUTED),
                                        );
                                    },
                                );
                            });
                        });

                        if let Some(cmd) = trigger_cmd {
                            let current = m.chat_input.trim().to_string();
                            if cmd == "/compact" {
                                controller::send_agent_message(m, Some("/compact".into()));
                            } else if !current.is_empty() {
                                let combined = if current.starts_with('/') {
                                    current
                                } else {
                                    format!("{} {}", cmd, current)
                                };
                                controller::send_agent_message(m, Some(combined));
                            } else {
                                // Kein Text im Eingabefeld: bei offener Datei oder /commit direkt ausführen,
                                // sonst Befehl ins Eingabefeld eintragen und fokussieren.
                                match controller::build_slash_prompt(m, cmd, "") {
                                    Ok(prompt) => controller::send_agent_message(m, Some(prompt)),
                                    Err(hint) => {
                                        m.chat_input = format!("{} ", cmd);
                                        m.focus_chat_input = true;
                                        m.status_message = hint.into();
                                    }
                                }
                            }
                        }

                        ui.add_space(4.0);
                        let r = ui.add_sized(
                            [ui.available_width(), 54.0],
                            egui::TextEdit::multiline(&mut m.chat_input).hint_text(m.strings.tr(
                                "Task, question, or /command (e.g. /fix, /explain)...",
                                "Aufgabe, Frage oder /befehl (z. B. /fix, /explain)...",
                            )),
                        );
                        if m.focus_chat_input {
                            r.request_focus();
                            m.focus_chat_input = false;
                        }
                        if r.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            controller::send_agent_message(m, None);
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Enter = Send · Shift+Enter = Newline",
                                    "Enter = Senden · Shift+Enter = Umbruch",
                                ))
                                .size(10.0)
                                .color(TEXT_MUTED),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !m.agent_busy,
                                        egui::Button::new(
                                            RichText::new(m.strings.tr("Send", "Senden"))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    controller::send_agent_message(m, None);
                                }
                                if m.agent_busy {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(m.strings.tr("Stop", "Abbrechen"))
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(Color32::from_rgb(180, 60, 60)),
                                        )
                                        .on_hover_text(m.strings.tr(
                                            "Cancel running request",
                                            "Laufende Anfrage abbrechen",
                                        ))
                                        .clicked()
                                    {
                                        m.agent_rx = None;
                                        m.agent_busy = false;
                                        m.status_message = m
                                            .strings
                                            .tr("Agent request cancelled.", "Agent-Anfrage abgebrochen.")
                                            .into();
                                    }
                                }
                            });
                        });
                    });

}
