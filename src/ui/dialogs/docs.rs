use eframe::egui::{self, RichText};
use crate::controller;
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_docs_menu {
        let mut close_docs = false;
        let mut open_name: Option<&str> = None;
        egui::Window::new("CodeCraft Dokumentation")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(RichText::new(m.strings.t("tr.open_directly_as_a_tab_in_the_editor_f21d66")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                ui.add_space(4.0);
                for (file, desc) in [
                    ("README.md", m.strings.t("tr.project_overview_quickstart_57fef7")),
                    ("ARCHITECTURE.md", "Aufbau der src/-Module"),
                    ("EXTENSIONS.md", "Open VSX, .vsix & lokale Plugins"),
                    ("AGENTS.md", "Agenten-Loop & Tool-Schema"),
                ] {
                    ui.horizontal(|ui| {
                        if ui.button(file).clicked() {
                            open_name = Some(file);
                            close_docs = true;
                        }
                        ui.label(RichText::new(desc).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                    });
                }
                ui.add_space(6.0);
                if ui.button(m.strings.close()).clicked() {
                    close_docs = true;
                }
            });
        if let Some(f) = open_name {
            controller::open_doc_file(m, f);
        }
        if close_docs {
            m.show_docs_menu = false;
        }
    }

}
