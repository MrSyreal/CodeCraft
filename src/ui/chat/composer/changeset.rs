use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};

pub(super) fn render_changeset(ui: &mut egui::Ui, m: &mut CodeCraftModel, is_en: bool) {
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    let mut do_verify_cs = false;
    let mut do_rollback_cs = false;
    let mut do_keep_cs = false;
    let mut do_explain_cs = false;
    let mut do_fix_diag_cs = false;
    let mut do_revert_unselected = false;
    let mut cs_toggles: Vec<(usize, bool)> = Vec::new();
    let ws_for_cs = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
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
