use eframe::egui::{self, Color32, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};

use crate::ui::sidebar::*;


mod icons;
mod tree;

use icons::*;
use tree::*;

#[allow(unused_variables)]
pub(super) fn render_explorer(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Explorer").size(12.5).color(crate::ui::theme::current(ui.ctx()).text_bright).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if m.workspace_root.is_some()
                                && ui.small_button("↻").on_hover_text("Aktualisieren").clicked()
                            {
                                m.git.refresh(m.workspace_root.as_deref());
                            }
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .id_salt("explorer_full_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // ── Sektion 1: Geöffneter Ordner / Kein Ordner ──
                            let folder_title = match &m.workspace_root {
                                None => m.strings.tr("No Folder Opened.", "Es Ist Kein Ordner Geöffnet.").to_string(),
                                Some(ws) => ws
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_uppercase())
                                    .unwrap_or_else(|| "ORDNER".into()),
                            };
                            egui::CollapsingHeader::new(RichText::new(folder_title).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright))
                                .default_open(true)
                                .show(ui, |ui| {
                                    match m.workspace_root.clone() {
                                        None => {
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(m.strings.tr("You have not opened a folder yet.", "Sie haben noch keinen Ordner geöffnet."))
                                                        .size(11.5)
                                                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(8.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new(m.strings.tr("Open Folder", "Ordner öffnen")).color(Color32::WHITE))
                                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                                )
                                                .clicked()
                                            {
                                                controller::execute_command(m, Command::OpenFolder, ctx);
                                            }
                                            ui.add_space(8.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(m.strings.tr("You can clone a repository locally.", "Sie können ein Repository lokal klonen."))
                                                        .size(11.5)
                                                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(6.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new(m.strings.tr("Clone Repository", "Repository klonen")).color(Color32::WHITE))
                                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                                )
                                                .clicked()
                                            {
                                                m.git.show_clone_dialog = true;
                                            }
                                        }
                                        Some(ws) => {
                                            if let Ok(read_dir) = std::fs::read_dir(&ws) {
                                                let _ = read_dir;
                                                let ws_root = ws.clone();
                                                let mut to_delete: Option<std::path::PathBuf> = None;
                                                render_dir_tree(ui, &ws_root, &ws_root, m, ctx, &mut to_delete, 0);
                                                if let Some(target) = to_delete {
                                                    controller::delete_path(m, &target);
                                                }
                                            }
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 2: Klickbare Gliederung (LSP documentSymbol + Fallback) ──
                            let mut pending_outline_jump: Option<(usize, usize, usize)> = None;
                            egui::CollapsingHeader::new(RichText::new(m.strings.tr("Outline", "Gliederung")).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_idx = m.active_tab;
                                    let active_tab = m.tabs.get(active_idx);
                                    let symbols = if let Some(tab) = active_tab {
                                        let lang = crate::completions::detect_language(
                                            m.status_language_override.as_deref(),
                                            tab.path.as_deref(),
                                            &tab.title,
                                        );
                                        let lsp_syms = m.lsp.current_document_symbols(&lang, tab.path.as_deref());
                                        if lsp_syms.is_empty() {
                                            crate::ui::editor::symbols::extract_symbols(&tab.content, tab.path.as_deref())
                                        } else {
                                            lsp_syms
                                        }
                                    } else {
                                        Vec::new()
                                    };
                                    if symbols.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(m.strings.tr("The active editor cannot provide outline information.", "Der aktive Editor kann keine Gliederungsinformationen angeben."))
                                                    .size(11.0)
                                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                            )
                                            .wrap(),
                                        );
                                    } else {
                                        let cur_sym = crate::ui::editor::symbols::active_symbol(&symbols, m.editor_cursor_line);
                                        let pal = crate::ui::theme::current(ui.ctx());
                                        for sym in &symbols {
                                            let indent = "  ".repeat(sym.depth.min(3));
                                            let selected = cur_sym.is_some_and(|c| c.line_1based == sym.line_1based && c.name == sym.name);
                                            let text_col = if selected { pal.accent } else { pal.text_bright };
                                            let lbl = format!("{}{:>3}  {:<6} {}", indent, sym.line_1based, sym.kind, sym.name);
                                            if ui
                                                .add(egui::SelectableLabel::new(
                                                    selected,
                                                    RichText::new(lbl).monospace().size(10.5).color(text_col),
                                                ))
                                                .clicked()
                                            {
                                                pending_outline_jump = Some((active_idx, sym.line_1based, sym.col_1based));
                                            }
                                        }
                                    }
                                });
                            if let Some((t_idx, ln, col)) = pending_outline_jump {
                                crate::ui::editor::symbols::jump_to_symbol(m, ctx, t_idx, ln, col);
                            }

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 3: Zeitachse (Git-Verlauf der aktiven Datei) ──
                            egui::CollapsingHeader::new(RichText::new(m.strings.tr("Timeline", "Zeitachse")).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
                                    if let (Some(_ws), Some(file)) = (m.workspace_root.as_deref(), active_path) {
                                        if ui.small_button(m.strings.tr("↻ Load History (Terminal)", "↻ Verlauf laden (Terminal)")).clicked() {
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.active_pty_mut().send_line(&format!("git log -n 10 --oneline -- \"{}\"", file.display()));
                                        }
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(m.strings.tr("The active editor cannot provide timeline information.", "Der aktive Editor kann keine Zeitachseninformationen bereitstellen."))
                                                    .size(11.0)
                                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                            )
                                            .wrap(),
                                        );
                                    }
                                });
                        });
                
}
