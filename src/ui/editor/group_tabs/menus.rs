use std::collections::BTreeMap;
use eframe::egui::{self, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;
use crate::ui::editor::TEXT_MUTED;

use super::{GroupTabActions, TabBarLayout, tab_group_key, group_accent_color};

pub(super) fn render_tab_menus(
    ui: &mut egui::Ui,
    ctx: &egui::Context, m: &mut CodeCraftModel,
    layout: &TabBarLayout,
    mut group_mode: u8,
    actions: &mut GroupTabActions<'_>,
) {
    let g_idx = layout.g_idx;
    let num_groups = layout.num_groups;
    let g_active_pos = layout.g_active_pos;
    let item_count = layout.item_count;
    let group_tabs = &layout.group_tabs;
    let hidden_positions = &layout.hidden_positions;
    let has_welcome = layout.has_welcome;
    let show_welcome_inline = layout.show_welcome_inline;
    let is_hamburger_tabs = layout.is_hamburger_tabs;
    let compact_right = layout.compact_right;
    let group_mode_id = layout.group_mode_id;
    let pending_split = &mut *actions.pending_split;
    let pending_close_tab = &mut *actions.pending_close_tab;
    let pending_close_group = &mut *actions.pending_close_group;
    let pending_focus_group = &mut *actions.pending_focus_group;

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
            if ui.button(m.strings.t("editor.new_untitled_file")).clicked() {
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
                    if ui.button(m.strings.t("editor.view_code")).clicked() {
                        m.html_preview_mode = 0;
                        ui.close_menu();
                    }
                    if ui.button(m.strings.t("editor.view_split")).clicked() {
                        m.html_preview_mode = 1;
                        ui.close_menu();
                    }
                    if ui.button(m.strings.t("editor.view_preview")).clicked() {
                        m.html_preview_mode = 2;
                        ui.close_menu();
                    }
                    if ui.button(m.strings.t("editor.open_in_browser")).clicked() {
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
                if ui.button(m.strings.t("editor.close_group")).clicked() {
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
                if is_web_w && ui.small_button("🌐").on_hover_text(m.strings.t("editor.open_in_browser")).clicked() {
                    if let Some(path) = m.tabs.get(t_idx_w).and_then(|t| t.path.clone()) {
                        controller::open_in_system_browser(&path);
                    }
                }
            }
        }
    });
}
