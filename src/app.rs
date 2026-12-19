use crate::controller;
use crate::model::CodeCraftModel;
use crate::view;
use eframe::egui;

#[derive(Default)]
pub struct CodeCraftApp {
    model: CodeCraftModel,
}

impl eframe::App for CodeCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        view::apply_theme(ctx);
        controller::ensure_textures(&mut self.model, ctx);
        controller::handle_shortcuts(&mut self.model, ctx);
        controller::poll_agent(&mut self.model, ctx);
        if self.model.pty.poll() { ctx.request_repaint(); }
        controller::poll_terminal(&mut self.model, ctx);
        self.model.lsp.poll();
        if !self.model.ext_initial_loaded {
            controller::load_local_extensions(&mut self.model);
            controller::load_local_themes_and_snippets(&mut self.model);
        }
        controller::poll_ext_search(&mut self.model, ctx);
        view::render(&mut self.model, ctx);
    }
}
