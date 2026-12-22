use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;

use super::*;

#[allow(unused_variables)]
#[allow(unused_variables, clippy::too_many_arguments)]
pub(super) fn render_group_tab_bar(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    g_idx: usize,
    num_groups: usize,
    is_active_group: bool,
    active_idx: usize,
    fname: &str,
    pending_split: &mut Option<usize>,
    pending_close_tab: &mut Option<(usize, usize)>,
    pending_close_group: &mut Option<usize>,
    pending_focus_group: &mut Option<usize>,
) {
                                                // --- Obere Registerleiste dieser Gruppe (im Original-CodeCraft-Stil) ---
                                                let header = egui::Frame::none()
                                                    .fill(BG_CHROME)
                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 0.0;
                                                            let group_tabs = m.groups[g_idx].tabs.clone();
                                                            let g_active_pos = m.groups[g_idx].active_tab;

                                                            if g_idx == 0 && m.show_welcome_tab {
                                                                let is_cur_w = m.welcome_active || m.tabs.is_empty();
                                                                let bg = if is_cur_w { BG_EDITOR } else { BG_CHROME };
                                                                let fg = if is_cur_w { Color32::WHITE } else { TEXT_MUTED };
                                                                egui::Frame::none()
                                                                    .fill(bg)
                                                                    .inner_margin(Margin::symmetric(12.0, 7.0))
                                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                                    .show(ui, |ui| {
                                                                        ui.horizontal(|ui| {
                                                                            let w_resp = ui
                                                                                .add(
                                                                                    egui::Label::new(
                                                                                        RichText::new(m.strings.tr("Welcome", "Willkommen")).color(fg),
                                                                                    )
                                                                                    .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                                            if w_resp.clicked() {
                                                                                m.welcome_active = true;
                                                                                *pending_focus_group = Some(0);
                                                                            }
                                                                            ui.add_space(6.0);
                                                                            if ui
                                                                                .add(
                                                                                    egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                                                        .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                                                .on_hover_text("Willkommen schließen")
                                                                                .clicked()
                                                                            {
                                                                                m.show_welcome_tab = false;
                                                                                m.welcome_active = false;
                                                                            }
                                                                        });
                                                                    });
                                                            }
                                                            for (pos, &t_idx) in group_tabs.iter().enumerate() {
                                                                let dirty_mark = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
                                                                let title = m.tabs.get(t_idx).map(|t| format!("{}{}", t.title, dirty_mark)).unwrap_or_else(|| "Tab".into());
                                                                let is_cur = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                                                                let bg = if is_cur { BG_EDITOR } else { BG_CHROME };
                                                                let fg = if is_cur { Color32::WHITE } else { TEXT_MUTED };

                                                                egui::Frame::none()
                                                                    .fill(bg)
                                                                    .inner_margin(Margin::symmetric(12.0, 7.0))
                                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                                    .show(ui, |ui| {
                                                                        ui.horizontal(|ui| {
                                                                            let tab_resp = ui
                                                                                .add(
                                                                                    egui::Label::new(RichText::new(title).color(fg))
                                                                                        .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                                            if tab_resp.clicked() {
                                                                                m.groups[g_idx].active_tab = pos;
                                                                                *pending_focus_group = Some(g_idx);
                                                                                m.active_tab = t_idx;
                                                                                m.welcome_active = false;
                                                                            }
                                                                            let is_web_tab = m.tabs.get(t_idx)
                                                                                .and_then(|t| t.path.as_ref())
                                                                                .and_then(|p| p.extension())
                                                                                .and_then(|e| e.to_str())
                                                                                .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                                .unwrap_or(false);
                                                                            tab_resp.context_menu(|ui| {
                                                                                if ui.button("Schließen (Strg+W)").clicked() {
                                                                                    *pending_close_tab = Some((g_idx, pos));
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Andere schließen").clicked() {
                                                                                    m.groups[g_idx].tabs = vec![t_idx];
                                                                                    m.groups[g_idx].active_tab = 0;
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Rechts schließen").clicked() {
                                                                                    m.groups[g_idx].tabs.truncate(pos + 1);
                                                                                    if m.groups[g_idx].active_tab > pos {
                                                                                        m.groups[g_idx].active_tab = pos;
                                                                                    }
                                                                                    ui.close_menu();
                                                                                }
                                                                                ui.separator();
                                                                                if ui.button("Gespeicherte schließen (Strg+K U)").clicked() {
                                                                                    m.tabs.retain(|t| t.dirty);
                                                                                    m.ensure_groups();
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Alle schließen (Strg+K W)").clicked() {
                                                                                    m.tabs.clear();
                                                                                    m.active_tab = 0;
                                                                                    m.groups = vec![crate::model::EditorGroup { tabs: vec![], active_tab: 0, width_ratio: 1.0 }];
                                                                                    m.active_group = 0;
                                                                                    ui.close_menu();
                                                                                }
                                                                                if let Some(path) = m.tabs.get(t_idx).and_then(|t| t.path.clone()) {
                                                                                    ui.separator();
                                                                                    if ui.button("Pfad kopieren").clicked() {
                                                                                        ui.output_mut(|o| o.copied_text = path.display().to_string());
                                                                                        ui.close_menu();
                                                                                    }
                                                                                    if is_web_tab {
                                                                                        ui.separator();
                                                                                        if ui.button("🌐 Im Browser öffnen").clicked() {
                                                                                            controller::open_in_system_browser(&path);
                                                                                            ui.close_menu();
                                                                                        }
                                                                                    }
                                                                                }
                                                                                if let Some(path) = m.tabs.get(t_idx).and_then(|t| t.path.clone()) {
                                                                                    if ui.button(m.strings.tr("Open Parent Folder", "Übergeordneten Ordner öffnen")).clicked() {
                                                                                        if let Some(parent) = path.parent() {
                                                                                            controller::open_in_system_browser(parent);
                                                                                        }
                                                                                        ui.close_menu();
                                                                                    }
                                                                                    if ui.button(m.strings.tr("Add File to Chat", "Datei zum Chat hinzufügen")).clicked() {
                                                                                        m.show_right_chat = true;
                                                                                        if !m.chat_input.is_empty() {
                                                                                            m.chat_input.push(' ');
                                                                                        }
                                                                                        m.chat_input.push_str(&format!("@{}", path.display()));
                                                                                        ui.close_menu();
                                                                                    }
                                                                                }
                                                                                ui.separator();
                                                                                if ui.button("Rechts teilen").clicked() {
                                                                                    *pending_split = Some(g_idx);
                                                                                    ui.close_menu();
                                                                                }
                                                                            });
                                                                            ui.add_space(6.0);
                                                                            if ui
                                                                                .add(
                                                                                    egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                                                        .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                                                .on_hover_text("Register schließen")
                                                                                .clicked()
                                                                            {
                                                                                *pending_close_tab = Some((g_idx, pos));
                                                                            }
                                                                        });
                                                                    });
                                                            }

                                                            ui.add_space(6.0);
                                                            ui.menu_button(RichText::new("+").size(15.0).color(TEXT_MUTED), |ui| {
                                                                if ui.button("Neue unbenannte Textdatei").clicked() {
                                                                    controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                                                    ui.close_menu();
                                                                }
                                                                if ui.button("Neues Markdowndokument").clicked() {
                                                                    controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                                                    if let Some(t) = m.tabs.last_mut() {
                                                                        t.title = "Unbenannt.md".into();
                                                                    }
                                                                    ui.close_menu();
                                                                }
                                                                if ui.button("Neuer integrierter Browser").clicked() {
                                                                    let _ = std::process::Command::new("xdg-open").arg("http://localhost:8000").spawn();
                                                                    ui.close_menu();
                                                                }
                                                            });
                                                            // Rechts: Split-Button (||) + Drei-Punkte-Menü (...)
                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                ui.add_space(6.0);
                                                                ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                                                                    if ui.button("Rechts teilen").clicked() {
                                                                        *pending_split = Some(g_idx);
                                                                        ui.close_menu();
                                                                    }
                                                                    ui.separator();
                                                                    ui.checkbox(&mut m.auto_save, "Auto-Save");
                                                                    if let Some(&t_idx_m) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                                        let is_web = m.tabs.get(t_idx_m)
                                                                            .and_then(|t| t.path.as_ref())
                                                                            .and_then(|p| p.extension())
                                                                            .and_then(|e| e.to_str())
                                                                            .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                            .unwrap_or(false);
                                                                        if is_web {
                                                                            ui.separator();
                                                                            if ui.button("Ansicht: Code").clicked() {
                                                                                m.html_preview_mode = 0;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Ansicht: Split").clicked() {
                                                                                m.html_preview_mode = 1;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Ansicht: Vorschau").clicked() {
                                                                                m.html_preview_mode = 2;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Im Browser öffnen").clicked() {
                                                                                if let Some(path) = m.tabs.get(t_idx_m).and_then(|t| t.path.clone()) {
                                                                                    controller::open_in_system_browser(&path);
                                                                                }
                                                                                ui.close_menu();
                                                                            }
                                                                        }
                                                                    }
                                                                    ui.separator();
                                                                    if ui.button(m.strings.close_saved()).clicked() {
                                                                        m.tabs.retain(|t| t.dirty);
                                                                        m.ensure_groups();
                                                                        ui.close_menu();
                                                                    }
                                                                    if ui.button(m.strings.close_all()).clicked() {
                                                                        m.tabs.clear();
                                                                        m.active_tab = 0;
                                                                        m.show_welcome_tab = false;
                                                                        m.welcome_active = false;
                                                                        m.ensure_groups();
                                                                        ui.close_menu();
                                                                    }
                                                                    if ui.button(m.strings.configure_editors()).clicked() {
                                                                        controller::open_doc_file(m, "agents.json");
                                                                        ui.close_menu();
                                                                    }
                                                                    if num_groups > 1 {
                                                                        ui.separator();
                                                                        if ui.button("Gruppe schließen").clicked() {
                                                                            *pending_close_group = Some(g_idx);
                                                                            ui.close_menu();
                                                                        }
                                                                    }
                                                                });
                                                                if ui.small_button("||").on_hover_text("Editor rechts teilen").clicked() {
                                                                    *pending_split = Some(g_idx);
                                                                }
                                                                if let Some(&t_idx_w) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                                    let is_web_w = m.tabs.get(t_idx_w)
                                                                        .and_then(|t| t.path.as_ref())
                                                                        .and_then(|p| p.extension())
                                                                        .and_then(|e| e.to_str())
                                                                        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                        .unwrap_or(false);
                                                                    if is_web_w && ui.small_button("🌐").on_hover_text("Im Browser öffnen").clicked() {
                                                                        if let Some(path) = m.tabs.get(t_idx_w).and_then(|t| t.path.clone()) {
                                                                            controller::open_in_system_browser(&path);
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        });
                                                    });

                                                if is_active_group {
                                                    let r = header.response.rect;
                                                    ui.painter().line_segment(
                                                        [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
                                                        Stroke::new(2.0_f32, ACCENT_BLUE),
                                                    );
                                                }
                                                if header.response.clicked() {
                                                    *pending_focus_group = Some(g_idx);
                                                }

}
