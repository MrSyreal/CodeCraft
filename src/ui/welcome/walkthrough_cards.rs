use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;


use super::*;

pub(super) fn render_cards(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
                        ui.add_space(24.0);
                        ui.separator();
                        ui.add_space(16.0);
                        ui.label(RichText::new(m.strings.tr("Walkthroughs", "Exemplarische Vorgehensweisen")).size(18.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            for (page_id, icon, title, sub, badge) in [
                                (1u8, "01", m.strings.tr("Getting Started with CodeCraft", "Erste Schritte mit CodeCraft"), m.strings.tr("Open project folders, use the explorer, create files and set up your workflow", "Projektordner öffnen, Explorer nutzen, Dateien anlegen und den Workflow einrichten"), None),
                                (2u8, "02", m.strings.tr("Learn the Fundamentals", "Grundlagen erlernen"), m.strings.tr("Tabs, context menus, global search and key shortcuts", "Registerkarten, Kontextmenüs, globale Suche und die wichtigsten Tastenkürzel"), None),
                                (3u8, "03", m.strings.tr("Local AI & APIs (Ollama)", "Lokale KI & APIs (Ollama)"), m.strings.tr("Auto-detect Ollama, download models and manage cloud providers", "Ollama automatisch erkennen, Modelle herunterladen und Cloud-Anbieter verwalten"), Some(m.strings.tr("New", m.strings.tr("New", "Neu")))),
                                (4u8, "04", m.strings.tr("AI Agents & Autopilot", "KI-Agenten & Autopilot"), m.strings.tr("Ask, Smart and Auto modes as well as Planner, Coder and Reviewer roles", "Arbeitsmodi Fragen, Smart und Auto sowie die Rollen Planner, Coder und Reviewer"), None),
                                (5u8, "05", m.strings.tr("Terminal & Build Workflows", "Terminal & Build-Workflows"), m.strings.tr("Integrated PTY terminal, Cargo builds, Git and background downloads", "Integriertes PTY-Terminal, Cargo-Builds, Git und Hintergrund-Downloads"), None),
                                (6u8, "06", m.strings.tr("Debug & Tests", "Debuggen & Tests"), m.strings.tr("Set breakpoints, step with F5/F10/F11 and locate bugs", "Breakpoints setzen, Schritt-für-Schritt-Steuerung mit F5/F10/F11 und Fehler finden"), None),
                            ] {
                                let resp = egui::Frame::none()
                                    .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                    .rounding(Rounding::same(6.0))
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .inner_margin(Margin::symmetric(14.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(520.0);
                                        ui.set_max_width(520.0);
                                        ui.horizontal(|ui| {
                                            let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                                            let p = ui.painter();
                                            p.rect_filled(icon_rect, Rounding::same(5.0), Color32::from_rgb(24, 48, 72));
                                            let c = icon_rect.center();
                                            let stroke = Stroke::new(1.5_f32, crate::ui::theme::current(ui.ctx()).accent);
                                            match page_id {
                                                1 => {
                                                    // Stern / Plus-Diamond (Erste Schritte)
                                                    p.line_segment([c + egui::vec2(0.0, -6.5), c + egui::vec2(0.0, 6.5)], stroke);
                                                    p.line_segment([c + egui::vec2(-6.5, 0.0), c + egui::vec2(6.5, 0.0)], stroke);
                                                    p.line_segment([c + egui::vec2(-4.5, -4.5), c + egui::vec2(4.5, 4.5)], Stroke::new(1.2_f32, crate::ui::theme::current(ui.ctx()).accent));
                                                    p.line_segment([c + egui::vec2(-4.5, 4.5), c + egui::vec2(4.5, -4.5)], Stroke::new(1.2_f32, crate::ui::theme::current(ui.ctx()).accent));
                                                }
                                                2 => {
                                                    // Buch / Doppelseite (Grundlagen)
                                                    let r = egui::Rect::from_center_size(c, egui::vec2(13.0, 10.0));
                                                    p.rect_stroke(r, Rounding::same(1.5), stroke);
                                                    p.line_segment([c + egui::vec2(0.0, -5.0), c + egui::vec2(0.0, 5.0)], stroke);
                                                }
                                                3 => {
                                                    // KI-Knoten / Ollama (Lokale KI & APIs)
                                                    p.circle_stroke(c, 5.5, stroke);
                                                    p.circle_filled(c, 2.0, crate::ui::theme::current(ui.ctx()).accent);
                                                    p.circle_filled(c + egui::vec2(0.0, -7.5), 1.3, crate::ui::theme::current(ui.ctx()).accent);
                                                    p.circle_filled(c + egui::vec2(0.0, 7.5), 1.3, crate::ui::theme::current(ui.ctx()).accent);
                                                }
                                                4 => {
                                                    // Blitz (KI-Agenten & Autopilot)
                                                    let pts = vec![
                                                        c + egui::vec2(1.5, -7.0),
                                                        c + egui::vec2(-4.0, 0.5),
                                                        c + egui::vec2(0.5, 0.5),
                                                        c + egui::vec2(-1.5, 7.0),
                                                        c + egui::vec2(4.0, -0.5),
                                                        c + egui::vec2(-0.5, -0.5),
                                                    ];
                                                    p.add(egui::Shape::closed_line(pts, stroke));
                                                }
                                                5 => {
                                                    // Terminal >_
                                                    p.line_segment([c + egui::vec2(-6.0, -4.0), c + egui::vec2(-1.5, 0.0)], stroke);
                                                    p.line_segment([c + egui::vec2(-1.5, 0.0), c + egui::vec2(-6.0, 4.0)], stroke);
                                                    p.line_segment([c + egui::vec2(0.5, 4.0), c + egui::vec2(6.0, 4.0)], stroke);
                                                }
                                                _ => {
                                                    // Breakpoint / Ziel (Debuggen & Tests)
                                                    p.circle_stroke(c, 6.0, stroke);
                                                    p.circle_filled(c, 2.8, Color32::from_rgb(244, 135, 113));
                                                }
                                            }
                                            let _ = icon;
                                            ui.add_space(4.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(title).strong().size(13.5).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                                    if let Some(tag) = badge {
                                                        ui.add_space(6.0);
                                                        egui::Frame::none()
                                                            .fill(crate::ui::theme::current(ui.ctx()).accent)
                                                            .rounding(Rounding::same(3.0))
                                                            .inner_margin(Margin::symmetric(5.0, 1.0))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(tag).size(10.0).color(Color32::WHITE));
                                                            });
                                                    }
                                                });
                                                ui.label(RichText::new(sub).size(11.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                            });
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if resp.clicked() {
                                    m.welcome_page = page_id;
                                }
                                ui.add_space(8.0);
                            }
                        });
                        ui.add_space(24.0);
}
