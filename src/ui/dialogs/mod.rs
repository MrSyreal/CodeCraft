use eframe::egui;
use crate::model::CodeCraftModel;


mod about;
mod api_providers;
mod clone;
mod docs;
mod doctor;
#[cfg(feature = "maintainer-qa")]
mod sync_hub;
mod extensions;
mod goto_line;
mod palette;
mod ports;
mod settings_sync;
mod unsaved;



pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    goto_line::render_goto_top(ctx, m);
    api_providers::render(ctx, m);
    ports::render(ctx, m);
    docs::render(ctx, m);
    extensions::render(ctx, m);
    clone::render(ctx, m);
    palette::render(ctx, m);
    about::render(ctx, m);
    doctor::render(ctx, m);
    #[cfg(feature = "maintainer-qa")]
    sync_hub::render(ctx, m);
    settings_sync::render(ctx, m);
    unsaved::render(ctx, m);
    goto_line::render(ctx, m);
}
