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

                // --- VS Code Command Center (Zurück/Vor + Suchleiste + Agent-Button) ---
                cols[1].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // Navigations-Historie automatisch aktualisieren
                    if m.nav_history.get(m.nav_pos) != Some(&m.active_tab) && !m.tabs.is_empty() {
                        if m.nav_pos + 1 < m.nav_history.len() {
                            m.nav_history.truncate(m.nav_pos + 1);
                        }
                        m.nav_history.push(m.active_tab);
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let can_back = m.nav_pos > 0;
                    let can_fwd = m.nav_pos + 1 < m.nav_history.len();

                    if ui
                        .add_enabled(can_back, egui::Button::new(RichText::new("←").size(13.0).color(if can_back { TEXT_BRIGHT } else { TEXT_MUTED })).frame(false))
                        .on_hover_text(m.strings.tr("Go Back", "Zurück"))
                        .clicked()
                    {
                        m.nav_pos -= 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            if t_idx < m.tabs.len() {
                                m.active_tab = t_idx;
                                m.welcome_active = false;
                            }
                        }
                    }
                    if ui
                        .add_enabled(can_fwd, egui::Button::new(RichText::new("→").size(13.0).color(if can_fwd { TEXT_BRIGHT } else { TEXT_MUTED })).frame(false))
                        .on_hover_text(m.strings.tr("Go Forward", "Vorwärts"))
                        .clicked()
                    {
                        m.nav_pos += 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            if t_idx < m.tabs.len() {
                                m.active_tab = t_idx;
                                m.welcome_active = false;
                            }
                        }
                    }

                    ui.add_space(4.0);

                    // Zentrale Suchleiste
                    let bar_w = (ui.available_width() - 62.0).max(160.0);
                    let search_resp = ui.add_sized(
                        [bar_w, 22.0],
                        egui::TextEdit::singleline(&mut m.command_center_query)
                            .hint_text(m.strings.tr(
                                "Search files (: line, @ symbol, > cmd)",
                                "Dateien suchen (: Zeile, @ Symbol, > Befehl)",
                            )),
                    );

                    if search_resp.gained_focus() || search_resp.changed() {
                        m.command_center_open = true;
                    }

                    // Agent / Chat Toggle + Modus-Dropdown (wie im VS-Code-Screenshot)
                    if ui
                        .button(RichText::new("💬✨").size(12.5))
                        .on_hover_text(m.strings.tr("Toggle AI Agent Chat", "KI-Agenten-Chat umschalten"))
                        .clicked()
                    {
                        m.show_right_chat = !m.show_right_chat;
                    }
                    ui.menu_button(RichText::new("⌄").size(11.0).color(TEXT_MUTED), |ui| {
                        if ui.button(m.strings.tr("Open Agent Chat", "Agenten-Chat öffnen")).clicked() {
                            m.show_right_chat = true;
                            ui.close_menu();
                        }
                        if ui.button(m.strings.tr("Command Palette (>)", "Befehlspalette (>)")).clicked() {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.close_menu();
                        }
                        if ui.button(m.strings.tr("Search in Workspace (%)", "Im Workspace suchen (%)")).clicked() {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Search;
                            ui.close_menu();
                        }
                    });

                    // VS-Code Quick-Pick Dropdown direkt unter der Suchleiste
                    if m.command_center_open {
                        let popup_pos = egui::pos2(search_resp.rect.left(), search_resp.rect.bottom() + 4.0);
                        egui::Area::new(egui::Id::new("command_center_popup"))
                            .fixed_pos(popup_pos)
                            .order(egui::Order::Foreground)
                            .show(ctx, |ui| {
                                egui::Frame::popup(ui.style())
                                    .fill(BG_CHROME)
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .inner_margin(Margin::same(6.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(bar_w.max(360.0));
                                        let q = m.command_center_query.trim().to_string();

                                        let items: Vec<(&str, &str, &str)> = vec![
                                            (m.strings.tr("Go to File", "Zu Datei wechseln"), "Ctrl+P", "file"),
                                            (m.strings.tr("Show and Run Commands  >", "Befehle anzeigen und ausführen  >"), "Ctrl+Shift+P", "cmd"),
                                            (m.strings.tr("Search for Text  %", "Nach Text suchen  %"), "", "text"),
                                            (m.strings.tr("Open Quick Chat", "Schnellchat öffnen"), "Ctrl+Shift+Alt+L", "chat"),
                                            (m.strings.tr("Go to Symbol in Editor  @", "Gehe zu Symbol im Editor  @"), "Ctrl+Shift+O", "symbol"),
                                            (m.strings.tr("Start Debugging  debug", "Debuggen starten  debug"), "F5", "debug"),
                                            (m.strings.tr("Close Menu", "Schließen"), "Esc", "close"),
                                        ];

                                        for (label, shortcut, action) in items {
                                            if !q.is_empty() && !q.starts_with('>') && !q.starts_with('%') && !q.starts_with('@') {
                                                if !label.to_lowercase().contains(&q.to_lowercase()) && action != "close" {
                                                    continue;
                                                }
                                            }
                                            ui.horizontal(|ui| {
                                                if ui.selectable_label(false, label).clicked() {
                                                    match action {
                                                        "cmd" => controller::execute_command(m, Command::ToggleCommandPalette, ctx),
                                                        "text" => {
                                                            m.show_left_sidebar = true;
                                                            m.sidebar_mode = SidebarMode::Search;
                                                        }
                                                        "chat" => m.show_right_chat = true,
                                                        "debug" => {
                                                            m.show_bottom_panel = true;
                                                            m.bottom_tab = BottomTab::Terminal;
                                                        }
                                                        "file" => m.command_center_query.clear(),
                                                        "close" => {}
                                                        _ => {}
                                                    }
                                                    m.command_center_open = false;
                                                }
                                                if !shortcut.is_empty() {
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        ui.label(RichText::new(shortcut).size(10.5).color(TEXT_MUTED));
                                                    });
                                                }
                                            });
                                        }

                                        if !m.tabs.is_empty() {
                                            ui.separator();
                                            ui.label(RichText::new(m.strings.tr("Open Files", "Zuletzt geöffnet")).size(10.5).color(TEXT_MUTED));
                                            let ql = q.to_lowercase();
                                            for (idx, t) in m.tabs.iter().enumerate() {
                                                let name = t.path.as_ref()
                                                    .and_then(|p| p.file_name())
                                                    .map(|n| n.to_string_lossy().to_string())
                                                    .unwrap_or_else(|| t.title.clone());
                                                if !ql.is_empty() && !name.to_lowercase().contains(&ql) {
                                                    continue;
                                                }
                                                if ui.selectable_label(idx == m.active_tab, name).clicked() {
                                                    m.active_tab = idx;
                                                    m.welcome_active = false;
                                                    m.command_center_open = false;
                                                }
                                            }
                                        }
                                    });
                            });

                        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                            m.command_center_open = false;
                        }
                    }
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
