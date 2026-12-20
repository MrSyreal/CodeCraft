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




fn vs_nav_arrow(ui: &mut egui::Ui, left: bool, enabled: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(56, 60, 68));
    }
    let col = if enabled { Color32::from_rgb(204, 208, 214) } else { Color32::from_rgb(86, 92, 102) };
    let stroke = Stroke::new(1.4_f32, col);
    let c = rect.center();
    let p = ui.painter();
    if left {
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x - 5.0, c.y)], stroke);
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x - 1.0, c.y - 4.0)], stroke);
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x - 1.0, c.y + 4.0)], stroke);
    } else {
        p.line_segment([egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)], stroke);
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x + 1.0, c.y - 4.0)], stroke);
        p.line_segment([egui::pos2(c.x + 5.0, c.y), egui::pos2(c.x + 1.0, c.y + 4.0)], stroke);
    }
    resp.on_hover_text(tooltip).clicked() && enabled
}

fn vs_agent_button(ui: &mut egui::Ui, active: bool, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(56, 60, 68));
    }
    let col = if active { Color32::from_rgb(125, 190, 255) } else { Color32::from_rgb(204, 208, 214) };
    let stroke = Stroke::new(1.25_f32, col);
    let p = ui.painter();
    let c = rect.center();
    let bubble = egui::Rect::from_center_size(egui::pos2(c.x - 1.5, c.y - 0.5), egui::vec2(11.0, 8.5));
    p.rect_stroke(bubble, Rounding::same(2.0), stroke);
    p.line_segment([egui::pos2(bubble.left() + 2.5, bubble.bottom()), egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0)], stroke);
    p.line_segment([egui::pos2(bubble.left() + 1.0, bubble.bottom() + 3.0), egui::pos2(bubble.left() + 5.5, bubble.bottom())], stroke);
    // Kleiner KI-Funke oben rechts
    let sp = egui::pos2(bubble.right() + 1.5, bubble.top() - 1.0);
    let sp_stroke = Stroke::new(1.2_f32, if active { Color32::from_rgb(125, 190, 255) } else { Color32::from_rgb(170, 195, 225) });
    p.line_segment([egui::pos2(sp.x - 2.3, sp.y), egui::pos2(sp.x + 2.3, sp.y)], sp_stroke);
    p.line_segment([egui::pos2(sp.x, sp.y - 2.3), egui::pos2(sp.x, sp.y + 2.3)], sp_stroke);
    resp.on_hover_text(tooltip).clicked()
}

fn vs_chevron_button(ui: &mut egui::Ui, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(3.0), Color32::from_rgb(56, 60, 68));
    }
    let c = rect.center();
    let stroke = Stroke::new(1.3_f32, Color32::from_rgb(180, 185, 194));
    ui.painter().line_segment([egui::pos2(c.x - 3.5, c.y - 1.5), egui::pos2(c.x, c.y + 2.0)], stroke);
    ui.painter().line_segment([egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 3.5, c.y - 1.5)], stroke);
    resp.on_hover_text(tooltip)
}

fn vs_layout_customize_button(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(4.0), Color32::from_rgb(56, 60, 68));
    }
    let col = Color32::from_rgb(190, 195, 204);
    let stroke = Stroke::new(1.2_f32, col);
    let c = rect.center();
    let p = ui.painter();
    // 4-Felder-Icon (Customize Layout wie in VS Code)
    let r1 = egui::Rect::from_min_size(egui::pos2(c.x - 6.0, c.y - 5.5), egui::vec2(5.0, 11.0));
    let r2 = egui::Rect::from_min_size(egui::pos2(c.x + 1.0, c.y - 5.5), egui::vec2(5.0, 5.0));
    let r3 = egui::Rect::from_min_size(egui::pos2(c.x + 1.0, c.y + 1.0), egui::vec2(5.0, 4.5));
    p.rect_stroke(r1, Rounding::same(1.0), stroke);
    p.rect_stroke(r2, Rounding::same(1.0), stroke);
    p.rect_stroke(r3, Rounding::same(1.0), stroke);

    let popup_id = ui.make_persistent_id("vs_customize_layout_popup");
    let resp = resp.on_hover_text(m.strings.tr("Customize Layout...", "Layout anpassen..."));
    if resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    }
    egui::popup_below_widget(ui, popup_id, &resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(210.0);
        ui.checkbox(&mut m.show_left_sidebar, m.strings.tr("Primary Side Bar", "Primäre Seitenleiste"));
        ui.checkbox(&mut m.show_bottom_panel, m.strings.tr("Panel (Terminal / Problems)", "Panel (Terminal / Probleme)"));
        ui.checkbox(&mut m.show_right_chat, m.strings.tr("Secondary Side Bar (AI Chat)", "Sekundäre Seitenleiste (KI-Chat)"));
        ui.separator();
        if ui.button(m.strings.tr("Split Editor Right", "Editor rechts teilen")).clicked() {
            m.split_group_right(m.active_group);
        }
    });
}

