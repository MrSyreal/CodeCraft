use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;

use super::widgets::*;


pub(super) fn render_problems(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
                        m.lsp.poll();
                        if m.lsp.diagnostics.is_empty() {
                            ui.label(RichText::new(format!("Keine Probleme. (LSP: {})", m.lsp.language)).color(TEXT_MUTED));
                        } else {
                            let mut clicked_diag: Option<String> = None;
                            for diag in &m.lsp.diagnostics {
                                if ui
                                    .selectable_label(
                                        false,
                                        RichText::new(diag).color(Color32::from_rgb(244, 135, 113)).size(12.0),
                                    )
                                    .on_hover_text("Klicken zum Hervorheben in der Statusleiste")
                                    .clicked()
                                {
                                    clicked_diag = Some(diag.clone());
                                }
                            }
                            if let Some(d) = clicked_diag {
                                m.status_message = format!("LSP-Problem: {}", d);
                            }
                        }
}

pub(super) fn render_output(ui: &mut egui::Ui, m: &CodeCraftModel) {
                        ui.label(RichText::new(format!("Status: {}", m.status_message)).color(TEXT_BRIGHT));
}

pub(super) fn render_debug_console(ui: &mut egui::Ui) {
                        ui.label(RichText::new("Keine aktive Debug-Sitzung.").color(TEXT_MUTED));
}
