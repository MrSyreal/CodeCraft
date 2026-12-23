use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::model::CodeCraftModel;


pub(super) fn render_notifications_panel(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.notifications_open {
        return;
    }
    egui::Area::new(egui::Id::new("ide_notifications_panel"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-8.0, -28.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(crate::ui::theme::current(ctx).bg_chrome)
                .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(Margin::same(10.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 4.0),
                    blur: 14.0,
                    spread: 1.0,
                    color: Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_width(380.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(m.strings.tr("Notifications", "Benachrichtigungen"))
                                .strong()
                                .size(12.5)
                                .color(Color32::WHITE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("⌄").on_hover_text(m.strings.tr("Hide Notifications", "Benachrichtigungen ausblenden")).clicked() {
                                m.notifications_open = false;
                            }
                            let dnd_lbl = if m.notifications_dnd { "🔕" } else { "🔔" };
                            if ui.small_button(dnd_lbl).on_hover_text(m.strings.tr("Toggle Do Not Disturb", "Nicht stören umschalten")).clicked() {
                                m.notifications_dnd = !m.notifications_dnd;
                            }
                            if ui.small_button("🗑").on_hover_text(m.strings.tr("Clear All Notifications", "Alle Benachrichtigungen löschen")).clicked() {
                                m.notifications.clear();
                                m.status_message.clear();
                            }
                        });
                    });
                    ui.separator();
                    if m.notifications.is_empty() {
                        ui.label(
                            RichText::new(m.strings.tr("No new notifications.", "Keine neuen Benachrichtigungen."))
                                .color(crate::ui::theme::current(ui.ctx()).text_muted)
                                .size(11.5),
                        );
                    } else {
                        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                            let mut remove_idx: Option<usize> = None;
                            for (idx, (lvl, msg)) in m.notifications.iter().enumerate().rev() {
                                ui.horizontal(|ui| {
                                    let (ic, col) = match lvl.as_str() {
                                        "error" => ("⊗", Color32::from_rgb(244, 135, 113)),
                                        "warn" => ("⚠", Color32::from_rgb(204, 167, 0)),
                                        _ => ("ℹ", crate::ui::theme::current(ui.ctx()).accent),
                                    };
                                    ui.label(RichText::new(ic).color(col).size(12.0));
                                    ui.label(RichText::new(msg).color(crate::ui::theme::current(ui.ctx()).text_bright).size(11.5));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                                ui.separator();
                            }
                            if let Some(i) = remove_idx {
                                m.notifications.remove(i);
                            }
                        });
                    }
                });
        });
}

