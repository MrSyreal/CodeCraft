use std::path::Path;
use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;

pub(super) fn render_history_section(ui: &mut egui::Ui, m: &mut CodeCraftModel, ws: &Path) {
    ui.collapsing(
        RichText::new(m.strings.tr("Rebase, Cherry-Pick & Reflog", "Rebase, Cherry-Pick & Reflog"))
            .strong()
            .size(11.5),
        |ui| {
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut m.git.history_target_ref)
                        .desired_width(120.0)
                        .hint_text("branch / sha"),
                );
                if ui.small_button("Rebase").clicked() {
                    let target = m.git.history_target_ref.clone();
                    m.git.rebase_onto(ws, &target);
                }
                if ui.small_button("Pick").on_hover_text("Cherry-Pick").clicked() {
                    let target = m.git.history_target_ref.clone();
                    m.git.cherry_pick(ws, &target);
                }
            });

            if m.git.is_rebasing(ws) {
                ui.horizontal(|ui| {
                    if ui.small_button(m.strings.tr("Continue Rebase", "Rebase fortsetzen")).clicked() {
                        m.git.rebase_continue(ws);
                    }
                    if ui.small_button(m.strings.tr("Abort Rebase", "Rebase abbrechen")).clicked() {
                        m.git.rebase_abort(ws);
                    }
                });
            }

            ui.horizontal(|ui| {
                ui.label(RichText::new("Reflog").size(11.0));
                if ui.small_button("↻").clicked() {
                    m.git.refresh_reflog(ws, 12);
                }
            });
            for entry in m.git.reflog_entries.clone() {
                let sha = entry.split_whitespace().next().unwrap_or("").to_string();
                if ui.selectable_label(false, RichText::new(&entry).monospace().size(10.5)).clicked() && !sha.is_empty() {
                    m.git.history_target_ref = sha;
                }
            }
        },
    );
}
