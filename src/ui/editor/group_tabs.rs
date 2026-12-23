use std::collections::BTreeMap;
use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;

use super::*;

fn truncate_tab_title(s: &str, max_chars: usize) -> String {
    if max_chars == usize::MAX || s.chars().count() <= max_chars {
        return s.to_string();
    }
    let keep = max_chars.saturating_sub(1).max(3);
    let mut out: String = s.chars().take(keep).collect();
    out.push('…');
    out
}

fn tab_group_key(m: &CodeCraftModel, t_idx: usize, mode: u8) -> String {
    let Some(tab) = m.tabs.get(t_idx) else {
        return "Sonstige".into();
    };
    match mode {
        1 => tab
            .path
            .as_ref()
            .and_then(|p| p.parent())
            .and_then(|p| p.file_name())
            .map(|n| format!("📁 {}", n.to_string_lossy()))
            .unwrap_or_else(|| "📁 Workspace".into()),
        2 => tab
            .path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.to_ascii_lowercase()))
            .unwrap_or_else(|| "Text".into()),
        _ => String::new(),
    }
}

fn group_accent_color(key: &str) -> Color32 {
    let palette = [
        Color32::from_rgb(79, 193, 255),
        Color32::from_rgb(78, 201, 176),
        Color32::from_rgb(220, 180, 90),
        Color32::from_rgb(197, 134, 192),
        Color32::from_rgb(244, 135, 113),
        Color32::from_rgb(137, 209, 133),
    ];
    let hash = key.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    palette[hash % palette.len()]
}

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
    // Gruppierungsmodus: 0 = Aus, 1 = Nach Ordner, 2 = Nach Dateityp
    let group_mode_id = egui::Id::new("cc_tab_group_mode");
    let mut group_mode: u8 = ui.ctx().data_mut(|d| *d.get_persisted_mut_or(group_mode_id, 0u8));

    let header = egui::Frame::none()
        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
        .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border))
        .show(ui, |ui| {
            let total_bar_w = ui.available_width();
            let compact_right = total_bar_w < 320.0;
            let right_reserve = if compact_right { 34.0 } else { 88.0 };

            let group_tabs = m.groups[g_idx].tabs.clone();
            let g_active_pos = m.groups[g_idx].active_tab;
            let has_welcome = g_idx == 0 && m.show_welcome_tab;
            let item_count = group_tabs.len() + usize::from(has_welcome);

            let tabs_budget = (total_bar_w - right_reserve - 32.0).max(0.0);
            let per_tab = if item_count == 0 {
                160.0
            } else {
                tabs_budget / (item_count as f32)
            };

            // Stufe 1: dynamisch schrumpfen (Padding + Titelkürzung)
            let (pad_x, max_chars, base_inactive_close) = if per_tab >= 135.0 {
                (12.0_f32, usize::MAX, true)
            } else if per_tab >= 92.0 {
                (7.0_f32, 14usize, true)
            } else {
                (5.0_f32, 9usize, false)
            };
            let show_inactive_close = base_inactive_close
                && !crate::ui::settings::workbench_tab_close_active_only(ui.ctx());

            // Stufe 2 (•••) & Stufe 3 (☰)
            let is_hamburger_tabs = item_count > 0 && tabs_budget < 115.0;
            let needs_overflow = !is_hamburger_tabs && item_count > 1 && per_tab < 66.0;

            let mut visible_positions: Vec<usize> = Vec::new();
            let mut hidden_positions: Vec<usize> = Vec::new();
            let mut show_welcome_inline = has_welcome && !is_hamburger_tabs;

            if is_hamburger_tabs {
                hidden_positions.extend(0..group_tabs.len());
            } else if needs_overflow {
                let max_vis_total = ((tabs_budget - 34.0) / 76.0).floor().max(1.0) as usize;
                let max_vis_tabs = if show_welcome_inline && m.welcome_active {
                    max_vis_total.saturating_sub(1)
                } else {
                    if show_welcome_inline && group_tabs.len() >= max_vis_total {
                        show_welcome_inline = false;
                    }
                    max_vis_total
                };

                if !group_tabs.is_empty() && max_vis_tabs > 0 {
                    let center = g_active_pos.min(group_tabs.len() - 1);
                    let half = max_vis_tabs / 2;
                    let start = center.saturating_sub(half).min(group_tabs.len().saturating_sub(max_vis_tabs));
                    let end = (start + max_vis_tabs).min(group_tabs.len());
                    for pos in 0..group_tabs.len() {
                        if pos >= start && pos < end {
                            visible_positions.push(pos);
                        } else {
                            hidden_positions.push(pos);
                        }
                    }
                } else {
                    hidden_positions.extend(0..group_tabs.len());
                }
            } else {
                visible_positions.extend(0..group_tabs.len());
            }

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;

                // Willkommen-Tab (falls inline)
                if show_welcome_inline {
                    let is_cur_w = m.welcome_active || m.tabs.is_empty();
                    let pal = crate::ui::theme::current(ui.ctx());
                    let bg = if is_cur_w { pal.bg_editor } else { pal.bg_chrome };
                    let fg = if is_cur_w { pal.text_bright } else { pal.text_muted };
                    let w_lbl = truncate_tab_title(m.strings.tr("Welcome", "Willkommen"), max_chars);
                    egui::Frame::none()
                        .fill(bg)
                        .inner_margin(Margin::symmetric(pad_x, 7.0))
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let w_resp = ui
                                    .add(egui::Label::new(RichText::new(w_lbl).color(fg)).sense(egui::Sense::click()))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(m.strings.tr("Welcome", "Willkommen"));
                                if w_resp.clicked() {
                                    m.welcome_active = true;
                                    *pending_focus_group = Some(0);
                                }
                                if is_cur_w || show_inactive_close {
                                    ui.add_space(5.0);
                                    if ui
                                        .add(
                                            egui::Label::new(RichText::new("×").size(15.0).color(pal.text_muted))
                                                .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text("Willkommen schließen")
                                        .clicked()
                                    {
                                        m.show_welcome_tab = false;
                                        m.welcome_active = false;
                                    }
                                }
                            });
                        });
                }

                // Sichtbare Editor-Tabs
                for &pos in &visible_positions {
                    let t_idx = group_tabs[pos];
                    let dirty_mark = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
                    let full_title = m
                        .tabs
                        .get(t_idx)
                        .map(|t| format!("{}{}", t.title, dirty_mark))
                        .unwrap_or_else(|| "Tab".into());
                    let shown_title = truncate_tab_title(&full_title, max_chars);
                    let is_cur = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                    let pal = crate::ui::theme::current(ui.ctx());
                    let bg = if is_cur { pal.bg_editor } else { pal.bg_chrome };
                    let fg = if is_cur { pal.text_bright } else { pal.text_muted };
                    let g_key = if group_mode != 0 {
                        tab_group_key(m, t_idx, group_mode)
                    } else {
                        String::new()
                    };

                    let tab_frame = egui::Frame::none()
                        .fill(bg)
                        .inner_margin(Margin::symmetric(pad_x, 7.0))
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let hover_txt = if g_key.is_empty() {
                                    full_title.clone()
                                } else {
                                    format!("{}  [{}]", full_title, g_key)
                                };
                                let tab_resp = ui
                                    .add(egui::Label::new(RichText::new(shown_title).color(fg)).sense(egui::Sense::click()))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(hover_txt);
                                if tab_resp.clicked() {
                                    m.groups[g_idx].active_tab = pos;
                                    *pending_focus_group = Some(g_idx);
                                    m.active_tab = t_idx;
                                    m.welcome_active = false;
                                }
                                let is_web_tab = m
                                    .tabs
                                    .get(t_idx)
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
                                if is_cur || show_inactive_close {
                                    ui.add_space(5.0);
                                    if ui
                                        .add(
                                            egui::Label::new(RichText::new("×").size(15.0).color(pal.text_muted))
                                                .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text("Register schließen")
                                        .clicked()
                                    {
                                        *pending_close_tab = Some((g_idx, pos));
                                    }
                                }
                            });
                        });

                    // Farbige Gruppen-Akzentlinie unten am Tab bei aktiver Gruppierung
                    if !g_key.is_empty() {
                        let r = tab_frame.response.rect;
                        ui.painter().line_segment(
                            [egui::pos2(r.left() + 2.0, r.bottom() - 1.5), egui::pos2(r.right() - 2.0, r.bottom() - 1.5)],
                            Stroke::new(2.0_f32, group_accent_color(&g_key)),
                        );
                    }
                }

                // Overflow-Button für Tabs (••• oder ☰) + Gruppierungsansicht
                let has_hidden_welcome = has_welcome && !show_welcome_inline;
                if is_hamburger_tabs || !hidden_positions.is_empty() || has_hidden_welcome {
                    ui.add_space(4.0);
                    let ov_id = ui.make_persistent_id(("cc_editor_tabs_overflow", g_idx));
                    let hidden_cnt = hidden_positions.len() + usize::from(has_hidden_welcome);
                    let ov_tip = if is_hamburger_tabs {
                        format!("{} ({})", m.strings.tr("Open Tabs", "Offene Tabs"), item_count)
                    } else {
                        format!("{} (+{})", m.strings.tr("More Tabs", "Weitere Tabs"), hidden_cnt)
                    };
                    let ov_resp = crate::ui::menus::vs_overflow_icon(ui, is_hamburger_tabs, &ov_tip);
                    if ov_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(ov_id));
                    }

                    egui::popup_below_widget(
                        ui,
                        ov_id,
                        &ov_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                            ui.set_min_width(240.0);
                            // Gruppierungs-Umschalter
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(m.strings.tr("Group:", "Gruppieren:")).size(11.0).color(TEXT_MUTED));
                                for (mode_val, lbl) in [
                                    (0u8, m.strings.tr("None", "Aus")),
                                    (1u8, m.strings.tr("Folder", "Ordner")),
                                    (2u8, m.strings.tr("Type", "Typ")),
                                ] {
                                    if ui.selectable_label(group_mode == mode_val, lbl).clicked() {
                                        group_mode = mode_val;
                                        ui.ctx().data_mut(|d| d.insert_persisted(group_mode_id, group_mode));
                                    }
                                }
                            });
                            ui.separator();

                            if has_hidden_welcome {
                                let sel = m.welcome_active;
                                if ui.selectable_label(sel, format!("{} {}", if sel { "✓" } else { "  " }, m.strings.tr("Welcome", "Willkommen"))).clicked() {
                                    m.welcome_active = true;
                                    *pending_focus_group = Some(0);
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            }

                            let list_positions: Vec<usize> = if is_hamburger_tabs || group_mode != 0 {
                                (0..group_tabs.len()).collect()
                            } else {
                                hidden_positions.clone()
                            };

                            if group_mode == 0 {
                                for pos in list_positions {
                                    let t_idx = group_tabs[pos];
                                    let dirty = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
                                    let title = m.tabs.get(t_idx).map(|t| format!("{}{}", t.title, dirty)).unwrap_or_else(|| "Tab".into());
                                    let sel = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                                    ui.horizontal(|ui| {
                                        if ui.selectable_label(sel, format!("{} {}", if sel { "✓" } else { "  " }, title)).clicked() {
                                            m.groups[g_idx].active_tab = pos;
                                            *pending_focus_group = Some(g_idx);
                                            m.active_tab = t_idx;
                                            m.welcome_active = false;
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui.small_button("×").clicked() {
                                                *pending_close_tab = Some((g_idx, pos));
                                            }
                                        });
                                    });
                                }
                            } else {
                                let mut grouped: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
                                for pos in list_positions {
                                    let t_idx = group_tabs[pos];
                                    let key = tab_group_key(m, t_idx, group_mode);
                                    grouped.entry(key).or_default().push((pos, t_idx));
                                }
                                let mut close_group_tabs: Option<Vec<usize>> = None;
                                for (g_name, entries) in &grouped {
                                    let col = group_accent_color(g_name);
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(format!("{} ({})", g_name, entries.len())).size(11.5).strong().color(col));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .small_button("×")
                                                .on_hover_text(m.strings.tr("Close Group", "Gruppe schließen"))
                                                .clicked()
                                            {
                                                close_group_tabs = Some(entries.iter().map(|&(_, ti)| ti).collect());
                                            }
                                        });
                                    });
                                    for &(pos, t_idx) in entries {
                                        let dirty = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
                                        let title = m.tabs.get(t_idx).map(|t| format!("{}{}", t.title, dirty)).unwrap_or_else(|| "Tab".into());
                                        let sel = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                                        ui.horizontal(|ui| {
                                            ui.add_space(10.0);
                                            if ui.selectable_label(sel, format!("{} {}", if sel { "✓" } else { "  " }, title)).clicked() {
                                                m.groups[g_idx].active_tab = pos;
                                                *pending_focus_group = Some(g_idx);
                                                m.active_tab = t_idx;
                                                m.welcome_active = false;
                                                ui.memory_mut(|mem| mem.close_popup());
                                            }
                                        });
                                    }
                                    ui.add_space(2.0);
                                }
                                if let Some(to_rm) = close_group_tabs {
                                    m.groups[g_idx].tabs.retain(|ti| !to_rm.contains(ti));
                                    if m.groups[g_idx].active_tab >= m.groups[g_idx].tabs.len() {
                                        m.groups[g_idx].active_tab = m.groups[g_idx].tabs.len().saturating_sub(1);
                                    }
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            }
                        },
                    );
                }

                ui.add_space(4.0);
                if !is_hamburger_tabs {
                    ui.menu_button(RichText::new("+").size(15.0).color(TEXT_MUTED), |ui| {
                        if ui.button("Neue unbenannte Textdatei").clicked() {
                            controller::execute_command(m, Command::NewTab, ctx);
                            m.ensure_groups();
                            ui.close_menu();
                        }
                        if ui.button("Neues Markdowndokument").clicked() {
                            controller::execute_command(m, Command::NewTab, ctx);
                            m.ensure_groups();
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
                }

                // Rechts: Split-Button (||) + Drei-Punkte-Menü (...) bzw. kompakt in …
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(6.0);
                    ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                        if ui.button("Rechts teilen").clicked() {
                            *pending_split = Some(g_idx);
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.menu_button(m.strings.tr("Tab Grouping", "Tab-Gruppierung"), |ui| {
                            for (mode_val, lbl) in [
                                (0u8, m.strings.tr("None", "Keine")),
                                (1u8, m.strings.tr("By Folder", "Nach Ordner")),
                                (2u8, m.strings.tr("By File Type", "Nach Dateityp")),
                            ] {
                                if ui.selectable_label(group_mode == mode_val, lbl).clicked() {
                                    group_mode = mode_val;
                                    ui.ctx().data_mut(|d| d.insert_persisted(group_mode_id, group_mode));
                                    ui.close_menu();
                                }
                            }
                        });
                        ui.checkbox(&mut m.auto_save, "Auto-Save");
                        if let Some(&t_idx_m) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                            let is_web = m
                                .tabs
                                .get(t_idx_m)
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

                    if !compact_right {
                        if ui.small_button("||").on_hover_text("Editor rechts teilen").clicked() {
                            *pending_split = Some(g_idx);
                        }
                        if let Some(&t_idx_w) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                            let is_web_w = m
                                .tabs
                                .get(t_idx_w)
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