fn focus_tab_across_groups(m: &mut CodeCraftModel, t_idx: usize) {
    if t_idx >= m.tabs.len() {
        return;
    }
    m.active_tab = t_idx;
    m.welcome_active = false;
    m.ensure_groups();
    for (g_i, g) in m.groups.iter_mut().enumerate() {
        if let Some(pos) = g.tabs.iter().position(|&t| t == t_idx) {
            g.active_tab = pos;
            m.active_group = g_i;
            return;
        }
    }
    let g_i = m.active_group.min(m.groups.len().saturating_sub(1));
    let g = &mut m.groups[g_i];
    g.tabs.push(t_idx);
    g.active_tab = g.tabs.len() - 1;
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::TopBottomPanel::top("top_bar")
        .exact_height(34.0)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(8.0, 4.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            // VS-Code-Optik: rahmenlose Menü-Buttons mit dezentem Hover-Highlight
            ui.visuals_mut().button_frame = false;
            ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(56, 60, 68);
            ui.visuals_mut().widgets.hovered.rounding = Rounding::same(4.0);
            ui.visuals_mut().widgets.active.weak_bg_fill = Color32::from_rgb(66, 72, 82);
            ui.visuals_mut().widgets.active.rounding = Rounding::same(4.0);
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

                // --- VS Code Command Center (Zurück/Vor + Pill-Suchleiste + Agent-Button) ---
                cols[1].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let current_tab = m.groups
                        .get(m.active_group)
                        .and_then(|g| g.tabs.get(g.active_tab).copied())
                        .unwrap_or(m.active_tab);

                    if !m.tabs.is_empty() && !m.welcome_active && m.nav_history.get(m.nav_pos) != Some(&current_tab) {
                        if m.nav_pos + 1 < m.nav_history.len() {
                            m.nav_history.truncate(m.nav_pos + 1);
                        }
                        m.nav_history.push(current_tab);
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let can_back = m.nav_pos > 0;
                    let can_fwd = m.nav_pos + 1 < m.nav_history.len();

                    if vs_nav_arrow(ui, true, can_back, m.strings.tr("Go Back (Alt+Left)", "Zurück (Alt+Links)")) {
                        m.nav_pos -= 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }
                    if vs_nav_arrow(ui, false, can_fwd, m.strings.tr("Go Forward (Alt+Right)", "Vorwärts (Alt+Rechts)")) {
                        m.nav_pos += 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }

                    ui.add_space(4.0);

                    // Einheitlicher VS-Code-Pill-Container (Suchfeld + | + Agent-Icon + Chevron)
                    let pill_w = (ui.available_width() - 8.0).max(200.0);
                    let mut search_rect = egui::Rect::NOTHING;

                    egui::Frame::none()
                        .fill(Color32::from_rgb(34, 37, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 71, 80)))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 1.5))
                        .show(ui, |ui| {
                            ui.set_width(pill_w);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                let text_w = (pill_w - 64.0).max(110.0);
                                let ws_hint = m.workspace_root
                                    .as_ref()
                                    .and_then(|p| p.file_name())
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| {
                                        m.strings.tr(
                                            "Search files (: line, @ symbol, > cmd)",
                                            "Dateien suchen (: Zeile, @ Symbol, > Befehl)",
                                        ).to_string()
                                    });

                                let search_resp = ui.add_sized(
                                    [text_w, 20.0],
                                    egui::TextEdit::singleline(&mut m.command_center_query)
                                        .frame(false)
                                        .hint_text(ws_hint),
                                );
                                search_rect = search_resp.rect;

                                if search_resp.gained_focus() || search_resp.changed() {
                                    m.command_center_open = true;
                                }

                                // Vertikaler Trennstrich wie in VS Code
                                let (div_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 16.0), egui::Sense::hover());
                                ui.painter().line_segment(
                                    [egui::pos2(div_rect.center().x, div_rect.top() + 1.0), egui::pos2(div_rect.center().x, div_rect.bottom() - 1.0)],
                                    Stroke::new(1.0_f32, Color32::from_rgb(72, 77, 86)),
                                );

                                // KI-Agenten-Toggle (Vektor-Icon)
                                if vs_agent_button(
                                    ui,
                                    m.show_right_chat,
                                    m.strings.tr("Toggle AI Agent Chat", "KI-Agenten-Chat umschalten"),
                                ) {
                                    m.show_right_chat = !m.show_right_chat;
                                }

                                // Vektor-Chevron mit Dropdown-Menü
                                let chev_resp = vs_chevron_button(
                                    ui,
                                    m.strings.tr("Agent & Quick Actions", "Agent & Schnellaktionen"),
                                );
                                let chev_popup = ui.make_persistent_id("vs_agent_chevron_popup");
                                if chev_resp.clicked() {
                                    ui.memory_mut(|mem| mem.toggle_popup(chev_popup));
                                }
                                egui::popup_below_widget(ui, chev_popup, &chev_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                                    ui.set_min_width(190.0);
                                    if ui.button(m.strings.tr("Open Agent Chat", "Agenten-Chat öffnen")).clicked() {
                                        m.show_right_chat = true;
                                    }
                                    if ui.button(m.strings.tr("Command Palette (>)", "Befehlspalette (>)")).clicked() {
                                        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                                    }
                                    if ui.button(m.strings.tr("Search in Workspace (%)", "Im Workspace suchen (%)")).clicked() {
                                        m.show_left_sidebar = true;
                                        m.sidebar_mode = SidebarMode::Search;
                                    }
                                });
                            });
                        });

                    // VS-Code Quick-Pick Dropdown direkt unter der Pill-Suchleiste
                    if m.command_center_open {
                        let popup_pos = egui::pos2(search_rect.left() - 8.0, search_rect.bottom() + 6.0);
                        egui::Area::new(egui::Id::new("command_center_popup"))
                            .fixed_pos(popup_pos)
                            .order(egui::Order::Foreground)
                            .show(ctx, |ui| {
                                egui::Frame::popup(ui.style())
                                    .fill(Color32::from_rgb(31, 34, 39))
                                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 71, 80)))
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(Margin::same(6.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(pill_w.max(420.0));
                                        let q = m.command_center_query.trim().to_string();

                                        // Modus "@": Symbole im aktuellen Editor auflisten
                                        if let Some(sym_filter) = q.strip_prefix('@') {
                                            ui.label(RichText::new(m.strings.tr("Symbols in Active Editor", "Symbole im aktiven Editor")).size(10.5).color(TEXT_MUTED));
                                            if let Some(tab) = m.tabs.get(current_tab) {
                                                let sf = sym_filter.trim().to_lowercase();
                                                let mut found = 0usize;
                                                for (idx, line) in tab.content.lines().enumerate() {
                                                    let t = line.trim();
                                                    let is_sym = t.starts_with("pub fn ")
                                                        || t.starts_with("fn ")
                                                        || t.starts_with("pub struct ")
                                                        || t.starts_with("struct ")
                                                        || t.starts_with("enum ")
                                                        || t.starts_with("def ")
                                                        || t.starts_with("class ")
                                                        || t.starts_with("function ");
                                                    if is_sym && (sf.is_empty() || t.to_lowercase().contains(&sf)) {
                                                        found += 1;
                                                        let label = format!("{}:{}  {}", m.strings.tr("Line", "Zeile"), idx + 1, t);
                                                        if ui.selectable_label(false, label).clicked() {
                                                            m.status_message = format!("{} {}", m.strings.tr("Symbol at line", "Symbol in Zeile"), idx + 1);
                                                            m.command_center_open = false;
                                                        }
                                                        if found >= 15 {
                                                            break;
                                                        }
                                                    }
                                                }
                                                if found == 0 {
                                                    ui.label(RichText::new(m.strings.tr("No matching symbols", "Keine passenden Symbole")).size(11.0).color(TEXT_MUTED));
                                                }
                                            }
                                        } else {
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
                                                if !q.is_empty() && !q.starts_with('>') && !q.starts_with('%') {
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
                                                            "symbol" => {
                                                                m.command_center_query = "@".to_string();
                                                                return;
                                                            }
                                                            "debug" => {
                                                                m.show_bottom_panel = true;
                                                                m.bottom_tab = BottomTab::Terminal;
                                                            }
                                                            "file" => m.command_center_query.clear(),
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
                                                ui.label(RichText::new(m.strings.tr("Recently Opened", "Zuletzt geöffnet")).size(10.5).color(TEXT_MUTED));
                                                let ql = q.to_lowercase();
                                                let mut pick_tab: Option<usize> = None;
                                                for (idx, t) in m.tabs.iter().enumerate() {
                                                    let name = t.path.as_ref()
                                                        .and_then(|p| p.file_name())
                                                        .map(|n| n.to_string_lossy().to_string())
                                                        .unwrap_or_else(|| t.title.clone());
                                                    if !ql.is_empty() && !name.to_lowercase().contains(&ql) {
                                                        continue;
                                                    }
                                                    if ui.selectable_label(idx == current_tab, name).clicked() {
                                                        pick_tab = Some(idx);
                                                    }
                                                }
                                                if let Some(idx) = pick_tab {
                                                    focus_tab_across_groups(m, idx);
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
                                    vs_layout_customize_button(ui, m);
                });
            });
        });

    // 2. STATUSLEISTE
}
