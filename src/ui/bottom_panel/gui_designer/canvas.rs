use crate::gui_designer::{parse_hex_color, GuiNode, GuiStyle, GuiWidgetKind};
use crate::model::CodeCraftModel;
use crate::variables::ProjectVars;
use eframe::egui::{self, Color32, RichText, Rounding, Sense, Stroke, Vec2};

pub(super) enum CanvasAction {
    AddWidget(u64, GuiWidgetKind),
    AddCard(u64),
    Duplicate(u64),
    Delete(u64),
    StartEdit(u64),
    StopEdit,
    DropOn(u64, u64),
}

pub(super) struct PreviewCtx<'a> {
    pub root_id: u64,
    pub workspace: Option<&'a std::path::Path>,
    pub vars: &'a ProjectVars,
    pub editing_id: Option<u64>,
    pub drag_source: Option<u64>,
    pub multi_selected: &'a [u64],
    pub theme: crate::ui::theme::ThemePalette,
    pub live_edit: bool,
    pub strings: &'a crate::i18n::Strings,
}

/// Rastergröße für Snap beim Größenziehen (px).
pub(super) const SNAP_GRID: f32 = 8.0;

/// Rundet `v` auf das Raster `step`. Bei `step <= 0` wird `v` unverändert zurückgegeben.
pub(super) fn snap_to_grid(v: f32, step: f32) -> f32 {
    if step <= 0.0 {
        return v;
    }
    (v / step).round() * step
}

/// Farbe aus Theme-Token (`theme:accent`) oder Hex/Variable.
/// Token werden vor der Variablen-Auflösung gegen die aktive Palette geprüft.
fn to_color(value: &str, vars: &ProjectVars, theme: &crate::ui::theme::ThemePalette) -> Option<Color32> {
    if let Some(name) = value.trim().strip_prefix("theme:") {
        return crate::ui::theme::palette_color(name, theme);
    }
    let resolved = vars.resolve_template(value);
    parse_hex_color(&resolved).map(|[r, g, b]| Color32::from_rgb(r, g, b))
}

fn styled_rt(text: &str, style: &GuiStyle, vars: &ProjectVars, theme: &crate::ui::theme::ThemePalette, default_size: Option<f32>) -> RichText {
    let mut rt = RichText::new(vars.resolve_template(text));
    if style.font_size > 0.5 {
        rt = rt.size(style.font_size);
    } else if let Some(sz) = default_size {
        rt = rt.size(sz);
    }
    if style.bold {
        rt = rt.strong();
    }
    if let Some(col) = to_color(&style.text_color, vars, theme) {
        rt = rt.color(col);
    }
    rt
}

fn attach_canvas_menu(resp: &egui::Response, node_id: u64, is_root: bool, strings: &crate::i18n::Strings, act: &mut Option<CanvasAction>) {
    resp.context_menu(|ui| {
        if !is_root && ui.button(strings.t("gui_designer.ui.edit_text_double_click")).clicked() {
            *act = Some(CanvasAction::StartEdit(node_id));
            ui.close_menu();
        }
        if ui.button(strings.t("gui_designer.ui.row")).clicked() {
            *act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::Horizontal));
            ui.close_menu();
        }
        if ui.button(strings.t("gui_designer.ui.column")).clicked() {
            *act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::Vertical));
            ui.close_menu();
        }
        if ui.button("+ Card").clicked() {
            *act = Some(CanvasAction::AddCard(node_id));
            ui.close_menu();
        }
        if ui.button("+ Button").clicked() {
            *act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::Button));
            ui.close_menu();
        }
        if ui.button(strings.t("gui_designer.ui.input")).clicked() {
            *act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::TextEdit));
            ui.close_menu();
        }
        if ui.button(strings.t("gui_designer.ui.table")).clicked() {
            *act = Some(CanvasAction::AddWidget(
                node_id,
                GuiWidgetKind::Table {
                    headers: vec!["Col 1".into(), "Col 2".into()],
                    rows: vec![vec!["A1".into(), "B1".into()]],
                },
            ));
            ui.close_menu();
        }
        if !is_root {
            ui.separator();
            if ui.button(strings.t("gui_designer.ui.duplicate")).clicked() {
                *act = Some(CanvasAction::Duplicate(node_id));
                ui.close_menu();
            }
            if ui.button(strings.t("gui_designer.ui.delete_del")).clicked() {
                *act = Some(CanvasAction::Delete(node_id));
                ui.close_menu();
            }
        }
    });
}

