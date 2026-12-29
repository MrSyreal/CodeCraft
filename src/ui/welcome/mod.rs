use eframe::egui::{self, Color32};
use crate::model::CodeCraftModel;

#[allow(dead_code)]
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);

mod start_page;
mod walkthrough_cards;
mod walkthrough_pages;

pub fn render(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
    egui::ScrollArea::vertical()
        .id_salt("welcome_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| match m.welcome_page {
            1..=6 => walkthrough_pages::render_page(ui, m, ctx),
            _ => {
                let avail_w = ui.available_width();
                let content_w = (avail_w - 48.0).clamp(240.0, 840.0).min(avail_w);
                let side_pad = ((avail_w - content_w) * 0.5).max(8.0);
                ui.horizontal(|ui| {
                    ui.add_space(side_pad);
                    ui.allocate_ui_with_layout(
                        egui::vec2(content_w, ui.available_height()),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_min_width(content_w);
                            ui.set_max_width(content_w);
                            start_page::render_start(ui, m, ctx, content_w);
                            walkthrough_cards::render_cards(ui, m, content_w);
                        },
                    );
                });
            }
        });
}
