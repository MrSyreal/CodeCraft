use eframe::egui::{self, Margin, RichText, Rounding, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    // Befehlspalette (Strg+Umschalt+P)
    if m.show_palette {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            m.show_palette = false;
        }
        let mut chosen_cmd: Option<Command> = None;
        egui::Window::new("Befehlspalette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 52.0))
            .fixed_size(egui::vec2(480.0, 300.0))
            .frame(
                egui::Frame::none()
                    .fill(crate::ui::theme::current(ctx).bg_chrome)
                    .rounding(Rounding::same(6.0))
                    .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border))
                    .inner_margin(Margin::same(10.0)),
            )
            .show(ctx, |ui| {
                let edit = ui.add_sized(
                    [ui.available_width(), 26.0],
                    egui::TextEdit::singleline(&mut m.palette_query)
                        .hint_text(m.strings.tr("Type a command… (Esc to close)", "Befehl eingeben… (Esc zum Schließen)")),
                );
                edit.request_focus();

                let q = m.palette_query.trim().to_lowercase();
                let entries: Vec<_> = Command::palette_entries()
                    .into_iter()
                    .filter(|(label, _, _)| q.is_empty() || label.to_lowercase().contains(&q))
                    .collect();

                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some((_, _, cmd)) = entries.first() {
                        chosen_cmd = Some(cmd.clone());
                    }
                }

                ui.add_space(6.0);
                ui.separator();
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    if entries.is_empty() {
                        ui.label(RichText::new(m.strings.t("palette.no_matching_commands")).color(crate::ui::theme::current(ui.ctx()).text_muted).size(12.0));
                    }
                    for (label, shortcut, cmd) in entries {
                        let resp = ui
                            .horizontal(|ui| {
                                ui.label(RichText::new(label).color(crate::ui::theme::current(ui.ctx()).text_bright).size(12.5));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.monospace(RichText::new(shortcut).color(crate::ui::theme::current(ui.ctx()).text_muted).size(11.0));
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            chosen_cmd = Some(cmd);
                        }
                    }
                });
            });

        if let Some(cmd) = chosen_cmd {
            m.show_palette = false;
            m.palette_query.clear();
            controller::execute_command(m, cmd, ctx);
        }
    }

}
