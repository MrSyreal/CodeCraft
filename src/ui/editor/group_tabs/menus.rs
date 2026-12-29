use std::collections::BTreeMap;
use eframe::egui::{self, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;
use crate::ui::editor::TEXT_MUTED;

use super::{GroupTabActions, TabBarLayout, tab_group_key, group_accent_color};

pub(super) fn render_left_tab_controls(
    ui: &mut egui::Ui,
    ctx: &egui::Context, m: &mut CodeCraftModel,
    layout: &TabBarLayout,
    mut group_mode: u8,
    actions: &mut GroupTabActions<'_>,
) {
    let g_idx = layout.g_idx;
    let g_active_pos = layout.g_active_pos;
    let item_count = layout.item_count;
    let group_tabs = &layout.group_tabs;
    let hidden_positions = &layout.hidden_positions;
    let has_welcome = layout.has_welcome;
    let show_welcome_inline = layout.show_welcome_inline;
    let is_hamburger_tabs = layout.is_hamburger_tabs;
    let group_mode_id = layout.group_mode_id;
    let pending_close_tab = &mut *actions.pending_close_tab;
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
                crate::ui::theme::chrome_popup_style(ui);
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
        let plus_id = ui.make_persistent_id(("cc_editor_new_tab_menu", g_idx));
        let plus_resp = crate::ui::theme::chrome_plus_button(
            ui,
            m.strings.tr("New Tab / File", "Neuer Tab / Neue Datei"),
        );
        if plus_resp.clicked() {
            ui.memory_mut(|mem| mem.toggle_popup(plus_id));
        }
        egui::popup_below_widget(
            ui,
            plus_id,
            &plus_resp,
            egui::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                crate::ui::theme::chrome_popup_style(ui);
                ui.set_min_width(210.0);
                if ui.button(m.strings.t("editor.new_untitled_file")).clicked() {
                    m.active_group = g_idx;
                    *pending_focus_group = Some(g_idx);
                    controller::execute_command(m, Command::NewTab, ctx);
                    m.ensure_groups();
                    let new_t = m.tabs.len().saturating_sub(1);
                    if let Some(g) = m.groups.get_mut(g_idx) {
                        if !g.tabs.contains(&new_t) {
                            g.tabs.push(new_t);
                        }
                        g.active_tab = g.tabs.iter().position(|&i| i == new_t).unwrap_or(0);
                    }
                    m.welcome_active = false;
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(m.strings.tr("New Markdown Document", "Neues Markdowndokument")).clicked() {
                    m.active_group = g_idx;
                    *pending_focus_group = Some(g_idx);
                    controller::execute_command(m, Command::NewTab, ctx);
                    m.ensure_groups();
                    let new_t = m.tabs.len().saturating_sub(1);
                    if let Some(t) = m.tabs.get_mut(new_t) {
                        t.title = "Unbenannt.md".into();
                    }
                    if let Some(g) = m.groups.get_mut(g_idx) {
                        if !g.tabs.contains(&new_t) {
                            g.tabs.push(new_t);
                        }
                        g.active_tab = g.tabs.iter().position(|&i| i == new_t).unwrap_or(0);
                    }
                    m.welcome_active = false;
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(m.strings.tr("Open Local Browser", "Neuer integrierter Browser")).clicked() {
                    m.show_bottom_panel = true; m.bottom_tab = crate::model::BottomTab::Browser;
                    ui.memory_mut(|mem| mem.close_popup());
                }
            },
        );
    }

}

pub(super) fn render_right_tab_actions(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    layout: &TabBarLayout,
    mut group_mode: u8,
    actions: &mut GroupTabActions<'_>,
) {
    let g_idx = layout.g_idx;
    let num_groups = layout.num_groups;
    let right_stage = layout.right_stage;
    let group_mode_id = layout.group_mode_id;
    let pending_split = &mut *actions.pending_split;
    let pending_close_group = &mut *actions.pending_close_group;

    ui.spacing_mut().item_spacing.x = 2.0;
    ui.add_space(4.0);
    let more_id = ui.make_persistent_id(("cc_editor_more_menu", g_idx));
    let more_resp = crate::ui::theme::chrome_dots_button(
        ui,
        m.strings.tr("More Editor Actions", "Weitere Editor-Aktionen"),
    );
    if more_resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(more_id));
    }
    egui::popup_below_widget(
        ui,
        more_id,
        &more_resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            crate::ui::theme::chrome_popup_style(ui);
            ui.set_min_width(235.0);
                if ui.button(m.strings.tr("Split Editor Right", "Rechts teilen")).clicked() {
                    *pending_split = Some(g_idx);
                    ui.memory_mut(|mem| mem.close_popup());
                }
                let mut minimap_chk = crate::ui::settings::editor_minimap_enabled(ui.ctx());
                if ui.checkbox(&mut minimap_chk, m.strings.tr("Minimap", "Minimap")).changed() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cc_minimap"), minimap_chk));
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(m.strings.tr("Group:", "Gruppieren:"))
                            .size(11.5)
                            .color(crate::ui::theme::current(ui.ctx()).text_muted),
                    );
                    for (mode_val, lbl) in [
                        (0u8, m.strings.tr("None", "Aus")),
                        (1u8, m.strings.tr("Folder", "Ordner")),
                        (2u8, m.strings.tr("Type", "Typ")),
                    ] {
                        if ui.selectable_label(group_mode == mode_val, lbl).clicked() {
                            group_mode = mode_val;
                            ui.ctx().data_mut(|d| d.insert_persisted(group_mode_id, group_mode));
                            ui.memory_mut(|mem| mem.close_popup());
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
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if ui.button(m.strings.t("editor.view_split")).clicked() {
                            m.html_preview_mode = 1;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if ui.button(m.strings.t("editor.view_preview")).clicked() {
                            m.html_preview_mode = 2;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if ui.button(m.strings.t("editor.open_in_browser")).clicked() {
                            if let Some(path) = m.tabs.get(t_idx_m).and_then(|t| t.path.clone()) {
                                controller::open_in_system_browser(&path);
                            }
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    }
                }
                ui.separator();
                if ui.button(m.strings.close_saved()).clicked() {
                    m.tabs.retain(|t| t.dirty);
                    m.ensure_groups();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(m.strings.close_all()).clicked() {
                    m.tabs.clear();
                    m.active_tab = 0;
                    m.show_welcome_tab = false;
                    m.welcome_active = false;
                    m.ensure_groups();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(m.strings.configure_editors()).clicked() {
                    controller::open_doc_file(m, "agents.json");
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if num_groups > 1 {
                    ui.separator();
                    if ui.button(m.strings.t("editor.close_group")).clicked() {
                        *pending_close_group = Some(g_idx);
                        ui.memory_mut(|mem| mem.close_popup());
                    }
                }
            },
        );

    if right_stage >= 1
        && crate::ui::theme::chrome_split_button(
            ui,
            num_groups > 1,
            m.strings.tr("Split Editor Right", "Editor rechts teilen"),
        )
        .clicked()
    {
        *pending_split = Some(g_idx);
    }
    if right_stage >= 2 {
        let minimap_on = crate::ui::settings::editor_minimap_enabled(ui.ctx());
        let minimap_tip = if minimap_on {
            m.strings.tr("Hide Minimap", "Minimap ausblenden")
        } else {
            m.strings.tr("Show Minimap", "Minimap einblenden")
        };
        if crate::ui::theme::chrome_minimap_button(ui, minimap_on, minimap_tip).clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("cc_minimap"), !minimap_on));
        }
    }
    if right_stage >= 3 {
        if let Some(&t_idx_w) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
            let is_web_w = m
                .tabs
                .get(t_idx_w)
                .and_then(|t| t.path.as_ref())
                .and_then(|p| p.extension())
                .and_then(|e| e.to_str())
                .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                .unwrap_or(false);
            crate::ui::bottom_panel::render_live_stage_trigger(ui, m);
            if is_web_w
                && crate::ui::theme::chrome_icon_button(ui, "🌐", false, m.strings.t("editor.open_in_browser"))
                    .clicked()
            {
                if let Some(path) = m.tabs.get(t_idx_w).and_then(|t| t.path.clone()) {
                    controller::open_in_system_browser(&path);
                }
            }
        }
    }
}
