use eframe::egui::{self, Color32, RichText, Vec2};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};


use super::*;

pub(super) fn render_start(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
    let _ = ctx;

                ui.add_space(28.0);
                ui.vertical_centered(|ui| {
                    if let Some(tex) = &m.logo_tex {
                        let size = tex.size_vec2();
                        let max_w = 480.0_f32.min(ui.available_width() * 0.75);
                        let aspect = if size.x > 0.0 { size.y / size.x } else { 1.0 };
                        ui.image((tex.id(), Vec2::new(max_w, max_w * aspect)));
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(m.strings.tr("Welcome to CodeCraft", "Willkommen bei CodeCraft"))
                            .size(26.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            m.strings.tr(
                                "Your cross-platform IDE with local AI agents, real PTY terminal, syntax highlighting and built-in debugger.",
                                m.strings.tr("Your cross-platform IDE with local AI agents, real PTY terminal, syntax highlighting, and integrated debugger.", "Deine plattformübergreifende IDE mit lokalen KI-Agenten, echtem PTY-Terminal, Syntax-Highlighting und integriertem Debugger."),
                            ),
                        )
                        .size(13.5)
                        .color(TEXT_MUTED),
                    );
                });

                ui.add_space(28.0);
                ui.columns(2, |cols| {
                    // Linke Spalte: Schnellstart-Aktionen
                    cols[0].label(RichText::new(m.strings.tr("Start", "Start")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[0].add_space(8.0);
                    if cols[0]
                        .add(
                            egui::Button::new(RichText::new(m.strings.tr("📁 Open Folder", "📁 Ordner öffnen")).color(Color32::WHITE))
                                .fill(BG_BUTTON_BLUE),
                        )
                        .clicked()
                    {
                        controller::execute_command(m, Command::OpenFolder, ctx);
                    }
                    cols[0].add_space(6.0);
                    if cols[0].button(m.strings.tr("💻 Open PTY Terminal", "💻 PTY-Terminal öffnen")).clicked() {
                        m.show_bottom_panel = true;
                        m.bottom_tab = BottomTab::Terminal;
                        { let ws = m.workspace_root.clone(); m.active_pty_mut().start(ws.as_deref()); }
                    }
                    if cols[0].button(m.strings.tr("🔍 Search in Workspace (Ctrl+Shift+F)", "🔍 Im Workspace suchen (Strg+Umschalt+F)")).clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Search;
                    }
                    if cols[0].button(m.strings.tr("🐞 Open Debug & Tests", "🐞 Debuggen & Tests öffnen")).clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Debug;
                    }

                    // Rechte Spalte: Kurze Einführung & Shortcuts
                    cols[1].label(RichText::new(m.strings.tr("Get Started", "Erste Schritte")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(8.0);
                    cols[1].label(RichText::new(m.strings.tr("1. Open a project folder in the Explorer on the left.", "1. Öffne links einen Projektordner im Explorer.")).color(TEXT_BRIGHT));
                    cols[1].label(RichText::new(m.strings.tr("2. Select a file – highlighting & suggestions start automatically.", "2. Wähle eine Datei – Highlighting & Vorschläge starten automatisch.")).color(TEXT_BRIGHT));
                    cols[1].label(RichText::new(m.strings.tr("3. Use the AI agents on the right (Planner, Coder, Reviewer).", "3. Nutze die KI-Agenten rechts (Planner, Coder, Reviewer).")).color(TEXT_BRIGHT));
                    cols[1].add_space(16.0);

                    cols[1].label(RichText::new(m.strings.tr("Key Shortcuts", "Wichtige Tastenkürzel")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(6.0);
                    for (keys, desc) in [
                        (m.strings.tr("Ctrl + F / H", "Strg + F / H"), m.strings.tr("Find & Replace", "Suchen & Ersetzen")),
                        (m.strings.tr("Ctrl + Shift + F", "Strg + Umschalt + F"), m.strings.tr("Global Search", "Globale Suche")),
                        (m.strings.tr("Ctrl + G", "Strg + G"), m.strings.tr("Go to Line", "Gehe zu Zeile")),
                        ("Tab / ↑↓", m.strings.tr("Autocomplete", "Autovervollständigung")),
                        ("F5 / F10 / F11", m.strings.tr("Debug / Over / Into", "Debuggen / Over / Into")),
                    ] {
                        cols[1].horizontal(|ui| {
                            ui.monospace(RichText::new(keys).color(ACCENT_BLUE).size(11.5));
                            ui.label(RichText::new(format!("– {}", desc)).color(TEXT_MUTED).size(11.5));
                        });
                    }
                });
}
