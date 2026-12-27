use eframe::egui::{self, Margin, RichText, Stroke};
use crate::controller;
use crate::model::CodeCraftModel;

use super::{GroupTabActions, TabBarLayout, truncate_tab_title, tab_group_key, group_accent_color};

pub(super) fn render_tab_strip(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    layout: &TabBarLayout,
    group_mode: u8,
    actions: &mut GroupTabActions<'_>,
) {
    let pal = crate::ui::theme::current(ui.ctx());
    let g_idx = layout.g_idx;
    let g_active_pos = layout.g_active_pos;
    let group_tabs = &layout.group_tabs;
    let visible_positions = &layout.visible_positions;
    let show_welcome_inline = layout.show_welcome_inline;
    let show_inactive_close = layout.show_inactive_close;
    let pad_x = layout.pad_x;
    let max_chars = layout.max_chars;
    let pending_split = &mut *actions.pending_split;
    let pending_close_tab = &mut *actions.pending_close_tab;
    let pending_focus_group = &mut *actions.pending_focus_group;

    // Willkommen-Tab (falls inline)
    if show_welcome_inline {
        let is_cur_w = m.welcome_active || m.tabs.is_empty();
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
                            .on_hover_text(m.strings.t("editor.close_welcome"))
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
    for &pos in visible_positions {
        let t_idx = group_tabs[pos];
        let dirty_mark = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
        let full_title = m
            .tabs
            .get(t_idx)
            .map(|t| format!("{}{}", t.title, dirty_mark))
            .unwrap_or_else(|| "Tab".into());
        let shown_title = truncate_tab_title(&full_title, max_chars);
        let is_cur = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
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
                        if ui.button(m.strings.t("editor.close_tab")).clicked() {
                            *pending_close_tab = Some((g_idx, pos));
                            ui.close_menu();
                        }
                        if ui.button(m.strings.t("editor.close_others")).clicked() {
                            m.groups[g_idx].tabs = vec![t_idx];
                            m.groups[g_idx].active_tab = 0;
                            ui.close_menu();
                        }
                        if ui.button(m.strings.t("editor.close_right")).clicked() {
                            m.groups[g_idx].tabs.truncate(pos + 1);
                            if m.groups[g_idx].active_tab > pos {
                                m.groups[g_idx].active_tab = pos;
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(m.strings.t("editor.close_saved")).clicked() {
                            m.tabs.retain(|t| t.dirty);
                            m.ensure_groups();
                            ui.close_menu();
                        }
                        if ui.button(m.strings.t("editor.close_all")).clicked() {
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
                                if ui.button(m.strings.t("editor.open_in_browser_icon")).clicked() {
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
                            .on_hover_text(m.strings.t("editor.close_tab_short"))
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
}
