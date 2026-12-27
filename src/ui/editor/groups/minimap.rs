use eframe::egui;

pub(super) fn render_editor_minimap(ui: &mut egui::Ui, content: &str, active_line: usize) {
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