pub(super) fn render_format_bar(ui: &mut egui::Ui, m: &mut CodeCraftModel, strings: &crate::i18n::Strings) {
    let sel_id = m.gui_designer.selected_id;
    let is_root = sel_id == m.gui_designer.root.id;
    let mut dup_clicked = false;
    let mut del_clicked = false;

    if let Some(node) = m.gui_designer.root.find_mut(sel_id) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new(format!("[{} #{}]", node.kind.display_name(), node.id)).small().strong());
            if ui.selectable_label(node.style.bold, RichText::new("B").strong()).on_hover_text(strings.t("gui_designer.ui.bold")).clicked() {
                node.style.bold = !node.style.bold;
            }
            if ui.small_button("A-").on_hover_text(strings.t("gui_designer.ui.smaller_font")).clicked() {
                let cur = if node.style.font_size <= 0.5 { 14.0 } else { node.style.font_size };
                node.style.font_size = (cur - 2.0).max(8.0);
            }
            if ui.small_button("A+").on_hover_text(strings.t("gui_designer.ui.larger_font")).clicked() {
                let cur = if node.style.font_size <= 0.5 { 14.0 } else { node.style.font_size };
                node.style.font_size = (cur + 2.0).min(48.0);
            }

            if (node.style.width > 1.0 || node.style.height > 1.0)
                && ui.small_button("Auto-Size").on_hover_text(strings.t("gui_designer.ui.reset_manual_size")).clicked()
            {
                node.style.width = 0.0;
                node.style.height = 0.0;
            }
            if !is_root {
                ui.separator();
                if ui.small_button("Dup").on_hover_text(strings.t("gui_designer.ui.duplicate")).clicked() { dup_clicked = true; }
                if ui.small_button("X").on_hover_text(strings.t("gui_designer.ui.delete_del")).clicked() { del_clicked = true; }
            }
        });
        ui.separator();
    }

    if dup_clicked { m.gui_designer.duplicate_selected(); }
    else if del_clicked { m.gui_designer.delete_selected(); }
}

