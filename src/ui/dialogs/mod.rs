use eframe::egui::{self, Color32};
use crate::model::CodeCraftModel;


mod about;
mod api_providers;
mod clone;
mod docs;
mod extensions;
mod goto_line;
mod palette;
mod ports;
mod unsaved;

pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    goto_line::render_goto_top(ctx, m);
    api_providers::render(ctx, m);
    ports::render(ctx, m);
    docs::render(ctx, m);
    extensions::render(ctx, m);
    clone::render(ctx, m);
    palette::render(ctx, m);
    about::render(ctx, m);
    unsaved::render(ctx, m);
    goto_line::render(ctx, m);
}
