use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};

pub(super) fn render_banners(ui: &mut egui::Ui, m: &mut CodeCraftModel, is_en: bool) {
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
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

    // Klickbare Quick-Buttons, wenn die KI einen Struktur-/Plan-Vorschlag zur Bestätigung gestellt hat
    let mut quick_confirm_reply: Option<String> = None;
    let mut quick_confirm_reject = false;
    if !m.agent_busy && m.pending_action.is_none() {
        if let Some(last_msg) = m.chat_history.last() {
            let is_agent = !matches!(
                last_msg.role.as_str(),
                "Du" | "Tool-Ergebnis" | "System" | "Fehler"
            );
            let asks_confirm = last_msg.text.contains("Soll ich")
                || last_msg.text.contains("Antworte mit 'Ja'")
                || last_msg.text.contains("(Ja /");
            if is_agent && asks_confirm {
                let has_step2 = last_msg.text.contains("2.") || last_msg.text.contains("Schritt 2");
                egui::Frame::none()
                    .fill(Color32::from_rgb(36, 42, 52))
                    .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).accent))
                    .rounding(Rounding::same(4.0))
                    .inner_margin(Margin::same(6.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(m.strings.tr("Proposal confirmation:", "Vorschlag bestätigen:"))
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new(m.strings.tr("✓ Apply Step 1", "✓ Schritt 1 umsetzen"))
                                            .size(11.0)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                quick_confirm_reply = Some(
                                    "Ja, bitte setze Schritt 1 um. Lies dazu ZUERST den exakten Ziel-Zeilenbereich (inkl. Funktionsende) per read_file mit start_line/end_line ein, bevor du edit_file aufrufst. Nutze nur real gelesene Felder und Methoden.".into(),
                                );
                            }
                            if has_step2
                                && ui
                                    .small_button(m.strings.tr("Step 2", "Schritt 2"))
                                    .clicked()
                            {
                                quick_confirm_reply = Some(
                                    "Bitte setze Schritt 2 um. Lies dazu ZUERST den exakten Ziel-Zeilenbereich (inkl. Funktionsende) per read_file mit start_line/end_line ein, bevor du edit_file aufrufst. Nutze nur real gelesene Felder und Methoden.".into(),
                                );
                            }
                            if ui
                                .small_button(m.strings.tr("✗ Reject", "✗ Ablehnen"))
                                .clicked()
                            {
                                quick_confirm_reject = true;
                            }
                        });
                    });
                ui.add_space(4.0);
            }
        }
    }
    if let Some(reply) = quick_confirm_reply {
        controller::send_agent_message(m, Some(reply));
    } else if quick_confirm_reject {
        m.chat_history.push(crate::model::ChatMessage {
            role: "System".into(),
            text: m.strings.tr("Proposal rejected by user.", "Vorschlag vom Nutzer abgelehnt.").into(),
        });
        m.status_message = m.strings.tr("Proposal rejected.", "Vorschlag abgelehnt.").into();
    }

    let mut do_verify_cs = false;
    let mut do_rollback_cs = false;
    let mut do_keep_cs = false;
    let mut do_explain_cs = false;
    let mut do_fix_diag_cs = false;
    let mut do_revert_unselected = false;
    let mut cs_toggles: Vec<(usize, bool)> = Vec::new();
    let ws_for_cs = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
    let has_tab = m.tabs.get(m.active_tab).is_some();
    let has_sel = !m.editor_selected_text.trim().is_empty();
    let chip_summary = {
        let sel = has_sel.then_some(m.editor_selected_text.as_str());
        let file = if m.attach_active_tab { m.tabs.get(m.active_tab).map(|tab| tab.title.as_str()) } else { None };
        let diag_cnt = m.build_diagnostics.items.len() + m.lsp.diagnostics.len();
        let term_tail = if m.chat_include_terminal { m.terminal_lines.iter().rev().take(5).cloned().collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" / ") } else { String::new() };
        crate::controller::agent::prompt::chips::build_context_chip_summary(
            sel, file, diag_cnt, (!term_tail.is_empty()).then_some(term_tail.as_str()), 12000,
        )
    };
    ui.horizontal_wrapped(|ui| {
        ui.small(chip_summary);
        if has_tab && ui.small_button(if m.attach_active_tab { t("File: ON", "Datei: AN") } else { t("File: OFF", "Datei: AUS") }).clicked() {
            m.attach_active_tab = !m.attach_active_tab;
        }
        if ui.small_button(if m.chat_include_terminal { t("Term: ON", "Term: AN") } else { t("Term: OFF", "Term: AUS") }).clicked() {
            m.chat_include_terminal = !m.chat_include_terminal;
        }
        if has_sel && ui.small_button(t("Clear sel", "Auswahl ×")).clicked() {
            m.editor_selected_text.clear();
        }
    });
    crate::ui::workspace_qa_window::render_chat_banner(ui, m);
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
                        RichText::new(if is_en { format!("{} ({} file(s), +{} / -{})",
                            cs.title, files, added, removed
                        ) } else { format!("{} ({} Datei(en), +{} / -{})",
                            cs.title, files, added, removed
                        ) })
                        .size(11.0)
                        .color(Color32::WHITE),
                    );
                    if ui.small_button("Verify (Check)").clicked() {
                        do_verify_cs = true;
                    }
                    if ui.small_button("Rollback").clicked() {
                        do_rollback_cs = true;
                    }
                    if cs.changes.iter().any(|c| !c.selected && c.status == crate::diff::ChangeStatus::Applied)
                        && ui.small_button(t("Revert unchecked", "Abgewählte zurück")).clicked()
                    {
                        do_revert_unselected = true;
                    }
                    if !m.build_diagnostics.items.is_empty()
                        && ui
                            .small_button(t("Send errors to agent", "Fehler an Agent"))
                            .on_hover_text(t("Send current build diagnostics to the agent for a targeted fix", "Aktuelle Build-Fehler für einen gezielten Fix an den Agenten senden"))
                            .clicked()
                    {
                        do_fix_diag_cs = true;
                    }
                    if ui
                        .small_button(t("Why?", "Warum?"))
                        .on_hover_text(t("Get a short explanation of why this change was made", "Kurz erklären lassen, warum diese Änderung gemacht wurde"))
                        .clicked()
                    {
                        do_explain_cs = true;
                    }
                    if ui.small_button(t("Keep", "Behalten")).clicked() {
                        do_keep_cs = true;
                    }
                });
                if cs.changes.len() > 1 {
                    ui.separator();
                    for (idx, c) in cs.changes.iter().enumerate() {
                        let mut checked = c.selected;
                        let rel = c.path.strip_prefix(&ws_for_cs).unwrap_or(&c.path).display().to_string();
                        let lbl = if c.status == crate::diff::ChangeStatus::Reverted {
                            format!("{} ({})", rel, t("reverted", "zurück"))
                        } else {
                            format!("{} (+{}/-{})", rel, c.added_lines, c.removed_lines)
                        };
                        if ui.checkbox(&mut checked, RichText::new(lbl).size(10.5)).changed() {
                            cs_toggles.push((idx, checked));
                        }
                    }
                }
            });
        ui.add_space(4.0);
    }
    if !cs_toggles.is_empty() {
        if let Some(cs) = &mut m.last_agent_changeset {
            for (idx, checked) in cs_toggles {
                if let Some(c) = cs.changes.get_mut(idx) {
                    c.selected = checked;
                }
            }
        }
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
            let prompt = if is_en { format!("Briefly explain what was changed in ChangeSet '{}' (files: {}) and why this step makes sense.",
                cs.title, files_list
            ) } else { format!("Erkläre mir kurz und verständlich, was im ChangeSet '{}' (Dateien: {}) geändert wurde und warum dieser Schritt sinnvoll ist.",
                cs.title, files_list
            ) };
            controller::send_agent_message(m, Some(prompt));
        }
    } else if do_fix_diag_cs {
        let top_diags: Vec<String> = m
            .build_diagnostics
            .items
            .iter()
            .take(8)
            .map(|d| format!("{}:{}: {}", d.file.display(), d.line, d.message))
            .collect();
        let learn_hint = if m.learning_mode {
            if is_en {
                " Also briefly explain the root cause before fixing."
            } else {
                " Erkläre außerdem kurz die Ursache, bevor du den Fix anwendest."
            }
        } else {
            ""
        };
        let prompt = if is_en {
            format!(
                "Verify found build diagnostics after the last ChangeSet. Please fix them minimally:{}\n{}",
                learn_hint,
                top_diags.join("\n")
            )
        } else {
            format!(
                "Verify hat nach dem letzten ChangeSet Build-Fehler gefunden. Bitte behebe sie minimal:{}\n{}",
                learn_hint,
                top_diags.join("\n")
            )
        };
        controller::send_agent_message(m, Some(prompt));
    } else if do_revert_unselected {
        let reverted = m.last_agent_changeset.as_mut().and_then(|cs| cs.rollback_unselected().ok());
        if let Some(reverted_paths) = reverted {
            let count = reverted_paths.len();
            for (path, orig) in reverted_paths {
                for tab in &mut m.tabs {
                    if tab.path.as_deref() == Some(path.as_path()) {
                        if let Some(old) = &orig {
                            tab.content = old.clone();
                            tab.sync_rope();
                            tab.dirty = false;
                        }
                    }
                }
            }
            if m.last_agent_changeset
                .as_ref()
                .is_some_and(|cs| !cs.changes.iter().any(|c| c.status == crate::diff::ChangeStatus::Applied))
            {
                m.last_agent_changeset = None;
            }
            controller::refresh_explorer(m);
            m.status_message = if is_en { format!("Reverted {} unselected file(s).", count) } else { format!("{} abgewählte Datei(en) zurückgerollt.", count) };
        }
    } else if do_keep_cs {
        m.last_agent_changeset = None;
    }
}