pub(super) fn render_preview_node(
    ui: &mut egui::Ui,
    node: &mut GuiNode,
    selected_id: &mut u64,
    drag_source: &mut Option<u64>,
    pctx: &PreviewCtx<'_>,
    canvas_act: &mut Option<CanvasAction>,
) {
    let is_selected = *selected_id == node.id || pctx.multi_selected.contains(&node.id);
    let is_root = node.id == pctx.root_id;
    let is_editing = pctx.live_edit && pctx.editing_id == Some(node.id);
    let pal = crate::ui::theme::current(ui.ctx());
    let accent = pal.accent;

    let mut frame = egui::Frame::default().rounding(Rounding::same(3.0));
    if let Some(bg) = to_color(&node.style.bg_color, pctx.vars, &pctx.theme) {
        frame = frame.fill(bg);
    }
    if is_selected {
        frame = frame.stroke(Stroke::new(1.5_f32, accent));
    } else if let Some(border) = to_color(&node.style.border_color, pctx.vars, &pctx.theme) {
        frame = frame.stroke(Stroke::new(1.0_f32, border));
    }

    frame = frame.inner_margin(egui::Margin::same(node.style.padding.clamp(0.0, 24.0)));
    let frame_resp = frame.show(ui, |ui| {
        if node.style.width > 20.0 { ui.set_min_width(node.style.width); ui.set_max_width(node.style.width); }
        if node.style.height > 16.0 { ui.set_min_height(node.style.height); }

        let node_id = node.id;
        if is_selected && !is_root {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let (grect, gresp) = ui.allocate_exact_size(Vec2::new(18.0, 14.0), Sense::drag());
                ui.painter().rect_filled(grect, Rounding::same(2.0), accent.linear_multiply(0.2));
                ui.painter().text(grect.center(), egui::Align2::CENTER_CENTER, "::", egui::FontId::monospace(10.0), accent);
                if gresp.hovered() || gresp.dragged() { ui.ctx().set_cursor_icon(egui::CursorIcon::Grab); }
                if gresp.drag_started() { *drag_source = Some(node_id); }
                ui.label(RichText::new(node.kind.display_name()).size(10.0).color(accent));
            });
        }

        match &mut node.kind {
            GuiWidgetKind::Vertical => {
                let resp = ui.vertical(|ui| {
                    for c in &mut node.children {
                        render_preview_node(ui, c, selected_id, drag_source, pctx, canvas_act);
                    }
                    if node.children.is_empty() && ui.small_button("+").on_hover_text(pctx.strings.t("gui_designer.ui.add_widget")).clicked() {
                        *canvas_act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::Button));
                    }
                });
                if resp.response.clicked() { *selected_id = node_id; }
                attach_canvas_menu(&resp.response, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Horizontal => {
                let resp = ui.horizontal_wrapped(|ui| {
                    for c in &mut node.children {
                        render_preview_node(ui, c, selected_id, drag_source, pctx, canvas_act);
                    }
                    if node.children.is_empty() && ui.small_button("+").on_hover_text(pctx.strings.t("gui_designer.ui.add_widget")).clicked() {
                        *canvas_act = Some(CanvasAction::AddWidget(node_id, GuiWidgetKind::Button));
                    }
                });
                if resp.response.clicked() { *selected_id = node_id; }
                attach_canvas_menu(&resp.response, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Heading => {
                let resp = if is_editing {
                    let r = ui.add(egui::TextEdit::singleline(&mut node.label).font(egui::TextStyle::Heading));
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)) { *canvas_act = Some(CanvasAction::StopEdit); }
                    r
                } else {
                    ui.add(egui::Label::new(styled_rt(&node.label, &node.style, pctx.vars, &pctx.theme, Some(17.0)).strong()).sense(Sense::click()))
                };
                if resp.clicked() { *selected_id = node_id; }
                if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Label => {
                let resp = if is_editing {
                    let r = ui.text_edit_singleline(&mut node.label);
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)) { *canvas_act = Some(CanvasAction::StopEdit); }
                    r
                } else {
                    ui.add(egui::Label::new(styled_rt(&node.label, &node.style, pctx.vars, &pctx.theme, None)).sense(Sense::click()))
                };
                if resp.clicked() { *selected_id = node_id; }
                if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Button => {
                let resp = if is_editing {
                    let r = ui.text_edit_singleline(&mut node.label);
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Escape)) { *canvas_act = Some(CanvasAction::StopEdit); }
                    r
                } else {
                    ui.button(styled_rt(&node.label, &node.style, pctx.vars, &pctx.theme, None))
                };
                if resp.clicked() { *selected_id = node_id; }
                if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::TextEdit => {
                let resp = ui.add(egui::TextEdit::singleline(&mut node.label).desired_width(160.0).hint_text("Text..."));
                if resp.gained_focus() || resp.clicked() { *selected_id = node_id; }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Checkbox => {
                let mut checked = node.style.bold;
                let resp = ui.checkbox(&mut checked, styled_rt(&node.label, &node.style, pctx.vars, &pctx.theme, None));
                if resp.clicked() { *selected_id = node_id; if pctx.live_edit { node.style.bold = checked; } }
                if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Slider { min, max, value } => {
                let resp = ui.add(egui::Slider::new(value, *min..=*max).text(pctx.vars.resolve_template(&node.label)));
                if resp.drag_started() || resp.clicked() { *selected_id = node_id; }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
            GuiWidgetKind::Table { headers, rows } => {
                if node.style.col_widths.len() < headers.len() { node.style.col_widths.resize(headers.len(), 110.0); }
                egui::Grid::new(format!("gui_prev_tbl_{node_id}")).striped(true).show(ui, |ui| {
                    for (ci, h) in headers.iter_mut().enumerate() {
                        let w = node.style.col_widths[ci].clamp(48.0, 420.0);
                        ui.horizontal(|ui| {
                            let resp = if is_editing {
                                ui.add(egui::TextEdit::singleline(h).desired_width(w))
                            } else {
                                ui.add_sized(Vec2::new(w, 18.0), egui::Label::new(RichText::new(pctx.vars.resolve_template(h)).strong()).sense(Sense::click()))
                            };
                            if resp.clicked() { *selected_id = node_id; }
                            if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                            let (hrect, hresp) = ui.allocate_exact_size(Vec2::new(6.0, 18.0), Sense::drag());
                            if hresp.hovered() || hresp.dragged() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                ui.painter().line_segment([hrect.center_top(), hrect.center_bottom()], Stroke::new(2.0_f32, accent));
                            }
                            if hresp.dragged() {
                                node.style.col_widths[ci] = (node.style.col_widths[ci] + hresp.drag_delta().x).clamp(48.0, 420.0);
                            }
                        });
                    }
                    ui.end_row();
                    for r in rows.iter_mut() {
                        for (ci, cell) in r.iter_mut().enumerate() {
                            let w = node.style.col_widths.get(ci).copied().unwrap_or(110.0).clamp(48.0, 420.0);
                            let resp = if is_editing {
                                ui.add(egui::TextEdit::singleline(cell).desired_width(w))
                            } else {
                                ui.add_sized(Vec2::new(w, 18.0), egui::Label::new(pctx.vars.resolve_template(cell)).sense(Sense::click()))
                            };
                            if resp.clicked() { *selected_id = node_id; }
                            if resp.double_clicked() { *selected_id = node_id; *canvas_act = Some(CanvasAction::StartEdit(node_id)); }
                        }
                        ui.end_row();
                    }
                });
            }
            GuiWidgetKind::Separator => { ui.separator(); }
            GuiWidgetKind::Image { src } => {
                let resp = super::media::render_image_widget(ui, src, pctx.workspace, pctx.strings);
                if resp.clicked() { *selected_id = node_id; }
                attach_canvas_menu(&resp, node_id, is_root, pctx.strings, canvas_act);
            }
        }
    });

    let rect = frame_resp.response.rect;
    // Drop-Ziel-Vorschau beim Drag & Drop
    if let Some(src_id) = pctx.drag_source {
        if src_id != node.id && ui.rect_contains_pointer(rect) {
            ui.painter().line_segment([rect.left_top(), rect.right_top()], Stroke::new(2.5_f32, pal.accent));
            if ui.input(|i| i.pointer.any_released()) {
                *canvas_act = Some(CanvasAction::DropOn(src_id, node.id));
            }
        }
    }

    // Maus-Resize-Handle rechts unten am selektierten Element
    if is_selected && !is_root {
        let hrect = egui::Rect::from_min_size(rect.max - Vec2::splat(9.0), Vec2::splat(9.0));
        let hresp = ui.interact(hrect, ui.id().with(("gui_res", node.id)), Sense::drag());
        ui.painter().rect_filled(hrect, Rounding::same(2.0), accent);
        if hresp.hovered() || hresp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
        }
        if hresp.dragged() {
            let base_w = if node.style.width > 20.0 { node.style.width } else { rect.width() };
            let base_h = if node.style.height > 16.0 { node.style.height } else { rect.height() };
            // Shift hebt den Raster-Snap temporär auf
            let snap = if ui.input(|i| i.modifiers.shift) { 0.0 } else { SNAP_GRID };
            node.style.width = snap_to_grid(base_w + hresp.drag_delta().x, snap).clamp(40.0, 900.0);
            node.style.height = snap_to_grid(base_h + hresp.drag_delta().y, snap).clamp(24.0, 600.0);
        }
    }
}

#[cfg(test)]
mod snap_tests {
    use super::snap_to_grid;

    #[test]
    fn snaps_to_nearest_grid_step() {
        assert_eq!(snap_to_grid(13.0, 8.0), 16.0);
        assert_eq!(snap_to_grid(11.0, 8.0), 8.0);
        assert_eq!(snap_to_grid(-3.0, 8.0), 0.0);
    }

    #[test]
    fn zero_step_keeps_value() {
        assert_eq!(snap_to_grid(13.7, 0.0), 13.7);
    }
}
