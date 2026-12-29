use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;

pub(super) fn render_cards(ui: &mut egui::Ui, m: &mut CodeCraftModel, content_w: f32) {
    let pal = crate::ui::theme::current(ui.ctx());
    ui.add_space(26.0);
    ui.separator();
    ui.add_space(16.0);
    ui.label(
        RichText::new(m.strings.tr("Walkthroughs", "Exemplarische Vorgehensweisen"))
            .size(18.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(12.0);

    let card_w = (content_w - 28.0).max(200.0);
    ui.vertical(|ui| {
        for (page_id, title, sub, badge) in [
            (
                1u8,
                m.strings.tr("Getting Started with CodeCraft", "Erste Schritte mit CodeCraft"),
                m.strings.tr(
                    "Open project folders, use the explorer, create files and set up your workflow",
                    "Projektordner öffnen, Explorer nutzen, Dateien anlegen und den Workflow einrichten",
                ),
                None,
            ),
            (
                2u8,
                m.strings.tr("Learn the Fundamentals", "Grundlagen erlernen"),
                m.strings.tr(
                    "Tabs, context menus, global search and key shortcuts",
                    "Registerkarten, Kontextmenüs, globale Suche und die wichtigsten Tastenkürzel",
                ),
                None,
            ),
            (
                3u8,
                m.strings.tr("Local AI & APIs (Ollama)", "Lokale KI & APIs (Ollama)"),
                m.strings.tr(
                    "Auto-detect Ollama, download models and manage cloud providers",
                    "Ollama automatisch erkennen, Modelle herunterladen und Cloud-Anbieter verwalten",
                ),
                Some(m.strings.tr("New", "Neu")),
            ),
            (
                4u8,
                m.strings.tr("AI Agents & Autopilot", "KI-Agenten & Autopilot"),
                m.strings.tr(
                    "Ask, Smart and Auto modes as well as Planner, Coder and Reviewer roles",
                    "Arbeitsmodi Fragen, Smart und Auto sowie die Rollen Planner, Coder und Reviewer",
                ),
                None,
            ),
            (
                5u8,
                m.strings.tr("Terminal & Build Workflows", "Terminal & Build-Workflows"),
                m.strings.tr(
                    "Integrated PTY terminal, Cargo builds, Git and background downloads",
                    "Integriertes PTY-Terminal, Cargo-Builds, Git und Hintergrund-Downloads",
                ),
                None,
            ),
            (
                6u8,
                m.strings.tr("Debug & Tests", "Debuggen & Tests"),
                m.strings.tr(
                    "Set breakpoints, step with F5/F10/F11 and locate bugs",
                    "Breakpoints setzen, Schritt-für-Schritt-Steuerung mit F5/F10/F11 und Fehler finden",
                ),
                None,
            ),
        ] {
            let hov_id = ui.make_persistent_id(("cc_welcome_card_hov", page_id));
            let was_hovered = ui.ctx().data(|d| d.get_temp::<bool>(hov_id).unwrap_or(false));
            let fill = if was_hovered { pal.hover_bg } else { pal.bg_chrome };
            let border_col = if was_hovered {
                pal.accent.linear_multiply(0.65)
            } else {
                pal.border
            };

            let resp = egui::Frame::none()
                .fill(fill)
                .rounding(Rounding::same(6.0))
                .stroke(Stroke::new(1.0_f32, border_col))
                .inner_margin(Margin::symmetric(14.0, 11.0))
                .show(ui, |ui| {
                    ui.set_min_width(card_w);
                    ui.set_max_width(card_w);
                    ui.horizontal(|ui| {
                        let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                        let p = ui.painter();
                        p.rect_filled(icon_rect, Rounding::same(5.0), pal.accent.linear_multiply(0.18));
                        let c = icon_rect.center();
                        let stroke = Stroke::new(1.5_f32, pal.accent);
                        match page_id {
                            1 => {
                                p.line_segment([c + egui::vec2(0.0, -6.5), c + egui::vec2(0.0, 6.5)], stroke);
                                p.line_segment([c + egui::vec2(-6.5, 0.0), c + egui::vec2(6.5, 0.0)], stroke);
                                p.line_segment([c + egui::vec2(-4.5, -4.5), c + egui::vec2(4.5, 4.5)], Stroke::new(1.2_f32, pal.accent));
                                p.line_segment([c + egui::vec2(-4.5, 4.5), c + egui::vec2(4.5, -4.5)], Stroke::new(1.2_f32, pal.accent));
                            }
                            2 => {
                                let r = egui::Rect::from_center_size(c, egui::vec2(13.0, 10.0));
                                p.rect_stroke(r, Rounding::same(1.5), stroke);
                                p.line_segment([c + egui::vec2(0.0, -5.0), c + egui::vec2(0.0, 5.0)], stroke);
                            }
                            3 => {
                                p.circle_stroke(c, 5.5, stroke);
                                p.circle_filled(c, 2.0, pal.accent);
                                p.circle_filled(c + egui::vec2(0.0, -7.5), 1.3, pal.accent);
                                p.circle_filled(c + egui::vec2(0.0, 7.5), 1.3, pal.accent);
                            }
                            4 => {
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
                                p.line_segment([c + egui::vec2(-6.0, -4.0), c + egui::vec2(-1.5, 0.0)], stroke);
                                p.line_segment([c + egui::vec2(-1.5, 0.0), c + egui::vec2(-6.0, 4.0)], stroke);
                                p.line_segment([c + egui::vec2(0.5, 4.0), c + egui::vec2(6.0, 4.0)], stroke);
                            }
                            _ => {
                                p.circle_stroke(c, 6.0, stroke);
                                p.circle_filled(c, 2.8, Color32::from_rgb(244, 135, 113));
                            }
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(title).strong().size(13.5).color(pal.text_bright));
                                if let Some(tag) = badge {
                                    ui.add_space(6.0);
                                    egui::Frame::none()
                                        .fill(pal.accent)
                                        .rounding(Rounding::same(3.0))
                                        .inner_margin(Margin::symmetric(5.0, 1.0))
                                        .show(ui, |ui| {
                                            ui.label(RichText::new(tag).size(10.0).color(Color32::WHITE));
                                        });
                                }
                            });
                            ui.label(RichText::new(sub).size(11.5).color(pal.text_muted));
                        });
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.ctx().data_mut(|d| d.insert_temp(hov_id, resp.hovered()));
            if resp.clicked() {
                m.welcome_page = page_id;
            }
            ui.add_space(8.0);
        }
    });
    ui.add_space(24.0);
}
