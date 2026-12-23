use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_about {
        let mut open = m.show_about;
        egui::Window::new(m.strings.tr("About CodeCraft", "Über CodeCraft"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("CodeCraft IDE").size(18.0).strong().color(crate::ui::theme::current(ui.ctx()).accent));
                ui.label(RichText::new("Version 0.1.0 · Native Rust / egui").size(12.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                ui.label(RichText::new("Autor: MrSyreal · ArtCraft Suite").size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.hyperlink_to("GitHub: github.com/MrSyreal/codecraft", "https://github.com/MrSyreal/codecraft");
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                let ws_str = m
                    .workspace_root
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| m.strings.tr("No folder opened", "Kein Ordner geöffnet").into());
                ui.label(RichText::new(format!("Workspace: {}", ws_str)).size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.label(RichText::new(format!("LSP-Server: {}", m.lsp.language)).size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.label(RichText::new(format!("LLM-Endpunkt: {}", m.active_endpoint_info)).size(12.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(m.strings.close()).clicked() {
                        m.show_about = false;
                    }
                });
            });
        if !open {
            m.show_about = false;
        }
    }


}
