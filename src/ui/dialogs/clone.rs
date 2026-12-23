use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.git.show_clone_dialog {
        let mut close_clone = false;
        egui::Window::new(m.strings.tr("Clone Repository", "Repository klonen"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(m.strings.git_url_label());
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_url).hint_text("https://github.com/user/repo.git"));
                ui.add_space(6.0);
                ui.label(m.strings.target_folder_label());
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_target).hint_text("/home/rene/projekte/mein-repo"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new("Klonen").color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent)).clicked() {
                        let url = m.git.clone_url.clone();
                        let target = m.git.clone_target.clone();
                        match m.git.clone_repo(&url, &target) {
                            Ok(path) => {
                                m.status_message = format!("Geklont: {}", path.display());
                                close_clone = true;
                            }
                            Err(e) => {
                                m.git.last_output = e;
                            }
                        }
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_clone = true;
                    }
                });
            });
        if close_clone {
            m.git.show_clone_dialog = false;
        }
    }

}
