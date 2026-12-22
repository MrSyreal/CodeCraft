use eframe::egui::{self, Color32, Margin, Stroke};


/// Rendert Inline Error Lens direkt rechts am Zeilenende im Code-Editor.
pub fn render_inline_error_lens(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    diags: &[(usize, u64, String)],
) {
    if diags.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(output.response.rect);
    let mut rendered_lines = std::collections::HashSet::new();

    for (line_1based, severity, msg) in diags {
        if *line_1based == 0 || !rendered_lines.insert(*line_1based) {
            continue;
        }
        let Some(row) = output.galley.rows.get(line_1based - 1) else {
            continue;
        };
        let (col, bg, icon) = match severity {
            1 => (
                Color32::from_rgb(244, 135, 113),
                Color32::from_rgba_unmultiplied(180, 40, 40, 38),
                "●",
            ),
            2 => (
                Color32::from_rgb(220, 185, 100),
                Color32::from_rgba_unmultiplied(180, 140, 30, 32),
                "▲",
            ),
            _ => (
                Color32::from_rgb(130, 185, 240),
                Color32::from_rgba_unmultiplied(40, 110, 180, 28),
                "ℹ",
            ),
        };
        let short_msg: String = msg.chars().take(78).collect();
        let text = format!(" {} {} ", icon, short_msg);
        let pos = output.galley_pos + egui::vec2(row.rect.right() + 18.0, row.rect.center().y);
        let font = egui::FontId::proportional(11.5);
        let galley = ui.fonts(|f| f.layout_no_wrap(text, font, col));
        let pill_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 4.0, row.rect.top() + output.galley_pos.y),
            egui::vec2(galley.size().x + 8.0, row.rect.height()),
        );
        painter.rect_filled(pill_rect, egui::Rounding::same(3.0), bg);
        painter.galley(egui::pos2(pos.x, pos.y - galley.size().y * 0.5), galley, col);
    }
}

/// Rendert das schwebende LSP-Hover-Tooltip (Auslöser: Alt+K am Cursor).
pub fn render_hover_popup(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    hover_text: Option<&str>,
) {
    let Some(text) = hover_text else {
        return;
    };
    if text.trim().is_empty() {
        return;
    }
    let Some(cr) = output.cursor_range else {
        return;
    };
    let cursor_rect = output.galley.pos_from_cursor(&cr.primary);
    let pos = output.galley_pos + egui::vec2(cursor_rect.left(), (cursor_rect.top() - 8.0).max(4.0));

    egui::Area::new(egui::Id::new("codecraft_lsp_hover_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(Color32::from_rgb(37, 37, 38))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(75, 75, 80)))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.set_max_width(480.0);
                    ui.label(
                        egui::RichText::new(text)
                            .monospace()
                            .size(11.5)
                            .color(Color32::from_rgb(220, 220, 220)),
                    );
                });
        });
}
