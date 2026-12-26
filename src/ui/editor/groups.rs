use eframe::egui::{self, Color32, Margin, RichText};
use crate::model::CodeCraftModel;

use super::*;

#[allow(unused_variables)]
pub(super) fn render_groups(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, active_idx: usize, fname: &str) {
    super::lsp_popups::render_lsp_overlays(ctx, m);
    super::inline_edit::render_inline_edit_overlay(ctx, m);
    #[allow(unused_mut, unused_variables)]
    let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
        let mut job = crate::highlight::highlight_to_layout_job(string, fname, 13.5);
        job.wrap.max_width = if crate::ui::settings::editor_word_wrap(ui.ctx()) { wrap_width } else { f32::INFINITY };
        ui.fonts(|f| f.layout_job(job))
    };
let _split_tab_titles: Vec<(usize, String)> = m
                .tabs
                .iter()
                .enumerate()
                .map(|(i, t)| (i, t.title.clone()))
                .collect();
            if let Some(req_left) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("split_req_left_tab"))) {
                if req_left < m.tabs.len() {
                    m.active_tab = req_left;
                }
            }
                                m.ensure_groups();

                                // Neu geöffnete Datei ggf. in die aktive Gruppe aufnehmen
                                if !m.tabs.is_empty() {
                                    let active_t = m.active_tab.min(m.tabs.len() - 1);
                                    let in_any = m.groups.iter().any(|g| g.tabs.contains(&active_t));
                                    if !in_any {
                                        let g = &mut m.groups[m.active_group];
                                        g.tabs.push(active_t);
                                        g.active_tab = g.tabs.len() - 1;
                                    }
                                }

                                let num_groups = m.groups.len();
                                let sep_w = 6.0_f32;
                                let total_w = ui.available_width();
                                let avail_h = ui.available_height().max(200.0);
                                let usable_w = (total_w - sep_w * (num_groups.saturating_sub(1) as f32)).max(150.0);
                                let sum_ratios: f32 = m.groups.iter().map(|g| g.width_ratio.max(0.1)).sum();

                                let mut pending_split: Option<usize> = None;
                                let mut pending_close_tab: Option<(usize, usize)> = None;
                                let mut pending_close_group: Option<usize> = None;
                                let mut pending_focus_group: Option<usize> = None;
                                let mut ratio_deltas: Vec<(usize, f32)> = Vec::new();

                                ui.horizontal_top(|ui| {
                                    for g_idx in 0..num_groups {
                                        let gw = (usable_w * (m.groups[g_idx].width_ratio.max(0.1) / sum_ratios)).max(120.0);
                                        let is_active_group = g_idx == m.active_group;

                                        ui.allocate_ui_with_layout(
                                            egui::vec2(gw, avail_h),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                super::group_tabs::render_group_tab_bar(
                                                    ui,
                                                    ctx,
                                                    m,
                                                    g_idx,
                                                    num_groups,
                                                    is_active_group,
                                                    active_idx,
                                                    fname,
                                                    &mut pending_split,
                                                    &mut pending_close_tab,
                                                    &mut pending_close_group,
                                                    &mut pending_focus_group,
                                                );

                                                // --- Schmale Breadcrumb-Zeile (wie gewohnt) ---
                                                if crate::ui::settings::workbench_show_breadcrumbs(ui.ctx())
                                                    && m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab).is_some()
                                                {
                                                    let b_idx = m.groups[g_idx].tabs[m.groups[g_idx].active_tab];
                                                    if let Some(b_path) = m.tabs.get(b_idx).and_then(|t| t.path.as_ref()) {
                                                        let rel = m.workspace_root.as_ref()
                                                            .and_then(|root| b_path.strip_prefix(root).ok())
                                                            .unwrap_or(b_path);
                                                        let crumbs = rel.to_string_lossy().replace('/', "  ›  ");
                                                        egui::Frame::none()
                                                            .fill(BG_EDITOR)
                                                            .inner_margin(Margin::symmetric(12.0, 2.5))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(crumbs).size(11.0).color(TEXT_MUTED));
                                                            });
                                                    }
                                                }
                                                // --- Editor-Inhalt dieser Gruppe (Gutter + TextEdit) ---
                                                if m.groups[g_idx].tabs.is_empty() && !(g_idx == 0 && m.show_welcome_tab) {
                                                    ui.vertical_centered(|ui| {
                                                        ui.add_space(avail_h * 0.28);
                                                        ui.label(
                                                            RichText::new("</>")
                                                                .size(72.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(55, 62, 74)),
                                                        );
                                                        ui.add_space(8.0);
                                                        ui.label(
                                                            RichText::new("CodeCraft")
                                                                .size(22.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(90, 98, 112)),
                                                        );
                                                        ui.add_space(18.0);
                                                        ui.label(RichText::new("Neue Datei         Strg + N").monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new("Alle Befehle       Strg + Umschalt + P").monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new("Chat öffnen        Strg + Alt + I").monospace().size(12.5).color(TEXT_MUTED));
                                                    });
                                                }
                                                if let Some(&t_idx) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                    if let Some(tab) = m.tabs.get_mut(t_idx) {
                                                        let g_fname = tab
                                                            .path
                                                            .as_ref()
                                                            .and_then(|p| p.file_name())
                                                            .map(|n| n.to_string_lossy().to_string())
                                                            .unwrap_or_else(|| tab.title.clone());
                                                        let g_word_wrap = m.word_wrap;
                                                        let mut g_layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                                            let mut job = crate::highlight::highlight_to_layout_job(string, &g_fname, 13.5);
                                                            job.wrap.max_width = if g_word_wrap { wrap_width } else { f32::INFINITY };
                                                            ui.fonts(|f| f.layout_job(job))
                                                        };

                                                        egui::ScrollArea::both()
                                                            .id_salt(("group_scroll", g_idx))
                                                            .auto_shrink([false, false])
                                                            .show(ui, |ui| {
                                                                ui.horizontal_top(|ui| {
                                                                    let line_count = tab.content.lines().count().max(1);
                                                                    let git_diffs = tab.path.as_ref().map(|p| crate::git::diff_lines(p)).unwrap_or_default();
                                                                    if let (Some(tp), Some(ws)) = (tab.path.as_ref(), m.workspace_root.as_ref()) {
                                                                        m.lsp.start_for_file(tp, ws);
                                                                    }
                                                                    m.lsp.poll();
                                                                    let lsp_diag_lines: std::collections::HashMap<usize, String> = m.lsp.diagnostics
                                                                        .iter()
                                                                        .filter_map(|d| {
                                                                            let rest = d.strip_prefix("Zeile ").or_else(|| d.strip_prefix("Line "))?;
                                                                            let (num_s, msg) = rest.split_once(':')?;
                                                                            Some((num_s.trim().parse::<usize>().ok()?, msg.trim().to_string()))
                                                                        })
                                                                        .collect();
                                                                    ui.vertical(|ui| {
                                                                        ui.spacing_mut().item_spacing.y = 0.0;
                                                                        let ln_mode = crate::ui::settings::editor_line_numbers_mode(ui.ctx());
                                                                        let cur_line = ui.ctx().data(|d| d.get_temp::<usize>(egui::Id::new(("cc_active_line", g_idx))).unwrap_or(1)).max(1);
                                                                        let gutter_w = if ln_mode == 2 { 24.0 } else { 58.0 };
                                                                        let font = egui::FontId::monospace(13.5);
                                                                        let row_h = ui.fonts(|f| f.row_height(&font));
                                                                        for n in 1..=line_count {
                                                                            let (rect, gutter_resp) = ui.allocate_exact_size(
                                                                                egui::vec2(gutter_w, row_h),
                                                                                egui::Sense::click(),
                                                                            );
                                                                            if let Some(tp) = tab.path.as_ref() {
                                                                                let has_bp = m.debug.has_breakpoint(tp, n);
                                                                                if gutter_resp.clicked() {
                                                                                    m.debug.toggle_breakpoint(tp, n);
                                                                                }
                                                                                if has_bp {
                                                                                    ui.painter().circle_filled(
                                                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                                                        4.5,
                                                                                        Color32::from_rgb(229, 20, 0),
                                                                                    );
                                                                                } else if gutter_resp.hovered() {
                                                                                    ui.painter().circle_filled(
                                                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                                                        4.0,
                                                                                        Color32::from_rgba_unmultiplied(229, 20, 0, 90),
                                                                                    );
                                                                                }
                                                                            }
                                                                            if let Some(diag_msg) = lsp_diag_lines.get(&n) {
                                                                                let err_bar = egui::Rect::from_min_max(
                                                                                    egui::pos2(rect.left() + 15.0, rect.top() + 2.0),
                                                                                    egui::pos2(rect.left() + 17.5, rect.bottom() - 2.0),
                                                                                );
                                                                                ui.painter().rect_filled(err_bar, 0.0, Color32::from_rgb(248, 81, 73));
                                                                                gutter_resp.on_hover_text(diag_msg);
                                                                            }
                                                                            if let Some(kind) = git_diffs.get(&n) {
                                                                                let bar_color = match kind {
                                                                                    '+' => Color32::from_rgb(46, 160, 67),
                                                                                    '-' => Color32::from_rgb(248, 81, 73),
                                                                                    _ => Color32::from_rgb(0, 122, 204),
                                                                                };
                                                                                let bar = egui::Rect::from_min_max(
                                                                                    egui::pos2(rect.right() - 3.5, rect.top() + 1.0),
                                                                                    egui::pos2(rect.right() - 0.5, rect.bottom() - 1.0),
                                                                                );
                                                                                ui.painter().rect_filled(bar, 0.0, bar_color);
                                                                            }
                                                                            if ln_mode != 2 {
                                                                                let ln_txt = if ln_mode == 1 && n != cur_line {
                                                                                    format!("{}", n.abs_diff(cur_line))
                                                                                } else {
                                                                                    format!("{}", n)
                                                                                };
                                                                                let ln_col = if ln_mode == 1 && n == cur_line {
                                                                                    crate::ui::theme::current(ui.ctx()).text_bright
                                                                                } else {
                                                                                    Color32::from_rgb(110, 118, 129)
                                                                                };
                                                                                ui.painter().text(
                                                                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                                                                    egui::Align2::RIGHT_CENTER,
                                                                                    ln_txt,
                                                                                    font.clone(),
                                                                                    ln_col,
                                                                                );
                                                                            }
                                                                        }
                                                                    });
                                                                    ui.add_space(4.0);
                                                                    let te_output = egui::TextEdit::multiline(&mut tab.content)
                                                                        .id(egui::Id::new(("group_editor", g_idx, t_idx)))
                                                                        .desired_width((gw - 58.0).max(120.0))
                                                                        .min_size(egui::vec2((gw - 58.0).max(120.0), avail_h))
                                                                        .font(egui::FontId::monospace(13.5))
                                                                        .frame(false)
                                                                        .code_editor()
                                                                        .layouter(&mut g_layouter)
                                                                        .show(ui);
                                                                    if let Some(cr) = te_output.cursor_range {
                                                                        let (ln, col) = crate::completions::cursor_line_col(&tab.content, cr.primary.ccursor.index);
                                                                        m.editor_cursor_line = ln;
                                                                        m.editor_cursor_col = col;
                                                                        let c1 = cr.primary.ccursor.index;
                                                                        let c2 = cr.secondary.ccursor.index;
                                                                        if c1 != c2 {
                                                                            let (s, e) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
                                                                            m.editor_selected_text = tab.content.chars().skip(s).take(e - s).collect();
                                                                        } else if te_output.response.has_focus() {
                                                                            m.editor_selected_text.clear();
                                                                        }
                                                                    }
                                                                    let ac_lang = crate::completions::detect_language(
                                                                        m.status_language_override.as_deref(),
                                                                        tab.path.as_deref(),
                                                                        &tab.title,
                                                                    );
                                                                    let lsp_items = if m.status_autocomplete && te_output.response.has_focus() {
                                                                        m.lsp.sync_and_complete(
                                                                            ui.ctx(),
                                                                            &ac_lang,
                                                                            m.workspace_root.as_deref(),
                                                                            tab.path.as_deref(),
                                                                            &tab.content,
                                                                            m.editor_cursor_line,
                                                                            m.editor_cursor_col,
                                                                            true,
                                                                        )
                                                                    } else {
                                                                        Vec::new()
                                                                    };
                                                                    if crate::completions::render_autocomplete(
                                                                        ui.ctx(),
                                                                        &te_output,
                                                                        &mut tab.content,
                                                                        &ac_lang,
                                                                        m.status_autocomplete,
                                                                        &mut m.autocomplete_selected,
                                                                        &mut m.autocomplete_dismissed_prefix,
                                                                        &lsp_items,
                                                                    ) {
                                                                                                                                                tab.dirty = true;
                                                                    }
                                                                    if crate::editor_actions::handle_editor_enhancements(
                                                                        ui.ctx(),
                                                                        &te_output,
                                                                        &mut tab.content,
                                                                        &ac_lang,
                                                                    ) {
                                                                        
                                                                        tab.dirty = true;
                                                                    }
                                                                    let inline_diags = m.lsp.diagnostics_for_file(tab.path.as_deref());
                                                                    crate::editor_actions::render_inline_error_lens(ui, &te_output, &inline_diags);
                                                                    if te_output.response.has_focus() {
                                                                        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::K)) {
                                                                            m.lsp.request_hover(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        } else if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                                                                            m.lsp.clear_hover(&ac_lang);
                                                                        }
                                                                        if ui.ctx().input(|i| !i.modifiers.shift && i.key_pressed(egui::Key::F12)) {
                                                                            m.lsp.request_definition(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        }
                                                                        if ui.ctx().input(|i| i.modifiers.shift && i.key_pressed(egui::Key::F12)) {
                                                                            m.lsp.request_references(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                &tab.content,
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        }
                                                                        if ui.ctx().input(|i| i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::K)) {
                                                                            let sel_range = te_output.cursor_range.map(|cr| cr.as_sorted_char_range());
                                                                            super::inline_edit::open_inline_edit(
                                                                                &mut m.inline_edit,
                                                                                t_idx,
                                                                                &ac_lang,
                                                                                &tab.content,
                                                                                sel_range,
                                                                                m.editor_cursor_line,
                                                                            );
                                                                        }
                                                                        if ui.ctx().input(|i| i.key_pressed(egui::Key::F2)) {
                                                                            if let Some(p) = tab.path.clone() {
                                                                                m.lsp_rename_input = super::lsp_popups::word_at_line_col(
                                                                                    &tab.content,
                                                                                    m.editor_cursor_line,
                                                                                    m.editor_cursor_col,
                                                                                );
                                                                                m.lsp_rename_target = Some((
                                                                                    ac_lang.clone(),
                                                                                    p,
                                                                                    m.editor_cursor_line,
                                                                                    m.editor_cursor_col,
                                                                                ));
                                                                                m.show_lsp_rename = true;
                                                                            }
                                                                        }
                                                                        if ui.ctx().input(|i| i.modifiers.command && i.key_pressed(egui::Key::Period)) {
                                                                            m.lsp.request_code_actions(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                &tab.content,
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        }
                                                                        if ui.ctx().input(|i| i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::F)) {
                                                                            m.lsp.request_formatting(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                &tab.content,
                                                                            );
                                                                        }
                                                                        let htxt = m.lsp.current_hover(&ac_lang);
                                                                        crate::editor_actions::render_hover_popup(ui.ctx(), &te_output, htxt.as_deref());
                                                                    }
                                                                    if let Some((def_path, def_ln, def_col)) = m.lsp.take_definition(&ac_lang) {
                                                                        m.pending_jump = Some((def_path, def_ln, def_col));
                                                                    }
                                                                    if let Some((fmt_path, fmt_edits)) = m.lsp.take_formatting(&ac_lang) {
                                                                        if tab.path.as_ref() == Some(&fmt_path) {
                                                                            let formatted = crate::lsp::apply_text_edits(&tab.content, &fmt_edits);
                                                                            if formatted != tab.content {
                                                                                tab.content = formatted;
                                                                                tab.sync_rope();
                                                                                let _ = tab.save();
                                                                                m.status_message = format!("Formatiert: {}", tab.title);
                                                                            }
                                                                        }
                                                                    }
                                                                    if let Some(rename_map) = m.lsp.take_rename(&ac_lang) {
                                                                        m.pending_lsp_workspace_edit = Some(("LSP Rename".into(), rename_map));
                                                                        ui.ctx().request_repaint();
                                                                    }
                                                                    if let Some(refs) = m.lsp.take_references(&ac_lang) {
                                                                        m.lsp_references = refs;
                                                                        m.show_lsp_references = true;
                                                                    }
                                                                    if let Some(actions) = m.lsp.take_code_actions(&ac_lang) {
                                                                        m.lsp_code_actions = actions;
                                                                        m.show_lsp_code_actions = true;
                                                                    }
                                                                    if let Some((ref jp, jln, jcol)) = m.pending_jump.clone() {
                                                                        if tab.path.as_ref() == Some(jp) {
                                                                            let cidx = crate::workspace_tools::line_col_to_char_idx(&tab.content, jln, jcol);
                                                                            let mut st = te_output.state.clone();
                                                                            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cidx))));
                                                                            st.store(ui.ctx(), te_output.response.id);
                                                                            ui.ctx().memory_mut(|mem| mem.request_focus(te_output.response.id));
                                                                            m.editor_cursor_line = jln;
                                                                            m.editor_cursor_col = jcol;
                                                                            m.pending_jump = None;
                                                                        }
                                                                    }
                                                                    let resp = te_output.response;
                                                                    if resp.has_focus() || resp.clicked() {
                                                                        pending_focus_group = Some(g_idx);
                                                                        m.active_tab = t_idx;
                                                                    }
                                                                    if resp.changed() {
                                                                        tab.sync_rope();
                                                              let active_line = tab.content.lines().count().min(1);
                                                              ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("cc_active_line", g_idx)), active_line.max(1)));
                                                              if crate::ui::settings::editor_minimap_enabled(ui.ctx()) {
                                                                  render_editor_minimap(ui, &tab.content, active_line);
                                                              }
                                                                        if let Some(st) = egui::text_edit::TextEditState::load(
                                                                            ui.ctx(),
                                                                            egui::Id::new(("group_editor", g_idx, t_idx)),
                                                                        ) {
                                                                            if let Some(r) = st.cursor.char_range() {
                                                                                m.last_edit_location = Some((t_idx, r.primary.index));
                                                                            }
                                                                        }
                                                                    }
                                                                });
                                                            });
                                                    }
                                                }
                                            },
                                        );

                                        // Ziehbare Trennlinie zwischen Gruppe g_idx und g_idx + 1
                                        if g_idx + 1 < num_groups {
                                            let (sep_rect, sep_resp) = ui.allocate_exact_size(
                                                egui::vec2(sep_w, avail_h),
                                                egui::Sense::drag(),
                                            );
                                            let sep_color = if sep_resp.hovered() || sep_resp.dragged() {
                                                ACCENT_BLUE
                                            } else {
                                                Color32::from_rgb(60, 64, 72)
                                            };
                                            ui.painter().rect_filled(
                                                egui::Rect::from_center_size(sep_rect.center(), egui::vec2(2.0, avail_h)),
                                                0.0,
                                                sep_color,
                                            );
                                            if sep_resp.hovered() || sep_resp.dragged() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                            }
                                            if sep_resp.dragged() {
                                                ratio_deltas.push((g_idx, sep_resp.drag_delta().x));
                                            }
                                        }
                                    }
                                });

                                if let Some(g_idx) = pending_focus_group {
                                    m.active_group = g_idx;
                                }
                                for (g_idx, dx) in ratio_deltas {
                                    let dr = (dx / usable_w) * sum_ratios;
                                    if g_idx + 1 < m.groups.len() {
                                        let a = (m.groups[g_idx].width_ratio + dr).max(0.15);
                                        let b = (m.groups[g_idx + 1].width_ratio - dr).max(0.15);
                                        m.groups[g_idx].width_ratio = a;
                                        m.groups[g_idx + 1].width_ratio = b;
                                    }
                                }
                                if let Some(g_idx) = pending_split {
                                    m.split_group_right(g_idx);
                                }
                                if let Some((g_idx, pos)) = pending_close_tab {
                                    m.close_tab_in_group(g_idx, pos);
                                }
                                if let Some(g_idx) = pending_close_group {
                                    if m.groups.len() > 1 {
                                        m.groups.remove(g_idx);
                                        m.ensure_groups();
                                    }
                                }
                            
}

