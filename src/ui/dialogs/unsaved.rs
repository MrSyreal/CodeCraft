use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if let Some(close_i) = m.pending_close_tab {
        let mut keep_open = true;
        let tab_title = m.tabs.get(close_i)
            .and_then(|t| t.path.as_ref())
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unbenannt".into());
        egui::Window::new(m.strings.tr("Unsaved Changes", "Ungespeicherte Änderungen"))
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("'{}' {}.", tab_title, m.strings.tr("has unsaved changes", "hat ungespeicherte Änderungen"))).size(13.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                ui.label(RichText::new(m.strings.tr("Do you want to save the file before closing?", "Möchtest du die Datei vor dem Schließen speichern?")).size(12.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button(m.strings.save_and_close()).clicked() {
                        if let Some(tab) = m.tabs.get(close_i) {
                            if let Some(p) = tab.path.as_deref() {
                                let _ = std::fs::write(p, &tab.content);
                                m.status_message = format!("Gespeichert: {}", tab_title);
                            }
                        }
                        if close_i < m.tabs.len() {
                            m.tabs.remove(close_i);
                        }
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                        m.pending_close_tab = None;
                    }
                    if ui.button(m.strings.discard()).clicked() {
                        if close_i < m.tabs.len() {
                            m.tabs.remove(close_i);
                        }
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                        m.pending_close_tab = None;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        m.pending_close_tab = None;
                    }
                });
            });
        if !keep_open {
            m.pending_close_tab = None;
        }
    }

}
