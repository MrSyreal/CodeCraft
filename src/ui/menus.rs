use eframe::egui::{self, Color32, Margin, Pos2, Rect, RichText, Rounding, Stroke, Vec2};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        if ui.button(RichText::new(label).color(TEXT_BRIGHT)).clicked() {
            clicked = true;
        }
        if !shortcut.is_empty() {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(shortcut).color(TEXT_MUTED).size(11.0));
            });
        }
    });
    clicked
}


fn layout_icon(ui: &mut egui::Ui, active: bool, kind: u8, tip: &str) -> bool {
    let size = Vec2::splat(22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    let col = if active || resp.hovered() { Color32::WHITE } else { TEXT_MUTED };
    let r = rect.shrink(4.0);
    let p = ui.painter();
    p.rect_stroke(r, Rounding::same(1.5), Stroke::new(1.2_f32, col));
    match kind {
        0 => p.rect_filled(Rect::from_min_max(r.min, Pos2::new(r.min.x + 5.0, r.max.y)), Rounding::ZERO, col),
        1 => p.rect_filled(Rect::from_min_max(Pos2::new(r.min.x, r.max.y - 4.5), r.max), Rounding::ZERO, col),
        _ => p.rect_filled(Rect::from_min_max(Pos2::new(r.max.x - 5.0, r.min.y), r.max), Rounding::ZERO, col),
    };
    resp.clicked()
}



pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::TopBottomPanel::top("top_bar")
        .exact_height(34.0)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(8.0, 4.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            ui.columns(3, |cols| {
                cols[0].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    if let Some(tex) = &m.icon_tex {
                        ui.image((tex.id(), Vec2::splat(20.0)));
                        ui.add_space(6.0);
                    }
                    // DATEI
                    ui.menu_button(RichText::new(m.strings.tr("File", "Datei")).color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(280.0);
                        if menu_item(ui, m.strings.tr("New Text File", "Neue Textdatei"), m.strings.tr("CTRL+N", "STRG+N")) {
                            controller::execute_command(m, Command::NewTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Open File...", "Datei öffnen..."), m.strings.tr("CTRL+O", "STRG+O")) {
                            controller::open_single_file(m, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Open Folder...", "Ordner öffnen..."), m.strings.tr("CTRL+K CTRL+O", "STRG+K STRG+O")) {
                            controller::execute_command(m, Command::OpenFolder, ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, m.strings.tr("Save", "Speichern"), m.strings.tr("CTRL+S", "STRG+S")) {
                            controller::execute_command(m, Command::SaveActiveTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Reload agents.json", "agents.json neu laden"), "") {
                            controller::reload_agents_config(m);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, m.strings.tr("Close Editor", "Editor schließen"), m.strings.tr("CTRL+W", "STRG+W")) {
                            controller::execute_command(m, Command::CloseActiveTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Exit", "Beenden"), m.strings.tr("CTRL+Q", "STRG+Q")) {
                            controller::execute_command(m, Command::Quit, ctx);
                        }
                    });
                    // BEARBEITEN
                    ui.menu_button(RichText::new(m.strings.tr("Edit", "Bearbeiten")).color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        if menu_item(ui, m.strings.tr("Undo", "Rückgängig"), m.strings.tr("CTRL+Z", "STRG+Z")) {
                            if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
                                m.redo_stack.push(tab.content.clone());
                                tab.content = prev;
                                tab.sync_rope();
                            }
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Redo", "Wiederholen"), m.strings.tr("CTRL+Y", "STRG+Y")) {
                            if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
                                m.undo_stack.push(tab.content.clone());
                                tab.content = next;
                                tab.sync_rope();
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        let _ = menu_item(ui, m.strings.tr("Cut", "Ausschneiden"), m.strings.tr("CTRL+X", "STRG+X"));
                        let _ = menu_item(ui, m.strings.tr("Copy", "Kopieren"), m.strings.tr("CTRL+C", "STRG+C"));
                        let _ = menu_item(ui, m.strings.tr("Paste", "Einfügen"), m.strings.tr("CTRL+V", "STRG+V"));
                        ui.separator();
                        if menu_item(ui, m.strings.tr("Find", "Suchen"), m.strings.tr("CTRL+F", "STRG+F")) {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Search;
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Replace", "Ersetzen"), m.strings.tr("CTRL+H", "STRG+H")) {
                            m.show_find_bar = true;
                            ui.close_menu();
                        }
                    });
                    // AUSWAHL
                    ui.menu_button(RichText::new(m.strings.tr("Selection", "Auswahl")).color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        let _ = menu_item(ui, m.strings.tr("Select All", "Alles auswählen"), m.strings.tr("CTRL+A", "STRG+A"));
                        let _ = menu_item(ui, m.strings.tr("Copy Line Up", "Zeile nach oben kopieren"), m.strings.tr("CTRL+SHIFT+ALT+↑", "STRG+UMSCHALT+ALT+↑"));
                        let _ = menu_item(ui, m.strings.tr("Copy Line Down", "Zeile nach unten kopieren"), m.strings.tr("CTRL+SHIFT+ALT+↓", "STRG+UMSCHALT+ALT+↓"));
                        let _ = menu_item(ui, m.strings.tr("Move Line Up", "Zeile nach oben verschieben"), "ALT+↑");
                        let _ = menu_item(ui, m.strings.tr("Move Line Down", "Zeile nach unten verschieben"), "ALT+↓");
                        let _ = menu_item(ui, m.strings.tr("Duplicate Selection", "Auswahl duplizieren"), "");
                    });
                    // ANZEIGEN
                    ui.menu_button(RichText::new(m.strings.tr("View", "Anzeigen")).color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(270.0);
                        if menu_item(ui, m.strings.tr("Command Palette...", "Befehlspalette..."), m.strings.tr("CTRL+SHIFT+P", "STRG+UMSCHALT+P")) {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, "Explorer", m.strings.tr("CTRL+SHIFT+E", "STRG+UMSCHALT+E")) {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Explorer;
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Extensions", "Erweiterungen"), m.strings.tr("CTRL+SHIFT+X", "STRG+UMSCHALT+X")) {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Extensions;
                            if !m.ext_initial_loaded {
                                m.ext_initial_loaded = true;
                                controller::search_openvsx(m);
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, m.strings.tr("Problems", "Probleme"), m.strings.tr("CTRL+SHIFT+M", "STRG+UMSCHALT+M")) {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Problems;
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Output", "Ausgabe"), m.strings.tr("CTRL+K CTRL+H", "STRG+K STRG+H")) {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Output;
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Debug Console", "Debugging-Konsole"), m.strings.tr("CTRL+SHIFT+Y", "STRG+UMSCHALT+Y")) {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::DebugConsole;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Terminal / Panel", m.strings.tr("CTRL+J", "STRG+J")) {
                            m.show_bottom_panel = !m.show_bottom_panel;
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Agent Chat", "Agent-Chat"), m.strings.tr("CTRL+ALT+I", "STRG+ALT+I")) {
                            m.show_right_chat = !m.show_right_chat;
                            ui.close_menu();
                        }
                    });
                    // GEHE ZU
                    ui.menu_button(RichText::new(m.strings.tr("Go", "Gehe zu")).color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        if menu_item(ui, m.strings.tr("Go to File...", "Gehe zu Datei..."), m.strings.tr("CTRL+P", "STRG+P")) {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, m.strings.tr("Go to Line/Column...", "Gehe zu Zeile/Spalte..."), m.strings.tr("CTRL+G", "STRG+G")) {
                            m.show_goto_line = true;
                            ui.close_menu();
                        }
                        let _ = menu_item(ui, m.strings.tr("Go to Definition", "Gehe zu Definition"), "F12");
                        let _ = menu_item(ui, m.strings.tr("Next Problem", "Nächstes Problem"), "F8");
                    });
                    // ÜBERLAUFMENÜ "..."
                    ui.menu_button(RichText::new("...").color(TEXT_BRIGHT).size(12.5), |ui| {
                        if ui.button(m.strings.run_debug()).clicked() {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::DebugConsole;
                            ui.close_menu();
                        }
                        if ui.button(m.strings.new_terminal()).clicked() {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            ui.close_menu();
                        }
                        if ui.button(m.strings.help_about()).clicked() {
                            m.show_about = true;
                            m.status_message = "CodeCraft v0.1.0 (MVC / Agent-First)".into();
                            ui.close_menu();
                        }
                    });
                });

                cols[1].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let w = (ui.available_width() - 8.0).max(120.0);
                    ui.add_sized([w, 22.0], egui::TextEdit::singleline(&mut m.top_search).hint_text(m.strings.tr("Search (Ctrl+Shift+P)", "Suchen (Strg+Umschalt+P)")));
                });

                cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if layout_icon(ui, m.show_right_chat, 2, m.strings.tr("Agent Chat (Ctrl+Alt+I)", "Agent-Chat (Strg+Alt+I)")) {
                        m.show_right_chat = !m.show_right_chat;
                    }
                    if layout_icon(ui, m.show_bottom_panel, 1, m.strings.tr("Toggle Panel (Ctrl+J)", "Panel umschalten (Strg+J)")) {
                        m.show_bottom_panel = !m.show_bottom_panel;
                    }
                    if layout_icon(ui, m.show_left_sidebar, 0, m.strings.tr("Toggle Primary Side Bar (Ctrl+B)", "Linke Seitenleiste (Strg+B)")) {
                        m.show_left_sidebar = !m.show_left_sidebar;
                    }
                });
            });
        });

    // 2. STATUSLEISTE
}
