use eframe::egui::{self, Color32};
use crate::model::CodeCraftModel;

pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


mod start_page;
mod walkthrough_cards;
mod walkthrough_pages;

pub fn render(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
    egui::ScrollArea::vertical().id_salt("welcome_scroll").show(ui, |ui| {
        match m.welcome_page {
            1..=6 => walkthrough_pages::render_page(ui, m, ctx),
            _ => {
                start_page::render_start(ui, m, ctx);
                walkthrough_cards::render_cards(ui, m);
            }
        }
    });
}
