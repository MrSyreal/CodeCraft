use eframe::egui::{self, Color32, RichText, Stroke};

#[allow(dead_code)]
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(150, 150, 150);

pub(super) fn matches_query(q: &str, keywords: &[&str]) -> bool {
    if q.is_empty() {
        return true;
    }
    keywords.iter().any(|k| k.to_lowercase().contains(q))
}

pub(super) fn setting_header(ui: &mut egui::Ui, title: &str, desc: &str) {
    ui.label(RichText::new(title).strong());
    ui.label(RichText::new(desc).color(crate::ui::theme::current(ui.ctx()).text_muted).size(12.0));
    ui.add_space(4.0);
}

pub(super) fn matches_setting(q: &str, setting_id: &str, keywords: &[&str]) -> bool {
    if q.is_empty() {
        return true;
    }
    if let Some(id_q) = q.strip_prefix("@id:") {
        let id_q = id_q.trim();
        return id_q.is_empty() || setting_id.to_lowercase().contains(id_q);
    }
    setting_id.to_lowercase().contains(q)
        || keywords.iter().any(|k| k.to_lowercase().contains(q))
}

/// Einstellungs-Karte mit ID-Badge, blauem Änderungs-Streifen und Einzel-Reset (`↺`).
#[allow(clippy::too_many_arguments)]
pub(super) fn setting_card(
    ui: &mut egui::Ui,
    setting_id: &str,
    title: &str,
    desc: &str,
    modified: bool,
    only_modified: bool,
    on_reset: &mut bool,
    add_controls: impl FnOnce(&mut egui::Ui),
) -> usize {
    if only_modified && !modified {
        return 0;
    }
    let pal = crate::ui::theme::current(ui.ctx());
    let resp = egui::Frame::none()
        .inner_margin(egui::Margin {
            left: 10.0,
            right: 6.0,
            top: 5.0,
            bottom: 7.0,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong());
                ui.label(RichText::new(setting_id).monospace().size(10.5).color(pal.text_muted));
                if modified {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("Reset")
                            .on_hover_text("Auf Standardwert zurücksetzen")
                            .clicked()
                        {
                            *on_reset = true;
                        }
                    });
                }
            });
            ui.label(RichText::new(desc).size(11.5).color(pal.text_muted));
            ui.add_space(4.0);
            add_controls(ui);
        });

    if modified {
        let r = resp.response.rect;
        ui.painter().line_segment(
            [egui::pos2(r.left() + 1.5, r.top() + 3.0), egui::pos2(r.left() + 1.5, r.bottom() - 3.0)],
            Stroke::new(2.5_f32, pal.accent),
        );
    } else {
        let _ = Color32::TRANSPARENT;
    }
    ui.add_space(4.0);
    1
}
