use eframe::egui::{self, Color32, Margin, Rect, RichText, Rounding, Stroke, Vec2};
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};
use crate::ui::menus::menu_item;

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);

fn activity_icon(ui: &mut egui::Ui, mode: SidebarMode, active: bool, tip: &str) -> bool {
    let size = Vec2::splat(38.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    if active {
        ui.painter().line_segment(
            [rect.left_top() + Vec2::new(1.0, 4.0), rect.left_bottom() + Vec2::new(1.0, -4.0)],
            Stroke::new(2.0_f32, Color32::WHITE),
        );
    }
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(42, 42, 45));
    }
    let c = rect.center();
    let col = if active || resp.hovered() { Color32::WHITE } else { TEXT_MUTED };
    let stroke = Stroke::new(1.6_f32, col);
    let p = ui.painter();
    match mode {
        SidebarMode::Explorer => {
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-2.0, -2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), stroke);
            p.rect_filled(Rect::from_center_size(c + Vec2::new(2.0, 2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), BG_CHROME);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(2.0, 2.0), Vec2::new(11.0, 14.0)), Rounding::same(1.0), stroke);
        }
        SidebarMode::Search => {
            p.circle_stroke(c + Vec2::new(-2.0, -2.0), 6.5, stroke);
            p.line_segment([c + Vec2::new(3.0, 3.0), c + Vec2::new(8.0, 8.0)], stroke);
        }
        SidebarMode::Git => {
            p.circle_stroke(c + Vec2::new(-5.0, -6.0), 2.5, stroke);
            p.circle_stroke(c + Vec2::new(-5.0, 6.0), 2.5, stroke);
            p.circle_stroke(c + Vec2::new(5.0, -1.0), 2.5, stroke);
            p.line_segment([c + Vec2::new(-5.0, -3.5), c + Vec2::new(-5.0, 3.5)], stroke);
            p.line_segment([c + Vec2::new(-5.0, 3.5), c + Vec2::new(5.0, 1.5)], stroke);
        }
        SidebarMode::Debug => {
            let pts = vec![c + Vec2::new(-5.0, -7.0), c + Vec2::new(7.0, 0.0), c + Vec2::new(-5.0, 7.0)];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        SidebarMode::Extensions => {
            let b = Vec2::splat(6.5);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-4.5, -4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(-4.5, 4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(4.5, 4.5), b), Rounding::same(1.0), stroke);
            p.rect_stroke(Rect::from_center_size(c + Vec2::new(5.5, -5.5), b), Rounding::same(1.0), stroke);
        }
        SidebarMode::Testing => {
            let pts = vec![
                c + Vec2::new(-3.0, -7.0),
                c + Vec2::new(3.0, -7.0),
                c + Vec2::new(3.0, -2.0),
                c + Vec2::new(7.5, 7.0),
                c + Vec2::new(-7.5, 7.0),
                c + Vec2::new(-3.0, -2.0),
            ];
            p.add(egui::Shape::closed_line(pts, stroke));
        }
        SidebarMode::Extension(_) => {}
    }
    resp.clicked()
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::SidePanel::left("activity_bar")
        .exact_width(48.0)
        .resizable(false)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(0.0, 6.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for (mode, tip) in [
                    (SidebarMode::Explorer, m.strings.tr("Explorer", "Explorer")),
                    (SidebarMode::Search, m.strings.tr("Search", "Suchen")),
                    (SidebarMode::Git, "Git"),
                    (SidebarMode::Debug, m.strings.tr("Debug", "Debuggen")),
                    (SidebarMode::Extensions, m.strings.tr("Extensions (Open VSX)", "Erweiterungen (Open VSX)")),
                    (SidebarMode::Testing, m.strings.tr("Testing", "Testen")),
                ] {
                    let active = m.show_left_sidebar && m.sidebar_mode == mode;
                    if activity_icon(ui, mode, active, tip) {
                        if active {
                            m.show_left_sidebar = false;
                        } else {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = mode;
                            if mode == SidebarMode::Extensions && !m.ext_initial_loaded {
                                m.ext_initial_loaded = true;
                                controller::search_openvsx(m);
                            }
                        }
                    }
                    ui.add_space(2.0);
                }
            });

            // VS-Code-Zahnrad (Manage / Verwalten) ganz unten links
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                ui.menu_button(
                    RichText::new("⚙").size(19.0).color(TEXT_MUTED),
                    |ui| {
                        ui.set_min_width(250.0);
                        if menu_item(
                            ui,
                            m.strings.tr("Command Palette...", "Befehlspalette..."),
                            m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALTTASTE+P"),
                        ) {
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Profiles", "Profile"), "") {
                            ui.close_menu();
                        }
                        if menu_item(
                            ui,
                            m.strings.tr("Settings", "Einstellungen"),
                            m.strings.tr("CTRL+,", "STRG+,"),
                        ) {
                            m.show_settings = true;
                            ui.close_menu();
                        }
                        ui.menu_button(m.strings.tr("Quick Language", "Schnellwahl Sprache"), |ui| {
                            ui.label(m.strings.tr("Language:", "Sprache:"));
                            let prev = m.strings.lang;
                            ui.selectable_value(&mut m.strings.lang, crate::i18n::Language::En, "English");
                            ui.selectable_value(&mut m.strings.lang, crate::i18n::Language::De, "Deutsch");
                            if m.strings.lang != prev {
                                m.strings.set_lang(m.strings.lang);
                            }
                        });
                        if menu_item(
                            ui,
                            m.strings.tr("Extensions", "Erweiterungen"),
                            m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALTTASTE+X"),
                        ) {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Extensions;
                            if !m.ext_initial_loaded {
                                m.ext_initial_loaded = true;
                                controller::search_openvsx(m);
                            }
                            ui.close_menu();
                        }
                        if menu_item(
                            ui,
                            m.strings.tr("Keyboard Shortcuts", "Tastenkombinationen"),
                            m.strings.tr("CTRL+K CTRL+S", "STRG+K STRG+S"),
                        ) {
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Snippets", "Codeausschnitte"), "") {
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Tasks", "Aufgaben"), "") {
                            ui.close_menu();
                        }
                        ui.menu_button(m.strings.tr("Themes", "Designs"), |ui| {
                            let _ = ui.label(m.strings.tr("CodeCraft Dark (Default)", "CodeCraft Dark (Standard)"));
                        });
                        ui.menu_button(m.strings.tr("Layout Density", "Layoutdichte"), |ui| {
                            let _ = ui.label(m.strings.tr("Default", "Standard"));
                            let _ = ui.label(m.strings.tr("Compact", "Kompakt"));
                        });
                        ui.separator();
                        if menu_item(
                            ui,
                            m.strings.tr("Sign in to Settings Sync", "Bei Einstellungssynchronisierung anmelden"),
                            "",
                        ) {
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(
                            ui,
                            m.strings.tr("Check for Updates...", "Nach Aktualisierungen suchen..."),
                            "",
                        ) {
                            ui.close_menu();
                        }
                    },
                )
                .response
                .on_hover_text(m.strings.tr("Manage", "Verwalten"));
            });
        });

    // 4. RECHTE SIDEBAR: AGENT-STEUERUNG
    if m.show_right_chat {
        crate::ui::chat::render(ctx, m);
    }
}
