use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::model::CodeCraftModel;

const BG_STATUS: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::TopBottomPanel::bottom("status_bar")
        .exact_height(22.0)
        .frame(egui::Frame::none().fill(BG_STATUS).inner_margin(Margin::symmetric(10.0, 2.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("><").color(TEXT_BRIGHT).size(11.5));
                ui.add_space(8.0);
                if !m.git.branch.is_empty() {
                    ui.label(RichText::new(format!("⎇ {}", m.git.branch)).color(ACCENT_BLUE).size(11.5));
                    ui.add_space(10.0);
                }
                ui.label(RichText::new(&m.status_message).color(TEXT_BRIGHT).size(11.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cfg = m.agents_config.for_role(&m.active_role);
                    ui.label(RichText::new(format!("{} · {}", m.active_role.label(), cfg.model)).color(ACCENT_BLUE).size(11.0));
                });
            });
        });
}
