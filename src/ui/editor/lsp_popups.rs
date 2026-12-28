use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{self, RichText};

use crate::lsp::{apply_text_edits, LspTextEdit};
use crate::model::CodeCraftModel;

pub(super) fn word_at_line_col(content: &str, line_1based: usize, col_1based: usize) -> String {
    let Some(line) = content.lines().nth(line_1based.saturating_sub(1)) else {
        return String::new();
    };
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let idx = col_1based.saturating_sub(1).min(chars.len().saturating_sub(1));
    let is_ident = |c: char| c.is_alphanumeric() || c == '_';
    if !is_ident(chars[idx]) {
        return String::new();
    }
    let mut start = idx;
    while start > 0 && is_ident(chars[start - 1]) {
        start -= 1;
    }
    let mut end = idx + 1;
    while end < chars.len() && is_ident(chars[end]) {
        end += 1;
    }
    chars[start..end].iter().collect()
}

fn apply_workspace_edit(
    m: &mut CodeCraftModel,
    title: &str,
    edits_by_file: HashMap<PathBuf, Vec<LspTextEdit>>,
) {
    if edits_by_file.is_empty() {
        return;
    }
    let mut cs = crate::diff::ChangeSet::new(title.to_string());
    let mut updated_contents: Vec<(PathBuf, String)> = Vec::new();

    for (path, edits) in edits_by_file {
        let orig = m
            .tabs
            .iter()
            .find(|t| t.path.as_deref() == Some(path.as_path()))
            .map(|t| t.content.clone())
            .or_else(|| std::fs::read_to_string(&path).ok());
        let Some(orig_txt) = orig else { continue };
        let new_txt = apply_text_edits(&orig_txt, &edits);
        if new_txt != orig_txt {
            cs.add_file_change(path.clone(), new_txt.clone(), None);
            updated_contents.push((path, new_txt));
        }
    }

    if updated_contents.is_empty() {
        m.status_message = m.strings.t("editor.lsp.no_changes").into();
        return;
    }

    let (files, added, removed) = cs.stats();
    match cs.apply_all() {
        Ok(_) => {
            for (path, new_txt) in updated_contents {
                for tab in &mut m.tabs {
                    if tab.path.as_deref() == Some(path.as_path()) {
                        tab.content = new_txt.clone();
                        tab.sync_rope();
                        tab.dirty = false;
                    }
                }
            }
            m.last_agent_changeset = Some(cs);
            m.status_message = m.strings.fmt("editor.lsp.updated", &[&title, &files, &added, &removed]);
        }
        Err(e) => {
            m.status_message = format!("LSP-Edit fehlgeschlagen: {}", e);
        }
    }
}

