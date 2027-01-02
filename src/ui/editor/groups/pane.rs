use std::collections::HashMap;
use eframe::egui::{self, Color32};
use crate::model::CodeCraftModel;

pub(super) fn render_editor_pane(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    g_idx: usize,
    gw: f32,
    avail_h: f32,
    pending_focus_group: &mut Option<usize>,
) {
    let Some(&t_idx) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) else {
        return;
    };
    if m.tabs.get(t_idx).is_none() {
        return;
    }

    let g_fname = {
        let tab = &m.tabs[t_idx];
        tab.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| tab.title.clone())
    };
    let map_w = super::minimap::minimap_layout_width(ui, &m.tabs[t_idx].content);
    let editor_w = (ui.available_width() - map_w).max(120.0);
    let editor_h = ui.available_height();
    let pending_scroll_y = super::minimap::take_scroll_req(ui.ctx(), g_idx);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let scroll_out = ui
            .allocate_ui_with_layout(
                egui::vec2(editor_w, editor_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let mut sa = egui::ScrollArea::both()
                        .id_salt(("group_scroll", g_idx))
                        .auto_shrink([false, false]);
                    if let Some(sy) = pending_scroll_y {
                        sa = sa.vertical_scroll_offset(sy);
                    }
                    sa.show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            render_gutter(ui, m, g_idx, t_idx);
                            ui.add_space(4.0);
                            let te_output = show_code_text_edit(
                                ui,
                                &mut m.tabs[t_idx].content,
                                &g_fname,
                                m.word_wrap,
                                (g_idx, t_idx),
                                (gw, avail_h),
                            );
                            sync_cursor_and_selection(m, t_idx, &te_output);
                            let ac_lang = run_completions_and_actions(ui, m, t_idx, &te_output);
                            if te_output.response.has_focus() {
                                handle_focused_shortcuts(ui, m, t_idx, &ac_lang, &te_output);
                            }
                            drain_lsp_responses(ui, m, (g_idx, t_idx), &ac_lang, &te_output);
                            finalize_editor_response(
                                ui,
                                m,
                                (g_idx, t_idx),
                                &te_output,
                                pending_focus_group,
                            );
                        });
                    })
                },
            )
            .inner;

        if map_w > 0.0 {
            super::minimap::render_editor_minimap(
                ui,
                super::minimap::MinimapParams {
                    g_idx,
                    content: &m.tabs[t_idx].content,
                    filename: &g_fname,
                    active_line: m.editor_cursor_line.max(1),
                    scroll_offset_y: scroll_out.state.offset.y,
                    content_h: scroll_out.content_size.y,
                    viewport_h: scroll_out.inner_rect.height(),
                },
            );
        }
    });
}

fn parse_lsp_diag_lines(diagnostics: &[String]) -> HashMap<usize, String> {
    diagnostics
        .iter()
        .filter_map(|d| {
            let rest = d.strip_prefix("Zeile ").or_else(|| d.strip_prefix("Line "))?;
            let (num_s, msg) = rest.split_once(':')?;
            Some((num_s.trim().parse::<usize>().ok()?, msg.trim().to_string()))
        })
        .collect()
}

