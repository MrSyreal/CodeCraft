use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::model::CodeCraftModel;

use super::*;

pub(super) fn render_find_and_autocomplete(ui: &mut egui::Ui, m: &mut CodeCraftModel, active_idx: usize, fname: &str, is_web: bool) {
    if m.git.is_repo {
        if let (Some(ws), Some(tab_path)) = (m.workspace_root.clone(), m.tabs[active_idx].path.clone()) {
            if let Ok(rel) = tab_path.strip_prefix(&ws) {
                let rel_s = rel.to_string_lossy().to_string();
                let is_unstaged = m.git.unstaged_changes.iter().any(|c| c.path == rel_s);
                if is_unstaged {
                    ui.horizontal(|ui| {
                        if ui
                            .small_button(m.strings.t("tr.stage_hunk_at_cursor_4f42c0"))
                            .clicked()
                        {
                            let ln = m.editor_cursor_line.max(1);
                            match m.git.stage_hunk_at_line(&ws, &rel_s, ln) {
                                Ok(msg) => m.status_message = msg,
                                Err(err) => m.status_message = err,
                            }
                        }
                    });
                }
            }
        }
    }
    let tab = &mut m.tabs[active_idx];
    let auto_key = egui::Id::new(("cc_merge_auto_opened", active_idx));
    if !crate::git::merge::has_conflicts(&tab.content) {
        ui.ctx().data_mut(|d| d.remove::<bool>(auto_key));
    } else {
        let already = ui.ctx().data(|d| d.get_temp::<bool>(auto_key).unwrap_or(false));
        if !already && crate::ui::settings::git_three_way_merge_enabled(ui.ctx()) {
            m.git.show_merge_view = true;
            ui.ctx().data_mut(|d| d.insert_temp(auto_key, true));
        }
    }
    let tab = &mut m.tabs[active_idx];
    if crate::git::merge::has_conflicts(&tab.content) {
        let conflicts = crate::git::merge::find_conflicts(&tab.content);
        if let Some(first) = conflicts.first() {
            let line_s = first.start_line.to_string();
            let count_s = conflicts.len().to_string();
            egui::Frame::none()
                .fill(Color32::from_rgb(66, 44, 22))
                .inner_margin(Margin::symmetric(10.0, 4.0))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(190, 125, 50)))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let title = m.strings.tf("git.merge.banner", &[("count", &count_s), ("line", &line_s)]);
                        ui.label(RichText::new(title).strong().size(11.5).color(Color32::from_rgb(255, 220, 150)));
                        let mut one_choice = None;
                        let mut all_choice = None;
                        if ui.small_button(m.strings.t("git.merge.accept_current")).clicked() {
                            one_choice = Some(crate::git::merge::ConflictChoice::Current);
                        }
                        if ui.small_button(m.strings.t("git.merge.accept_incoming")).clicked() {
                            one_choice = Some(crate::git::merge::ConflictChoice::Incoming);
                        }
                        if ui.small_button(m.strings.t("git.merge.accept_both")).clicked() {
                            one_choice = Some(crate::git::merge::ConflictChoice::Both);
                        }
                        if ui.small_button(m.strings.t("tr.3_way_view_b84cca")).clicked() {
                            m.git.show_merge_view = true;
                        }
                        if conflicts.len() > 1 {
                            if ui.small_button(m.strings.t("git.merge.all_current")).clicked() {
                                all_choice = Some(crate::git::merge::ConflictChoice::Current);
                            }
                            if ui.small_button(m.strings.t("git.merge.all_incoming")).clicked() {
                                all_choice = Some(crate::git::merge::ConflictChoice::Incoming);
                            }
                        }
                        if let Some(ch) = one_choice {
                            if let Some(next) = crate::git::merge::resolve_conflict(&tab.content, 0, ch) {
                                m.undo_stack.push(tab.content.clone());
                                m.redo_stack.clear();
                                tab.content = next;
                                tab.dirty = true;
                                tab.sync_rope();
                                m.status_message = m.strings.tf("git.merge.resolved_one", &[("line", &line_s)]);
                            }
                        } else if let Some(ch) = all_choice {
                            let (next, resolved) = crate::git::merge::resolve_all_conflicts(&tab.content, ch);
                            if resolved > 0 {
                                m.undo_stack.push(tab.content.clone());
                                m.redo_stack.clear();
                                tab.content = next;
                                tab.dirty = true;
                                tab.sync_rope();
                                m.status_message = m.strings.tf("git.merge.resolved_all", &[("count", &resolved.to_string())]);
                            }
                        }
                    });
                });
        }
    }
