use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};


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
                                .stroke(Stroke::new(1.2_f32, crate::ui::theme::current(ui.ctx()).accent))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("Tool-Anfrage: {}", pa.call.tool)).strong().color(Color32::WHITE));
                                    ui.label(RichText::new(&pa.thought).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                    if pa.call.tool == "write_file" {
                                        let rel = pa.call.args["path"].as_str().unwrap_or("");
                                        let new_content = pa.call.args["content"].as_str().unwrap_or("");
                                        let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                        let old_content = std::fs::read_to_string(ws.join(rel)).unwrap_or_default();
                                        ui.label(RichText::new(format!("{}: {}", m.strings.tr("Diff for", "Diff für"), rel)).size(11.0).color(crate::ui::theme::current(ui.ctx()).accent));
                                        egui::ScrollArea::vertical().id_salt("diff_card").max_height(130.0).show(ui, |ui| {
                                            for d in crate::diff::compute_diff(&old_content, new_content) {
                                                let col = match d.sign {
                                                    '+' => Color32::from_rgb(137, 209, 133),
                                                    '-' => Color32::from_rgb(244, 135, 113),
                                                    _ => crate::ui::theme::current(ui.ctx()).text_muted,
                                                };
                                                ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                                            }
                                        });
                                    } else if pa.call.tool == "edit_file" {
                                        let rel = pa.call.args["path"].as_str().unwrap_or("");
                                        let old_text = pa.call.args["old_text"].as_str().unwrap_or("");
                                        let new_text = pa.call.args["new_text"].as_str().unwrap_or("");
                                        let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                        let file_txt = std::fs::read_to_string(ws.join(rel)).unwrap_or_default();
                                        let edit_match = crate::agent::find_unique_edit_span(&file_txt, old_text);
                                        let (status_suffix, is_ok, diff_old) = match edit_match {
                                            crate::agent::EditMatch::Unique { start, end, fuzzy_ws: false } => {
                                                (" (1 exakter Treffer)".to_string(), true, &file_txt[start..end])
                                            }
                                            crate::agent::EditMatch::Unique { start, end, fuzzy_ws: true } => {
                                                (" (1 Treffer via Whitespace-Fallback)".to_string(), true, &file_txt[start..end])
                                            }
                                            crate::agent::EditMatch::None => {
                                                (" (⚠ old_text nicht gefunden)".to_string(), false, old_text)
                                            }
                                            crate::agent::EditMatch::Ambiguous(n) => {
                                                (format!(" (⚠ mehrdeutig: {} Treffer)", n), false, old_text)
                                            }
                                        };
                                        let hdr_col = if is_ok {
                                            crate::ui::theme::current(ui.ctx()).accent
                                        } else {
                                            Color32::from_rgb(244, 135, 113)
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "{}: {}{}",
                                                m.strings.tr("Patch for", "Patch für"),
                                                rel,
                                                status_suffix
                                            ))
                                            .size(11.0)
                                            .color(hdr_col),
                                        );
                                        egui::ScrollArea::vertical().id_salt("diff_card").max_height(130.0).show(ui, |ui| {
                                            for d in crate::diff::compute_diff(diff_old, new_text) {
                                                let col = match d.sign {
                                                    '+' => Color32::from_rgb(137, 209, 133),
                                                    '-' => Color32::from_rgb(244, 135, 113),
                                                    _ => crate::ui::theme::current(ui.ctx()).text_muted,
                                                };
                                                ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                                            }
                                        });
                                    } else {
                                        ui.monospace(RichText::new(pa.call.args.to_string()).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new(m.strings.tr("Run", "Ausführen")).color(Color32::WHITE)).fill(crate::ui::theme::current(ui.ctx()).accent)).clicked() {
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
                                    ui.monospace(RichText::new(&sug.command).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new("Jetzt installieren").color(Color32::WHITE)).fill(crate::ui::theme::current(ui.ctx()).accent)).clicked() {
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

                        let mut do_verify_cs = false;
                        let mut do_rollback_cs = false;
                        let mut do_keep_cs = false;
                        let mut do_explain_cs = false;
                        if let Some(cs) = &m.last_agent_changeset {
                            let (files, added, removed) = cs.stats();
                            egui::Frame::none()
                                .fill(Color32::from_rgb(32, 44, 38))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(100, 175, 110)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(6.0))
                                .show(ui, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} ({} Datei(en), +{} / -{})",
                                                cs.title, files, added, removed
                                            ))
                                            .size(11.0)
                                            .color(Color32::WHITE),
                                        );
                                        if ui.small_button("Verify (Check)").clicked() {
                                            do_verify_cs = true;
                                        }
                                        if ui.small_button("Rollback").clicked() {
                                            do_rollback_cs = true;
                                        }
                                        if ui
                                            .small_button("Warum?")
                                            .on_hover_text("Kurz erklären lassen, warum diese Änderung gemacht wurde")
                                            .clicked()
                                        {
                                            do_explain_cs = true;
                                        }
                                        if ui.small_button("Behalten").clicked() {
                                            do_keep_cs = true;
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        if do_verify_cs {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Problems;
                            controller::terminal_run_task(m);
                        } else if do_rollback_cs {
                            controller::rollback_last_agent_changeset(m);
                        } else if do_explain_cs {
                            if let Some(cs) = &m.last_agent_changeset {
                                let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                let files_list = cs.display_paths(&ws).join(", ");
                                let prompt = format!(
                                    "Erkläre mir kurz und verständlich, was im ChangeSet '{}' (Dateien: {}) geändert wurde und warum dieser Schritt sinnvoll ist.",
                                    cs.title, files_list
                                );
                                controller::send_agent_message(m, Some(prompt));
                            }
                        } else if do_keep_cs {
                            m.last_agent_changeset = None;
                        }

                        ui.separator();

                        // Aufgeräumte Aktionsleiste: Befehle-Dropdown + QA-Dropdown (nur privat) + Kontext-Chip
                        let mut trigger_cmd: Option<&'static str> = None;
                        #[cfg(feature = "maintainer-qa")]
                        let mut trigger_qa_focus: Option<crate::self_test::AiAuditFocus> = None;
                        #[cfg(feature = "maintainer-qa")]
                        let mut open_qa_win = false;

                        ui.horizontal(|ui| {
                            ui.menu_button(
                                RichText::new(m.strings.tr("⚡ Commands", "⚡ Befehle")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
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

                            #[cfg(feature = "maintainer-qa")]
                            ui.menu_button(
                                RichText::new("🧪 QA & Audit").size(11.0).color(crate::ui::theme::current(ui.ctx()).accent),
                                |ui| {
                                    ui.set_min_width(240.0);
                                    if ui.button("Self-Test Fenster öffnen (/qa)").clicked() {
                                        open_qa_win = true;
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if ui.button("✦ Vollständige KI-Analyse").clicked() {
                                        trigger_qa_focus = Some(crate::self_test::AiAuditFocus::Full);
                                        ui.close_menu();
                                    }
                                    if ui.button("Layout- & FPS-Audit").clicked() {
                                        trigger_qa_focus = Some(crate::self_test::AiAuditFocus::Layout);
                                        ui.close_menu();
                                    }
                                    if ui.button("Einstellungen & Parity-Audit").clicked() {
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
                                let ctx_chip = format!(
                                    "{}{}{} · Diag {} · ~{}/16k ({:.0}%)",
                                    active_name, sel_tag, term_tag, total_diags, tok_label, pct
                                );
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
                                            RichText::new(format!(
                                                "Chat: ~{} · Datei: ~{} · Diagnostics: ~{} ({} Build, {} LSP)",
                                                chat_tok,
                                                file_tok,
                                                diag_tok,
                                                m.build_diagnostics.items.len(),
                                                m.lsp.diagnostics.len()
                                            ))
                                            .size(10.5)
                                            .color(theme.text_muted),
                                        );
                                        ui.separator();
                                        ui.checkbox(
                                            &mut m.chat_include_terminal,
                                            "💻 Terminal-Ausgabe anhängen (letzte 40 Zeilen)",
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
                                            .small_button("Verlauf kürzen (/compact)")
                                            .on_hover_text("Ältere Chat-Nachrichten komprimieren, um Kontext zu sparen")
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
                                            RichText::new(format!(
                                                "Aktive Datei: {}",
                                                active_path.as_deref().unwrap_or(active_name)
                                            ))
                                            .size(10.5)
                                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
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
                                        if !m.lsp.diagnostics.is_empty()
                                            && ui.small_button("⚠ LSP-Fehler in Eingabe einfügen").clicked() {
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
                                                "Bei /fix, /explain, /test usw. wird der Datei- & LSP-Kontext automatisch mitgesendet.",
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

                        ui.add_space(4.0);
                        let r = ui.add(
                            egui::TextEdit::multiline(&mut m.chat_input)
                                .desired_width(f32::INFINITY)
                                .desired_rows(3)
                                .hint_text(m.strings.tr(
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
                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !m.agent_busy,
                                        egui::Button::new(
                                            RichText::new(m.strings.tr("Send", "Senden"))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                    )
                                    .clicked()
                                {
                                    controller::send_agent_message(m, None);
                                }
                                if m.agent_busy
                                    && ui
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
                            });
                        });
                    });

}