fn render_gutter(ui: &mut egui::Ui, m: &mut CodeCraftModel, g_idx: usize, t_idx: usize) {
    let tab = &m.tabs[t_idx];
    let line_count = tab.content.lines().count().max(1);
    let git_diffs = if crate::ui::settings::git_inline_hunks_enabled(ui.ctx()) {
        tab.path.as_ref().map(|p| crate::git::diff_lines(p)).unwrap_or_default()
    } else {
        Default::default()
    };
    if let (Some(tp), Some(ws)) = (tab.path.as_ref(), m.workspace_root.as_ref()) {
        m.lsp.start_for_file(tp, ws);
    }
    m.lsp.poll();
    let lsp_diag_lines = parse_lsp_diag_lines(&m.lsp.diagnostics);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let ln_mode = crate::ui::settings::editor_line_numbers_mode(ui.ctx());
        let cur_line = ui
            .ctx()
            .data(|d| d.get_temp::<usize>(egui::Id::new(("cc_active_line", g_idx))).unwrap_or(1))
            .max(1);
        let gutter_w = if ln_mode == 2 { 24.0 } else { 58.0 };
        let font = egui::FontId::monospace(13.5);
        let row_h = ui.fonts(|f| f.row_height(&font));
        let bright = crate::ui::theme::current(ui.ctx()).text_bright;

        for n in 1..=line_count {
            let (rect, gutter_resp) = ui.allocate_exact_size(egui::vec2(gutter_w, row_h), egui::Sense::click());
            if let Some(tp) = tab.path.as_ref() {
                let has_bp = m.debug.has_breakpoint(tp, n);
                if gutter_resp.clicked() {
                    m.debug.toggle_breakpoint(tp, n);
                }
                if has_bp {
                    ui.painter().circle_filled(egui::pos2(rect.left() + 8.0, rect.center().y), 4.5, Color32::from_rgb(229, 20, 0));
                } else if gutter_resp.hovered() {
                    ui.painter().circle_filled(egui::pos2(rect.left() + 8.0, rect.center().y), 4.0, Color32::from_rgba_unmultiplied(229, 20, 0, 90));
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
                    bright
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
}

fn show_code_text_edit(
    ui: &mut egui::Ui,
    content: &mut String,
    fname: &str,
    word_wrap: bool,
    (g_idx, t_idx): (usize, usize),
    (gw, avail_h): (f32, f32),
) -> egui::text_edit::TextEditOutput {
    let mut g_layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
        let mut job = crate::highlight::highlight_to_layout_job(string, fname, 13.5);
        job.wrap.max_width = if word_wrap { wrap_width } else { f32::INFINITY };
        ui.fonts(|f| f.layout_job(job))
    };
    egui::TextEdit::multiline(content)
        .id(egui::Id::new(("group_editor", g_idx, t_idx)))
        .desired_width((gw - 58.0).max(120.0))
        .min_size(egui::vec2((gw - 58.0).max(120.0), avail_h))
        .font(egui::FontId::monospace(13.5))
        .frame(false)
        .code_editor()
        .layouter(&mut g_layouter)
        .show(ui)
}

fn sync_cursor_and_selection(
    m: &mut CodeCraftModel,
    t_idx: usize,
    te_output: &egui::text_edit::TextEditOutput,
) {
    let Some(cr) = te_output.cursor_range else { return };
    let content = &m.tabs[t_idx].content;
    let (ln, col) = crate::completions::cursor_line_col(content, cr.primary.ccursor.index);
    m.editor_cursor_line = ln;
    m.editor_cursor_col = col;
    let c1 = cr.primary.ccursor.index;
    let c2 = cr.secondary.ccursor.index;
    if c1 != c2 {
        let (s, e) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
        m.editor_selected_text = content.chars().skip(s).take(e - s).collect();
    } else if te_output.response.has_focus() {
        m.editor_selected_text.clear();
    }
}

fn run_completions_and_actions(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    t_idx: usize,
    te_output: &egui::text_edit::TextEditOutput,
) -> String {
    let tab = &mut m.tabs[t_idx];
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
        te_output,
        &mut tab.content,
        &ac_lang,
        m.status_autocomplete,
        &mut m.autocomplete_selected,
        &mut m.autocomplete_dismissed_prefix,
        &lsp_items,
    ) {
        tab.dirty = true;
    }
    if crate::editor_actions::handle_editor_enhancements(ui.ctx(), te_output, &mut tab.content, &ac_lang) {
        tab.dirty = true;
    }
    let inline_diags = m.lsp.diagnostics_for_file(tab.path.as_deref());
    crate::editor_actions::render_inline_error_lens(ui, te_output, &inline_diags);
    ac_lang
}

fn handle_focused_shortcuts(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    t_idx: usize,
    ac_lang: &str,
    te_output: &egui::text_edit::TextEditOutput,
) {
    let tab = &m.tabs[t_idx];
    let ctx = ui.ctx();
    let ws = m.workspace_root.as_deref();
    let tp = tab.path.as_deref();
    let (ln, col) = (m.editor_cursor_line, m.editor_cursor_col);

    if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::K)) {
        m.lsp.request_hover(ctx, ac_lang, ws, tp, ln, col);
    } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        m.lsp.clear_hover(ac_lang);
    }
    if ctx.input(|i| !i.modifiers.shift && !i.modifiers.ctrl && i.key_pressed(egui::Key::F12)) {
        m.lsp.request_definition(ctx, ac_lang, ws, tp, ln, col);
    }
    if ctx.input(|i| i.modifiers.shift && i.key_pressed(egui::Key::F12)) {
        m.lsp.request_references(ctx, ac_lang, ws, tp, &tab.content, ln, col);
    }
    if ctx.input(|i| i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::F12)) {
        m.lsp.request_implementations(ctx, ac_lang, ws, tp, &tab.content, ln, col);
    }
    if ctx.input(|i| i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::K)) {
        let sel_range = te_output.cursor_range.map(|cr| cr.as_sorted_char_range());
        super::inline_edit::open_inline_edit(&mut m.inline_edit, t_idx, ac_lang, &tab.content, sel_range, ln);
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F2)) {
        if let Some(p) = tab.path.clone() {
            m.lsp_rename_input = super::lsp_popups::word_at_line_col(&tab.content, ln, col);
            m.lsp_rename_target = Some((ac_lang.to_string(), p, ln, col));
            m.show_lsp_rename = true;
        }
    }
    if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Period)) {
        m.lsp.request_code_actions(ctx, ac_lang, ws, tp, &tab.content, ln, col);
    }
    if ctx.input(|i| i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::F)) {
        m.lsp.request_formatting(ctx, ac_lang, ws, tp, &tab.content);
    }
    let htxt = m.lsp.current_hover(ac_lang);
    crate::editor_actions::render_hover_popup(ctx, te_output, htxt.as_deref());
}

