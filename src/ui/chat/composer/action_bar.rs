use eframe::egui::{self, Color32, RichText};
use crate::controller;
use crate::model::CodeCraftModel;

pub(super) fn render_action_bar(ui: &mut egui::Ui, m: &mut CodeCraftModel, is_en: bool) {
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
                        // Aufgeräumte Aktionsleiste: Befehle-Dropdown + QA-Dropdown (nur privat) + Kontext-Chip
                        let mut trigger_cmd: Option<&'static str> = None;
                        #[cfg(feature = "maintainer-qa")]
                        let mut trigger_qa_focus: Option<crate::self_test::AiAuditFocus> = None;
                        #[cfg(feature = "maintainer-qa")]
                        let mut open_qa_win = false;

                        let bar_w = ui.available_width();
                        let is_hamburger_bar = bar_w < 205.0;
                        #[cfg(feature = "maintainer-qa")]
                        let is_overflow_bar = !is_hamburger_bar && bar_w < 300.0;

                        fn show_commands_items(ui: &mut egui::Ui, trigger_cmd: &mut Option<&'static str>, is_en: bool) {
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
                            ui.set_min_width(240.0);
                            for (cmd, desc) in [
                                ("/fix", t("Fix errors in file/input", "Fehler in Datei/Eingabe beheben")),
                                ("/explain", t("Explain code or function", "Code oder Funktion erklären")),
                                ("/debug", t("Debug root cause step by step", "Fehlerursache Schritt für Schritt prüfen")),
                                ("/test", t("Create tests & edge cases", "Tests & Randfälle erstellen")),
                                ("/refactor", "Code vereinfachen & strukturieren"),
                                ("/structure", t("Structure proposal (read-only + confirmation)", "Struktur-Vorschlag (Read-Only + Bestätigung)")),
                                ("/optimize", "Performance & Frame-Zeiten optimieren"),
                                ("/review", "Code-Review & Sicherheits-Check"),
                                ("/doc", t("Add comments & documentation", "Kommentare & Doku ergänzen")),
                                ("/commit", "Git-Commit-Nachricht vorschlagen"),
                            ] {
                                if ui.button(format!("{:<10} {}", cmd, desc)).clicked() {
                                    *trigger_cmd = Some(cmd);
                                    ui.close_menu();
                                }
                            }
                            ui.separator();
                            if ui.button(t("/compact   Compact chat history", "/compact   Chat-Verlauf kürzen")).clicked() {
                                *trigger_cmd = Some("/compact");
                                ui.close_menu();
                            }
                        }

                        #[cfg(feature = "maintainer-qa")]
                        let mut show_qa_items = |ui: &mut egui::Ui| {
                            ui.set_min_width(240.0);
                            if ui.button(t("Open Self-Test window (/qa)", "Self-Test Fenster öffnen (/qa)")).clicked() {
                                open_qa_win = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(t("✦ Full AI Analysis", "✦ Vollständige KI-Analyse")).clicked() {
                                trigger_qa_focus = Some(crate::self_test::AiAuditFocus::Full);
                                ui.close_menu();
                            }
                            if ui.button("Layout- & FPS-Audit").clicked() {
                                trigger_qa_focus = Some(crate::self_test::AiAuditFocus::Layout);
                                ui.close_menu();
                            }
                            if ui.button(t("Settings & Parity Audit", "Einstellungen & Parity-Audit")).clicked() {
                                trigger_qa_focus = Some(crate::self_test::AiAuditFocus::SettingsAndGaps);
                                ui.close_menu();
                            }
                            if ui.button("KI-Chat & Agenten-Audit").clicked() {
                                trigger_qa_focus = Some(crate::self_test::AiAuditFocus::AgentChat);
                                ui.close_menu();
                            }
                            if ui.button("Public-Export-Check (Privat vs. Public)").clicked() {
                                trigger_qa_focus = Some(crate::self_test::AiAuditFocus::PublicReadiness);
                                ui.close_menu();
                            }
                        };

                        ui.horizontal(|ui| {
                            if is_hamburger_bar {
                                ui.menu_button(
                                    RichText::new("☰").size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                    |ui| {
                                        ui.menu_button(
                                            m.strings.tr("⚡ Commands", "⚡ Befehle"),
                                            |ui| show_commands_items(ui, &mut trigger_cmd, is_en),
                                        );
                                        #[cfg(feature = "maintainer-qa")]
                                        ui.menu_button("🧪 QA & Audit", |ui| show_qa_items(ui));
                                    },
                                )
                                .response
                                .on_hover_text(m.strings.tr("Commands & QA menu", "Befehle & QA-Menü"));
                            } else {
                                ui.menu_button(
                                    RichText::new(m.strings.tr("⚡ Commands", "⚡ Befehle")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                    |ui| show_commands_items(ui, &mut trigger_cmd, is_en),
                                )
                                .response
                                .on_hover_text(m.strings.tr(
                                    "Combines with your input text or the active file",
                                    t("Combines with your input text or the active file", "Kombiniert sich mit deinem Eingabetext oder der aktiven Datei"),
                                ));

                                #[cfg(feature = "maintainer-qa")]
                                {
                                    let qa_label = if is_overflow_bar { "•••" } else { "🧪 QA & Audit" };
                                    ui.menu_button(
                                        RichText::new(qa_label).size(11.0).color(crate::ui::theme::current(ui.ctx()).accent),
                                        |ui| show_qa_items(ui),
                                    )
                                    .response
                                    .on_hover_text("QA & Audit");
                                }
                            }

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let active_name = if !m.welcome_active {
                                    m.tabs
                                        .get(m.active_tab)
                                        .map(|t| t.title.as_str())
                                        .unwrap_or(t("No file", "Keine Datei"))
                                } else {
                                    t("No file", "Keine Datei")
                                };
                                let chat_chars: usize = m
                                    .chat_history
                                    .iter()
                                    .map(|msg| msg.role.len() + msg.text.len())
                                    .sum();
                                let file_chars: usize = if !m.welcome_active {
                                    m.tabs
                                        .get(m.active_tab)
                                        .map(|t| t.content.len())
                                        .unwrap_or(0)
                                } else {
                                    0
                                };
                                let diag_chars: usize = m
                                    .build_diagnostics
                                    .items
                                    .iter()
                                    .map(|d| d.message.len() + 32)
                                    .sum::<usize>()
                                    + m.lsp.diagnostics.iter().map(|d| d.len()).sum::<usize>();

                                let chat_tok = chat_chars / 4;
                                let file_tok = file_chars / 4;
                                let diag_tok = diag_chars / 4;
                                let total_tok = chat_tok + file_tok + diag_tok;
                                let budget_tok: usize = 16_384;
                                let pct = ((total_tok as f32 / budget_tok as f32) * 100.0).min(999.0);
                                let total_diags = m.build_diagnostics.items.len() + m.lsp.diagnostics.len();

                                let theme = crate::ui::theme::current(ui.ctx());
                                let chip_col = if pct >= 85.0 {
                                    Color32::from_rgb(244, 135, 113)
                                } else if pct >= 60.0 {
                                    Color32::from_rgb(229, 192, 123)
                                } else {
                                    theme.text_muted
                                };

                                let tok_label = if total_tok >= 1000 {
                                    format!("{:.1}k", total_tok as f32 / 1000.0)
                                } else {
                                    format!("{}", total_tok)
                                };
                                let sel_chars = m.editor_selected_text.trim().chars().count();
                                let sel_tag = if sel_chars > 0 {
                                    format!(" · ✂ {}z", sel_chars)
                                } else {
                                    String::new()
                                };
                                let term_tag = if m.chat_include_terminal {
                                    " · 💻 Term"
                                } else {
                                    ""
                                };
                                let ctx_chip_full = format!(
                                    "{}{}{} · Diag {} · ~{}/16k ({:.0}%)",
                                    active_name, sel_tag, term_tag, total_diags, tok_label, pct
                                );
                                let ctx_chip = if is_hamburger_bar {
                                    format!("{:.0}%", pct)
                                } else if bar_w < 360.0 {
                                    format!("~{}/16k ({:.0}%)", tok_label, pct)
                                } else if bar_w < 435.0 {
                                    format!("Diag {} · ~{}/16k ({:.0}%)", total_diags, tok_label, pct)
                                } else {
                                    ctx_chip_full
                                };
                                ui.menu_button(
                                    RichText::new(ctx_chip).size(10.5).color(chip_col),
                                    |ui| {
                                        ui.set_min_width(250.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Kontext: ~{} / {} Tokens ({:.0}%)",
                                                total_tok, budget_tok, pct
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(chip_col),
                                        );
                                        ui.label(
                                            RichText::new(if is_en { format!("Chat: ~{} · File: ~{} · Diagnostics: ~{} ({} Build, {} LSP)",
                                                chat_tok,
                                                file_tok,
                                                diag_tok,
                                                m.build_diagnostics.items.len(),
                                                m.lsp.diagnostics.len()
                                            ) } else { format!("Chat: ~{} · Datei: ~{} · Diagnostics: ~{} ({} Build, {} LSP)",
                                                chat_tok,
                                                file_tok,
                                                diag_tok,
                                                m.build_diagnostics.items.len(),
                                                m.lsp.diagnostics.len()
                                            ) })
                                            .size(10.5)
                                            .color(theme.text_muted),
                                        );
                                        ui.separator();
                                        ui.checkbox(
                                            &mut m.chat_include_terminal,
                                            t("💻 Attach terminal output (last 40 lines)", "💻 Terminal-Ausgabe anhängen (letzte 40 Zeilen)"),
                                        );
                                        if !m.editor_selected_text.trim().is_empty() {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "✂ Editor-Auswahl aktiv ({} Zeichen)",
                                                        m.editor_selected_text.trim().chars().count()
                                                    ))
                                                    .size(10.5)
                                                    .color(theme.accent),
                                                );
                                                if ui.small_button("×").on_hover_text("Auswahl-Chip leeren").clicked() {
                                                    m.editor_selected_text.clear();
                                                }
                                            });
                                        }
                                        ui.separator();
                                        if ui
                                            .small_button(t("Compact history (/compact)", "Verlauf kürzen (/compact)"))
                                            .on_hover_text(t("Compress older chat messages to save context", "Ältere Chat-Nachrichten komprimieren, um Kontext zu sparen"))
                                            .clicked()
                                        {
                                            trigger_cmd = Some("/compact");
                                            ui.close_menu();
                                        }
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
                                            RichText::new(if is_en { format!("Active file: {}",
                                                active_path.as_deref().unwrap_or(active_name)
                                            ) } else { format!("Aktive Datei: {}",
                                                active_path.as_deref().unwrap_or(active_name)
                                            ) })
                                            .size(10.5)
                                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                        if let Some(path_str) = active_path {
                                            if ui.small_button(t("📎 Insert file path into input", "📎 Dateipfad in Eingabe einfügen")).clicked() {
                                                if !m.chat_input.is_empty() && !m.chat_input.ends_with(' ') {
                                                    m.chat_input.push(' ');
                                                }
                                                m.chat_input.push_str(&format!("@{} ", path_str));
                                                m.focus_chat_input = true;
                                                ui.close_menu();
                                            }
                                        }
                                        if !m.lsp.diagnostics.is_empty()
                                            && ui.small_button(t("⚠ Insert LSP errors into input", "⚠ LSP-Fehler in Eingabe einfügen")).clicked() {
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
                                        ui.label(
                                            RichText::new(
                                                t("With /fix, /explain, /test etc., file & LSP context is sent automatically.", "Bei /fix, /explain, /test usw. wird der Datei- & LSP-Kontext automatisch mitgesendet."),
                                            )
                                            .size(10.0)
                                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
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

                        #[cfg(feature = "maintainer-qa")]
                        {
                            if open_qa_win {
                                crate::model::open_self_test(m);
                            } else if let Some(focus) = trigger_qa_focus {
                                crate::self_test::trigger_ai_audit(m, focus);
                            }
                        }
}
