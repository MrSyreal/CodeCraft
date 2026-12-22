use eframe::egui::{self};
use crate::model::CodeCraftModel;


pub(super) fn render_goto_top(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_goto_line {
        let mut close = false;
        egui::Window::new("Gehe zu Zeile...")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .show(ctx, |ui| {
                ui.label(m.strings.enter_line_number());
                let r = ui.text_edit_singleline(&mut m.goto_line_input);
                if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button(m.strings.jump()).clicked() {
                    if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                        m.status_message = format!("Gesprungen zu Zeile {}", line_no);
                    }
                    close = true;
                }
                if ui.button(m.strings.cancel()).clicked() {
                    close = true;
                }
            });
        if close {
            m.show_goto_line = false;
        }
    }





}

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_goto_line {
        let mut open = m.show_goto_line;
        egui::Window::new("Gehe zu Zeile (Strg+G)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut m.goto_line_input)
                            .hint_text("Zeilennummer...")
                            .desired_width(140.0),
                    );
                    resp.request_focus();
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button(m.strings.jump()).clicked() || enter {
                        if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                            let target = line_no.max(1);
                            m.status_message = format!("Sprung zu Zeile {}", target);
                        }
                        m.show_goto_line = false;
                    }
                });
            });
        if !open {
            m.show_goto_line = false;
        }
    }


}