fn drain_lsp_responses(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    (g_idx, t_idx): (usize, usize),
    ac_lang: &str,
    te_output: &egui::text_edit::TextEditOutput,
) {
    let tab = &mut m.tabs[t_idx];
    if let Some((def_path, def_ln, def_col)) = m.lsp.take_definition(ac_lang) {
        m.pending_jump = Some((def_path, def_ln, def_col));
    }
    if let Some((fmt_path, fmt_edits)) = m.lsp.take_formatting(ac_lang) {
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
    if let Some(rename_map) = m.lsp.take_rename(ac_lang) {
        m.pending_lsp_workspace_edit = Some(("LSP Rename".into(), rename_map));
        ui.ctx().request_repaint();
    }
    if let Some(notice) = m.lsp.take_recovery_notice() {
        m.status_message = notice;
    }
    if let Some(refs) = m.lsp.take_references(ac_lang).or_else(|| m.lsp.take_implementations(ac_lang)) {
        m.lsp_references = refs;
        m.show_bottom_panel = true;
        m.bottom_tab = crate::model::BottomTab::References;
    }
    if let Some(actions) = m.lsp.take_code_actions(ac_lang) {
        m.lsp_code_actions = actions;
        m.show_lsp_code_actions = true;
    }
    crate::ui::editor::lsp_features::handle_editor_lsp_features(
        ui.ctx(),
        &mut m.lsp,
        crate::ui::editor::lsp_features::LspFeatureInput {
            lang: ac_lang,
            workspace_root: m.workspace_root.as_deref(),
            file_path: tab.path.as_deref(),
            content: &tab.content,
            line_1based: m.editor_cursor_line,
            col_1based: m.editor_cursor_col,
            has_focus: te_output.response.has_focus(),
            editor_rect: te_output.response.rect,
            g_idx,
        },
    );
}

fn finalize_editor_response(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    (g_idx, t_idx): (usize, usize),
    te_output: &egui::text_edit::TextEditOutput,
    pending_focus_group: &mut Option<usize>,
) {
    let tab = &mut m.tabs[t_idx];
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
    let resp = &te_output.response;
    if resp.has_focus() || resp.clicked() {
        *pending_focus_group = Some(g_idx);
        m.active_tab = t_idx;
    }
    if resp.changed() {
        tab.sync_rope();
        if let Some(st) = egui::text_edit::TextEditState::load(ui.ctx(), egui::Id::new(("group_editor", g_idx, t_idx))) {
            if let Some(r) = st.cursor.char_range() {
                m.last_edit_location = Some((t_idx, r.primary.index));
            }
        }
    }
    let active_line = m.editor_cursor_line.max(1);
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("cc_active_line", g_idx)), active_line));
}