// 2. Suchen & Ersetzen-Leiste (Strg+F / Strg+H)
                if m.show_find_bar {
                    egui::Frame::none()
                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                        .inner_margin(Margin::symmetric(10.0, 4.0))
                        .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(m.strings.t("tr.find_e53cb2")).size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.find_query));
                                ui.label(RichText::new(m.strings.t("editor.toolbar.replace_label")).size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.replace_query));
                                if ui.small_button(m.strings.t("editor.toolbar.replace_all")).clicked() && !m.find_query.is_empty() {
                                    m.undo_stack.push(tab.content.clone());
                                    m.redo_stack.clear();
                                    let count = tab.content.matches(&m.find_query).count();
                                    tab.content = tab.content.replace(&m.find_query, &m.replace_query);
                                    tab.sync_rope();
                                    if count > 0 {
                                        tab.dirty = true;
                                    }
                                    m.status_message = format!(
                                        "{} {}",
                                        count,
                                        m.strings.t("tr.matches_replaced_112566")
                                    );
                                }
                                if !m.find_query.is_empty() {
                                    let hits = tab.content.matches(&m.find_query).count();
                                    ui.label(
                                        RichText::new(format!(
                                            "({} {})",
                                            hits,
                                            m.strings.t("tr.matches_9c28d3")
                                        ))
                                        .size(11.0)
                                        .color(ACCENT_BLUE),
                                    );
                                }
                                if ui.small_button("×").clicked() {
                                    m.show_find_bar = false;
                                }
                            });
                        });
                }

                // 3. Web-Dateien Kontext-Leiste (Code | Split | Vorschau | Browser)
                // 4. Autovervollständigung mit Pfeiltasten & Tab-Übernahme
                let (ac_prefix, ac_items) = crate::autocomplete::suggest(&tab.content, fname);
                let mut ac_accept: Option<String> = None;
                if !ac_items.is_empty() && (!is_web || m.html_preview_mode != 2) {
                    if m.ac_selected >= ac_items.len() {
                        m.ac_selected = 0;
                    }
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                        ac_accept = ac_items.get(m.ac_selected).cloned();
                    }

                    let ac_pos = ui
                        .ctx()
                        .data(|d| d.get_temp::<egui::Pos2>(egui::Id::new("ac_cursor_pos")))
                        .unwrap_or_else(|| egui::pos2(ui.available_rect_before_wrap().left() + 60.0, ui.available_rect_before_wrap().top() + 40.0));
                    egui::Area::new(egui::Id::new("ac_floating_popup"))
                        .fixed_pos(ac_pos)
                        .order(egui::Order::Foreground)
                        .interactable(false)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(35, 39, 46))
                                .inner_margin(Margin::symmetric(10.0, 4.0))
                                .rounding(4.0)
                                .stroke(Stroke::new(1.0_f32, ACCENT_BLUE))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(m.strings.t("tr.right_f9bdae")).size(11.0).color(ACCENT_BLUE));
                                        for (i, item) in ac_items.iter().enumerate() {
                                            let selected = i == m.ac_selected;
                                            let bg = if selected { BG_BUTTON_BLUE } else { Color32::from_rgb(45, 48, 55) };
                                            let fg = if selected { Color32::WHITE } else { TEXT_BRIGHT };
                                            let resp = ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(" {} ", item)).size(11.5).color(fg).background_color(bg),
                                                )
                                                .sense(egui::Sense::click()),
                                            );
                                            if resp.clicked() {
                                                ac_accept = Some(item.clone());
                                            }
                                        }
                                    });
                                });
                        });
                }
                if let Some(chosen) = ac_accept {
                    m.undo_stack.push(tab.content.clone());
                    m.redo_stack.clear();
                    let suffix = chosen.strip_prefix(&ac_prefix).unwrap_or(&chosen).to_string();
                    if !suffix.is_empty() {
                        ui.ctx().input_mut(|i| {
                            i.events.push(egui::Event::Text(suffix));
                        });
                    }
                    let editor_id = egui::Id::new("main_code_editor");
                    ui.ctx().memory_mut(|mem| mem.request_focus(editor_id));
                    ui.ctx().request_repaint();
                }


                
}
