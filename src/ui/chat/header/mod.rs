mod selectors;
mod toolbar;

use eframe::egui;
use crate::model::CodeCraftModel;

#[allow(unused_variables)]
pub(super) fn render_header(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    compact: bool,
    screen_w: f32,
) {
    crate::chat_sessions::sync_workspace_sessions(m);
    toolbar::render_toolbar(ui, m);
    selectors::render_selectors(ui, m);
}