fn render_editor_minimap(ui: &mut egui::Ui, content: &str, active_line: usize) {
    if !crate::ui::settings::editor_minimap_enabled(ui.ctx()) {
        return;
    }
    let avail = ui.available_size();
    if avail.x < 460.0 || avail.y < 80.0 {
        return;
    }
    let map_w = crate::ui::settings::editor_minimap_width(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(map_w, avail.y), egui::Sense::click_and_drag());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let pal = crate::ui::theme::current(ui.ctx());
    let p = ui.painter();
    p.rect_filled(rect, egui::Rounding::ZERO, crate::ui::theme::blend(pal.bg_chrome, pal.bg_editor, 0.4));
    p.vline(rect.left(), rect.y_range(), egui::Stroke::new(1.0_f32, pal.border));

    let total_lines = content.lines().count().max(1);
    let step = (total_lines / 220).max(1);
    let bar_h = (rect.height() / (total_lines.min(220) as f32)).clamp(1.2, 3.0);
    for (idx, line) in content.lines().enumerate().step_by(step).take(220) {
        let y = rect.top() + (idx as f32 / total_lines as f32) * (rect.height() - bar_h);
        let len_ratio = (line.trim().len() as f32 / 90.0).clamp(0.08, 0.88);
        if !line.trim().is_empty() {
            let r = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 6.0, y),
                egui::vec2((map_w - 14.0) * len_ratio, bar_h.max(1.0)),
            );
            p.rect_filled(r, egui::Rounding::same(0.5), pal.text_muted.linear_multiply(0.35));
        }
    }
    let cur_y = rect.top() + (active_line.min(total_lines) as f32 / total_lines as f32) * rect.height();
    let thumb_h = (rect.height() * 0.14).clamp(24.0, rect.height() * 0.5);
    let thumb = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 1.0, (cur_y - thumb_h * 0.5).clamp(rect.top(), rect.bottom() - thumb_h)),
        egui::vec2(map_w - 2.0, thumb_h),
    );
    p.rect_filled(thumb, egui::Rounding::same(2.0), pal.accent.linear_multiply(0.22));
    let _ = resp;
}