pub(super) fn render_lsp_overlays(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if let Some((title, edits_by_file)) = m.pending_lsp_workspace_edit.clone() {
        let mut do_apply = false;
        let mut do_cancel = false;
        let mut open = true;
        let ws = m.workspace_root.clone();
        let file_count = edits_by_file.len();
        let edit_count: usize = edits_by_file.values().map(|v| v.len()).sum();

        egui::Window::new(format!(
            "{} ({} {}, {} Edits)",
            title,
            file_count,
            m.strings.tr("files", "Dateien"),
            edit_count
        ))
        .collapsible(false)
        .default_size([560.0, 320.0])
        .anchor(egui::Align2::CENTER_TOP, [0.0, 80.0])
        .open(&mut open)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
                for (path, edits) in &edits_by_file {
                    let shown = ws
                        .as_deref()
                        .and_then(|w| path.strip_prefix(w).ok())
                        .unwrap_or(path.as_path());
                    let orig = m
                        .tabs
                        .iter()
                        .find(|t| t.path.as_deref() == Some(path.as_path()))
                        .map(|t| t.content.clone())
                        .or_else(|| std::fs::read_to_string(path).ok())
                        .unwrap_or_default();
                    let new_txt = apply_text_edits(&orig, edits);
                    ui.label(
                        RichText::new(format!("{} ({} Edits)", shown.display(), edits.len()))
                            .strong()
                            .size(11.5),
                    );
                    for d in crate::diff::compute_diff(&orig, &new_txt)
                        .into_iter()
                        .filter(|l| l.sign == '+' || l.sign == '-')
                        .take(12)
                    {
                        let col = if d.sign == '+' {
                            egui::Color32::from_rgb(137, 209, 133)
                        } else {
                            egui::Color32::from_rgb(244, 135, 113)
                        };
                        ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                    }
                    ui.add_space(4.0);
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                if ui.button(m.strings.tr("Apply All", "Alle anwenden")).clicked() {
                    do_apply = true;
                }
                if ui.button(m.strings.tr("Cancel", "Abbrechen")).clicked() {
                    do_cancel = true;
                }
            });
        });

        if do_apply {
            if let Some((t, e)) = m.pending_lsp_workspace_edit.take() {
                apply_workspace_edit(m, &t, e);
            }
        } else if do_cancel || !open {
            m.pending_lsp_workspace_edit = None;
            m.status_message = m.strings.tr("LSP edit cancelled.", "LSP-Änderung abgebrochen.").to_string();
        }
    }

    // 1. Rename Symbol Dialog (F2)
    if m.show_lsp_rename {
        let mut open = true;
        let mut submit = false;
        let mut cancel = false;
        egui::Window::new(m.strings.tr("Rename Symbol (F2)", "Symbol umbenennen (F2)"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(m.strings.tr("New symbol name:", "Neuer Symbolname:"))
                        .size(11.5),
                );
                let resp = ui.text_edit_singleline(&mut m.lsp_rename_input);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    submit = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    cancel = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(m.strings.tr("Rename", "Umbenennen")).clicked() {
                        submit = true;
                    }
                    if ui.button(m.strings.tr("Cancel", "Abbrechen")).clicked() {
                        cancel = true;
                    }
                });
            });
        if submit {
            let new_name = m.lsp_rename_input.trim().to_string();
            if !new_name.is_empty() {
                if let Some((lang, path, ln, col)) = m.lsp_rename_target.clone() {
                    let content = m
                        .tabs
                        .iter()
                        .find(|t| t.path.as_deref() == Some(path.as_path()))
                        .map(|t| t.content.clone())
                        .unwrap_or_default();
                    m.lsp.request_rename(
                        ctx,
                        &lang,
                        m.workspace_root.as_deref(),
                        Some(&path),
                        &content,
                        ln,
                        col,
                        &new_name,
                    );
                    m.status_message = format!("LSP Rename nach '{}' angefordert…", new_name);
                }
            }
            m.show_lsp_rename = false;
        } else if cancel || !open {
            m.show_lsp_rename = false;
        }
    }

    // 2. Find All References Popup (Shift+F12)
    if m.show_lsp_references {
        let mut open = true;
        let mut jump: Option<(PathBuf, usize, usize)> = None;
        let ws = m.workspace_root.clone();
        egui::Window::new(format!(
            "{} ({})",
            m.strings.tr("References", "Referenzen"),
            m.lsp_references.len()
        ))
        .collapsible(false)
        .default_size([460.0, 240.0])
        .anchor(egui::Align2::CENTER_TOP, [0.0, 100.0])
        .open(&mut open)
        .show(ctx, |ui| {
            if m.lsp_references.is_empty() {
                ui.label(m.strings.tr("No references found.", "Keine Referenzen gefunden."));
            } else {
                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                    for (path, ln, col) in &m.lsp_references {
                        let shown = ws
                            .as_deref()
                            .and_then(|w| path.strip_prefix(w).ok())
                            .unwrap_or(path.as_path());
                        let lbl = format!("{}:{}:{}", shown.display(), ln, col);
                        if ui.selectable_label(false, lbl).clicked() {
                            jump = Some((path.clone(), *ln, *col));
                        }
                    }
                });
            }
        });
        if let Some((path, ln, col)) = jump {
            crate::controller::open_file_at_line(m, ctx, &path, Some(ln));
            m.pending_jump = Some((path, ln, col));
            m.show_lsp_references = false;
        } else if !open {
            m.show_lsp_references = false;
        }
    }

    // 3. Code Actions / Quick Fixes Popup (Ctrl+.)
    if m.show_lsp_code_actions {
        let mut open = true;
        let mut chosen: Option<usize> = None;
        egui::Window::new(m.strings.tr("Quick Fixes (Ctrl+.)", "Quick Fixes (Strg+.)"))
            .collapsible(false)
            .default_size([420.0, 200.0])
            .anchor(egui::Align2::CENTER_TOP, [0.0, 100.0])
            .open(&mut open)
            .show(ctx, |ui| {
                if m.lsp_code_actions.is_empty() {
                    ui.label(m.strings.tr("No quick fixes available.", "Keine Quick Fixes verfügbar."));
                } else {
                    egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                        for (idx, act) in m.lsp_code_actions.iter().enumerate() {
                            if ui.selectable_label(false, &act.title).clicked() {
                                chosen = Some(idx);
                            }
                        }
                    });
                }
            });
        if let Some(idx) = chosen {
            if let Some(act) = m.lsp_code_actions.get(idx).cloned() {
                apply_workspace_edit(m, &format!("LSP Quick Fix: {}", act.title), act.edits);
            }
            m.show_lsp_code_actions = false;
        } else if !open {
            m.show_lsp_code_actions = false;
        }
    }
}
