use crate::agent::AgentRole;
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};
use eframe::egui::{self, Color32, Margin, Pos2, Rect, RichText, Rounding, Stroke, Vec2};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BG_EDITOR: Color32 = Color32::from_rgb(31, 31, 31);
const BG_INPUT: Color32 = Color32::from_rgb(42, 42, 42);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BG_STATUS: Color32 = Color32::from_rgb(24, 24, 24);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_EDITOR;
    visuals.window_fill = Color32::from_rgb(37, 37, 38);
    visuals.extreme_bg_color = BG_INPUT;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(45, 45, 45);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(58, 58, 60);
    visuals.widgets.active.bg_fill = BG_BUTTON_BLUE;
    visuals.selection.bg_fill = Color32::from_rgb(38, 79, 120);
    visuals.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69));
    ctx.set_visuals(visuals);
}

fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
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


fn render_dir_tree(
    ui: &mut egui::Ui,
    dir: &std::path::Path,
    ws_root: &std::path::Path,
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    to_delete: &mut Option<std::path::PathBuf>,
    depth: usize,
) {
    if depth > 6 {
        return;
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<std::path::PathBuf> = read_dir
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name != "target" && name != ".git"
        })
        .collect();

    // Ordner zuerst, danach Dateien alphabetisch
    entries.sort_by(|a, b| {
        b.is_dir()
            .cmp(&a.is_dir())
            .then_with(|| a.file_name().cmp(&b.file_name()))
    });

    for entry in entries {
        let name = entry
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let rel = entry
            .strip_prefix(ws_root)
            .unwrap_or(&entry)
            .to_string_lossy()
            .to_string();

        if entry.is_dir() {
            let id = ui.make_persistent_id(&entry);
            let header = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, depth == 0)
                .show_header(ui, |ui| {
                    let r = ui.label(RichText::new(format!("▸ {}", name)).color(TEXT_BRIGHT).strong());
                    r.context_menu(|ui| {
                        if ui.button("Neue Datei hier...").clicked() {
                            m.fs_dialog_mode = 1;
                            m.fs_dialog_input = format!("{}/", rel);
                            ui.close_menu();
                        }
                        if ui.button("Neuer Ordner hier...").clicked() {
                            m.fs_dialog_mode = 2;
                            m.fs_dialog_input = format!("{}/", rel);
                            ui.close_menu();
                        }
                        if ui.button("Umbenennen").clicked() {
                            m.fs_dialog_mode = 3;
                            m.fs_dialog_target = Some(entry.clone());
                            m.fs_dialog_input = rel.clone();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(RichText::new("Ordner löschen").color(Color32::from_rgb(244, 135, 113))).clicked() {
                            *to_delete = Some(entry.clone());
                            ui.close_menu();
                        }
                    });
                })
                .body(|ui| {
                    render_dir_tree(ui, &entry, ws_root, m, ctx, to_delete, depth + 1);
                });
            let _ = header;
        } else {
            let is_active = m
                .tabs
                .get(m.active_tab)
                .and_then(|t| t.path.as_ref())
                .map(|p| p == &entry)
                .unwrap_or(false)
                && !m.welcome_active;
            let resp = ui.selectable_label(is_active, format!("  {}", name));
            if resp.clicked() {
                controller::execute_command(
                    m,
                    Command::OpenFile {
                        path: entry.to_string_lossy().to_string(),
                    },
                    ctx,
                );
                m.welcome_active = false;
            }
            resp.context_menu(|ui| {
                if ui.button("Öffnen").clicked() {
                    controller::execute_command(
                        m,
                        Command::OpenFile {
                            path: entry.to_string_lossy().to_string(),
                        },
                        ctx,
                    );
                    m.welcome_active = false;
                    ui.close_menu();
                }
                if ui.button("Umbenennen").clicked() {
                    m.fs_dialog_mode = 3;
                    m.fs_dialog_target = Some(entry.clone());
                    m.fs_dialog_input = rel.clone();
                    ui.close_menu();
                }
                if ui.button("Verschieben nach...").clicked() {
                    m.fs_dialog_mode = 4;
                    m.fs_dialog_target = Some(entry.clone());
                    m.fs_dialog_input = rel.clone();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(RichText::new("Löschen").color(Color32::from_rgb(244, 135, 113))).clicked() {
                    *to_delete = Some(entry.clone());
                    ui.close_menu();
                }
            });
        }
    }
}


fn is_image_file(name: &str) -> bool {
    let low = name.to_lowercase();
    low.ends_with(".png")
        || low.ends_with(".jpg")
        || low.ends_with(".jpeg")
        || low.ends_with(".webp")
        || low.ends_with(".gif")
        || low.ends_with(".bmp")
}

fn load_image_texture(ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
    let img = image::open(path).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(path.to_string_lossy(), color_image, egui::TextureOptions::LINEAR))
}

pub fn render(m: &mut CodeCraftModel, ctx: &egui::Context) {
    // Debug-Shortcuts wie in VS Code
    if ctx.input(|i| i.key_pressed(egui::Key::F5) && !i.modifiers.shift) {
        if m.debug.active {
            m.pty.send_line(m.debug.cmd_continue());
        } else if let Some(p) = m.tabs.get(m.active_tab).and_then(|t| t.path.clone()) {
            if let Some((eng, cmds)) = m.debug.start_commands_for_file(&p) {
                m.show_bottom_panel = true;
                m.bottom_tab = BottomTab::Terminal;
                m.debug.engine = eng;
                m.debug.active = true;
                for c in cmds {
                    m.pty.send_line(&c);
                }
            }
        }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F5) && i.modifiers.shift) && m.debug.active {
        m.pty.send_line(m.debug.cmd_stop());
        m.debug.active = false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F10)) && m.debug.active {
        m.pty.send_line(m.debug.cmd_step_over());
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F11) && !i.modifiers.shift) && m.debug.active {
        m.pty.send_line(m.debug.cmd_step_into());
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F11) && i.modifiers.shift) && m.debug.active {
        m.pty.send_line(m.debug.cmd_step_out());
    }

    // Shortcuts für Suchen/Ersetzen, Gehe zu Zeile, Undo/Redo
    if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::F)) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    } else if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F)) {
        m.show_find_bar = true;
    }
    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::H)) {
        m.show_find_bar = true;
    }
    if ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::G)) {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Git;
        m.git.refresh(m.workspace_root.as_deref());
    } else if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::G)) {
        m.show_goto_line = true;
    }
    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Z)) {
        if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.redo_stack.push(tab.content.clone());
            tab.content = prev;
            tab.sync_rope();
        }
    }
    if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Y)) {
        if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
            m.undo_stack.push(tab.content.clone());
            tab.content = next;
            tab.sync_rope();
        }
    }
    // 1. OBERE TITELLEISTE (alle 6 VS-Code-Menüs | Suchleiste | Layout-Icons)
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
                    ui.menu_button(RichText::new("Datei").color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(280.0);
                        if menu_item(ui, "Neue Textdatei", "STRG+N") {
                            controller::execute_command(m, Command::NewTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, "Datei öffnen...", "STRG+O") {
                            controller::open_single_file(m, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, "Ordner öffnen...", "STRG+K STRG+O") {
                            controller::execute_command(m, Command::OpenFolder, ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, "Speichern", "STRG+S") {
                            controller::execute_command(m, Command::SaveActiveTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, "agents.json neu laden", "") {
                            controller::reload_agents_config(m);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, "Editor schließen", "STRG+W") {
                            controller::execute_command(m, Command::CloseActiveTab, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, "Beenden", "STRG+Q") {
                            controller::execute_command(m, Command::Quit, ctx);
                        }
                    });
                    // BEARBEITEN
                    ui.menu_button(RichText::new("Bearbeiten").color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        if menu_item(ui, "Rückgängig", "STRG+Z") {
                            if let (Some(prev), Some(tab)) = (m.undo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
                                m.redo_stack.push(tab.content.clone());
                                tab.content = prev;
                                tab.sync_rope();
                            }
                            ui.close_menu();
                        }
                        if menu_item(ui, "Wiederholen", "STRG+Y") {
                            if let (Some(next), Some(tab)) = (m.redo_stack.pop(), m.tabs.get_mut(m.active_tab)) {
                                m.undo_stack.push(tab.content.clone());
                                tab.content = next;
                                tab.sync_rope();
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        let _ = menu_item(ui, "Ausschneiden", "STRG+X");
                        let _ = menu_item(ui, "Kopieren", "STRG+C");
                        let _ = menu_item(ui, "Einfügen", "STRG+V");
                        ui.separator();
                        if menu_item(ui, "Suchen", "STRG+F") {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Search;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Ersetzen", "STRG+H") {
                            m.show_find_bar = true;
                            ui.close_menu();
                        }
                    });
                    // AUSWAHL
                    ui.menu_button(RichText::new("Auswahl").color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        let _ = menu_item(ui, "Alles auswählen", "STRG+A");
                        let _ = menu_item(ui, "Zeile nach oben kopieren", "STRG+UMSCHALT+ALT+↑");
                        let _ = menu_item(ui, "Zeile nach unten kopieren", "STRG+UMSCHALT+ALT+↓");
                        let _ = menu_item(ui, "Zeile nach oben verschieben", "ALT+↑");
                        let _ = menu_item(ui, "Zeile nach unten verschieben", "ALT+↓");
                        let _ = menu_item(ui, "Auswahl duplizieren", "");
                    });
                    // ANZEIGEN
                    ui.menu_button(RichText::new("Anzeigen").color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(270.0);
                        if menu_item(ui, "Befehlspalette...", "STRG+UMSCHALT+P") {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, "Explorer", "STRG+UMSCHALT+E") {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Explorer;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Erweiterungen", "STRG+UMSCHALT+X") {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Extensions;
                            if !m.ext_initial_loaded {
                                m.ext_initial_loaded = true;
                                controller::search_openvsx(m);
                            }
                            ui.close_menu();
                        }
                        ui.separator();
                        if menu_item(ui, "Probleme", "STRG+UMSCHALT+M") {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Problems;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Ausgabe", "STRG+K STRG+H") {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Output;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Debugging-Konsole", "STRG+UMSCHALT+Y") {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::DebugConsole;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Terminal / Panel", "STRG+J") {
                            m.show_bottom_panel = !m.show_bottom_panel;
                            ui.close_menu();
                        }
                        if menu_item(ui, "Agent-Chat", "STRG+ALT+I") {
                            m.show_right_chat = !m.show_right_chat;
                            ui.close_menu();
                        }
                    });
                    // GEHE ZU
                    ui.menu_button(RichText::new("Gehe zu").color(TEXT_BRIGHT).size(12.5), |ui| {
                        ui.set_min_width(260.0);
                        if menu_item(ui, "Gehe zu Datei...", "STRG+P") {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.close_menu();
                        }
                        if menu_item(ui, "Gehe zu Zeile/Spalte...", "STRG+G") {
                            m.show_goto_line = true;
                            ui.close_menu();
                        }
                        let _ = menu_item(ui, "Gehe zu Definition", "F12");
                        let _ = menu_item(ui, "Nächstes Problem", "F8");
                    });
                    // ÜBERLAUFMENÜ "..."
                    ui.menu_button(RichText::new("...").color(TEXT_BRIGHT).size(12.5), |ui| {
                        if ui.button("Ausführen / Debuggen").clicked() {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::DebugConsole;
                            ui.close_menu();
                        }
                        if ui.button("Neues Terminal").clicked() {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            ui.close_menu();
                        }
                        if ui.button("Hilfe / Über CodeCraft").clicked() {
                            m.show_about = true;
                            m.status_message = "CodeCraft v0.1.0 (MVC / Agent-First)".into();
                            ui.close_menu();
                        }
                    });
                });

                cols[1].with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let w = (ui.available_width() - 8.0).max(120.0);
                    ui.add_sized([w, 22.0], egui::TextEdit::singleline(&mut m.top_search).hint_text("Suchen (Strg+Umschalt+P)"));
                });

                cols[2].with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if layout_icon(ui, m.show_right_chat, 2, "Agent-Chat (Strg+Alt+I)") {
                        m.show_right_chat = !m.show_right_chat;
                    }
                    if layout_icon(ui, m.show_bottom_panel, 1, "Panel umschalten (Strg+J)") {
                        m.show_bottom_panel = !m.show_bottom_panel;
                    }
                    if layout_icon(ui, m.show_left_sidebar, 0, "Linke Seitenleiste (Strg+B)") {
                        m.show_left_sidebar = !m.show_left_sidebar;
                    }
                });
            });
        });

    // 2. STATUSLEISTE
    egui::TopBottomPanel::bottom("status_bar")
        .exact_height(22.0)
        .frame(egui::Frame::none().fill(BG_STATUS).inner_margin(Margin::symmetric(10.0, 2.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("><").color(TEXT_BRIGHT).size(11.5));
                ui.add_space(8.0);
                if !m.git.branch.is_empty() {
                    ui.label(RichText::new(format!("⎇ {}", m.git.branch)).color(ACCENT_BLUE).size(11.5));
                    ui.add_space(10.0);
                }
                ui.label(RichText::new(&m.status_message).color(TEXT_BRIGHT).size(11.5));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let cfg = m.agents_config.for_role(&m.active_role);
                    ui.label(RichText::new(format!("{} · {}", m.active_role.label(), cfg.model)).color(ACCENT_BLUE).size(11.0));
                });
            });
        });

    // 3. ACTIVITY BAR
    egui::SidePanel::left("activity_bar")
        .exact_width(48.0)
        .resizable(false)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(0.0, 6.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                for (mode, tip) in [
                    (SidebarMode::Explorer, "Explorer"),
                    (SidebarMode::Search, "Suchen"),
                    (SidebarMode::Git, "Git"),
                    (SidebarMode::Debug, "Debuggen"),
                    (SidebarMode::Extensions, "Erweiterungen (Open VSX)"),
                    (SidebarMode::Testing, "Testen"),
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
        });

    // 4. RECHTE SIDEBAR: AGENT-STEUERUNG
    if m.show_right_chat {
        egui::SidePanel::right("chat_panel")
            .default_width(330.0)
            .resizable(true)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Chat").strong().size(13.0).color(TEXT_BRIGHT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("↻").on_hover_text("agents.json neu laden").clicked() {
                            controller::reload_agents_config(m);
                        }
                        if ui.small_button("⚙").on_hover_text("agents.json im Editor öffnen").clicked() {
                            controller::open_doc_file(m, "agents.json");
                        }
                        if ui.small_button("API").on_hover_text("API-Provider & Keys verwalten").clicked() {
                            m.show_api_dialog = !m.show_api_dialog;
                        }
                        if ui.small_button("+").on_hover_text("Neue Chat-Sitzung starten").clicked() {
                            m.chat_history.clear();
                            m.pending_action = None;
                            m.workflow_stage = 1;
                            m.status_message = "Neue Chat-Sitzung gestartet.".into();
                        }
                    });
                });
                // Aktiver Provider + Kontext-Chip im VS-Code-Stil
                ui.horizontal(|ui| {
                    if let Some(p) = m.llm_profiles.get(m.active_llm_profile) {
                        let info = format!("{} · {} ({})", p.kind_badge(), p.model, p.base_url);
                        if m.active_endpoint_info != info {
                            m.active_endpoint_info = info;
                        }
                        ui.label(
                            RichText::new(format!("[{}] {}", p.kind_badge(), p.name))
                                .size(10.5)
                                .color(ACCENT_BLUE),
                        )
                        .on_hover_text(&m.active_endpoint_info);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let tab_label = m
                            .tabs
                            .get(m.active_tab)
                            .map(|t| t.title.clone())
                            .unwrap_or_else(|| "Keine Datei".into());
                        ui.checkbox(
                            &mut m.attach_active_tab,
                            RichText::new(format!("📎 {}", tab_label)).size(10.0).color(TEXT_MUTED),
                        )
                        .on_hover_text("Aktive Datei als Kontext anhängen");
                    });
                });
                // Schnellwahl für LLM-Provider (Ollama / OpenRouter / OpenAI / Gemini / Claude)
                egui::ComboBox::from_id_salt("llm_provider_combo")
                    .selected_text(
                        m.llm_profiles
                            .get(m.active_llm_profile)
                            .map(|p| format!("{} — {}", p.name, p.model))
                            .unwrap_or_else(|| "Provider wählen".into()),
                    )
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        let mut any_ready = false;
                        for (i, p) in m.llm_profiles.iter().enumerate() {
                            if !p.is_ready() {
                                continue;
                            }
                            any_ready = true;
                            let label = format!("[{}] {} ({})", p.kind_badge(), p.name, p.model);
                            ui.selectable_value(&mut m.active_llm_profile, i, label);
                        }
                        if !any_ready {
                            ui.label(RichText::new("Keine einsatzbereiten Profile.").color(TEXT_MUTED));
                        }
                    });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let stages = [
                        (1u8, AgentRole::Planner, "1. Planner"),
                        (2u8, AgentRole::Coder, "2. Coder"),
                        (3u8, AgentRole::Reviewer, "3. Reviewer"),
                    ];
                    for (idx, role, label) in stages {
                        let color = if m.workflow_stage == idx {
                            ACCENT_BLUE
                        } else if m.workflow_stage > idx {
                            Color32::from_rgb(78, 180, 110)
                        } else {
                            Color32::from_rgb(55, 55, 58)
                        };
                        let text_col = if m.workflow_stage >= idx { Color32::WHITE } else { TEXT_MUTED };
                        let btn = egui::Button::new(RichText::new(label).size(11.0).color(text_col))
                            .fill(color)
                            .rounding(Rounding::same(3.0));
                        if ui.add(btn).clicked() {
                            m.active_role = role;
                        }
                        if idx < 3 {
                            ui.label(RichText::new("→").color(TEXT_MUTED));
                        }
                    }
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Modus:").size(11.0).color(TEXT_MUTED));
                    let modes = [
                        (0u8, "Fragen", "Vor jeder Tool-Aktion nachfragen"),
                        (1u8, "Smart", "Lesen automatisch, bei Änderungen fragen"),
                        (2u8, "Auto", "Vollautomatisch (Autopilot)"),
                    ];
                    for (val, label, tip) in modes {
                        let active = m.agent_mode == val;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(11.0)
                                .color(if active { Color32::WHITE } else { TEXT_MUTED }),
                        )
                        .fill(if active { ACCENT_BLUE } else { Color32::from_rgb(42, 44, 50) })
                        .rounding(Rounding::same(3.0));
                        if ui.add(btn).on_hover_text(tip).clicked() {
                            m.agent_mode = val;
                            m.auto_pilot = val == 2;
                        }
                    }
                });
                let cfg = m.agents_config.for_role(&m.active_role);
                let host_info = if cfg.model == "auto" && cfg.server == "auto" {
                    "Auto-Discovery aktiv".to_string()
                } else {
                    format!("{} @ {}", cfg.model, cfg.server)
                };
                ui.label(RichText::new(host_info).size(10.5).color(TEXT_MUTED));
                ui.separator();

                let reserved = if m.pending_action.is_some() { 195.0 } else { 90.0 };
                let chat_h = (ui.available_height() - reserved).max(60.0);
                egui::ScrollArea::vertical().max_height(chat_h).stick_to_bottom(true).show(ui, |ui| {
                    for msg in &m.chat_history {
                        let col = match msg.role.as_str() {
                            "Du" => TEXT_BRIGHT,
                            "Fehler" => Color32::from_rgb(244, 135, 113),
                            "Tool-Ergebnis" => Color32::from_rgb(137, 209, 133),
                            _ => ACCENT_BLUE,
                        };
                        ui.label(RichText::new(format!("{}:", msg.role)).size(11.0).color(col).strong());
                        ui.label(RichText::new(&msg.text).size(12.0).color(TEXT_BRIGHT));
                        ui.add_space(6.0);
                    }
                    if m.agent_busy {
                        ui.label(RichText::new("Agent arbeitet...").italics().color(TEXT_MUTED));
                    }
                });

                let mut do_approve = false;
                let mut do_reject = false;
                if let Some(pa) = &m.pending_action {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(38, 44, 54))
                        .stroke(Stroke::new(1.2_f32, ACCENT_BLUE))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(format!("Tool-Anfrage: {}", pa.call.tool)).strong().color(Color32::WHITE));
                            ui.label(RichText::new(&pa.thought).size(11.0).color(TEXT_BRIGHT));
                            if pa.call.tool == "write_file" {
                                let rel = pa.call.args["path"].as_str().unwrap_or("");
                                let new_content = pa.call.args["content"].as_str().unwrap_or("");
                                let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                let old_content = std::fs::read_to_string(ws.join(rel)).unwrap_or_default();
                                ui.label(RichText::new(format!("Diff für {}:", rel)).size(11.0).color(ACCENT_BLUE));
                                egui::ScrollArea::vertical().id_salt("diff_card").max_height(140.0).show(ui, |ui| {
                                    for d in crate::diff::compute_diff(&old_content, new_content) {
                                        let col = match d.sign {
                                            '+' => Color32::from_rgb(137, 209, 133),
                                            '-' => Color32::from_rgb(244, 135, 113),
                                            _ => TEXT_MUTED,
                                        };
                                        ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                                    }
                                });
                            } else {
                                ui.monospace(RichText::new(pa.call.args.to_string()).size(10.5).color(TEXT_MUTED));
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new(RichText::new("Ausführen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                    do_approve = true;
                                }
                                if ui.button("Ablehnen").clicked() {
                                    do_reject = true;
                                }
                            });
                        });
                    ui.add_space(4.0);
                }
                let mut run_install: Option<String> = None;
                let mut dismiss_install = false;
                if let Some(sug) = &m.install_suggestion {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(48, 38, 28))
                        .stroke(Stroke::new(1.2_f32, Color32::from_rgb(220, 150, 60)))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&sug.label).strong().color(Color32::WHITE));
                            ui.monospace(RichText::new(&sug.command).size(10.5).color(TEXT_BRIGHT));
                            ui.horizontal(|ui| {
                                if ui.add(egui::Button::new(RichText::new("Jetzt installieren").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                    run_install = Some(sug.command.clone());
                                }
                                if ui.button("Überspringen").clicked() {
                                    dismiss_install = true;
                                }
                            });
                        });
                }
                if let Some(cmd) = run_install {
                    m.show_bottom_panel = true;
                    m.bottom_tab = BottomTab::Terminal;
                    m.pty.send_line(&cmd);
                    m.install_suggestion = None;
                } else if dismiss_install {
                    m.install_suggestion = None;
                }

                if do_approve {
                    controller::approve_pending_action(m);
                } else if do_reject {
                    controller::reject_pending_action(m);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(!m.agent_busy, egui::Button::new(RichText::new("Senden").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                .clicked()
                            {
                                controller::send_agent_message(m, None);
                            }
                        });
                    });
                    let r = ui.add_sized([ui.available_width(), 44.0], egui::TextEdit::multiline(&mut m.chat_input).hint_text("Aufgabe an den Agenten..."));
                    if r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                        controller::send_agent_message(m, None);
                    }
                });
            });
    }

    // 5. LINKE SIDEBAR
    if m.show_left_sidebar {
        egui::SidePanel::left("left_sidebar")
            .default_width(250.0)
            .resizable(true)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| match m.sidebar_mode {
                SidebarMode::Explorer => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Explorer").size(12.5).color(TEXT_BRIGHT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if m.workspace_root.is_some() {
                                if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                    m.git.refresh(m.workspace_root.as_deref());
                                }
                            }
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .id_salt("explorer_full_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // ── Sektion 1: Geöffneter Ordner / Kein Ordner ──
                            let folder_title = match &m.workspace_root {
                                None => "Es Ist Kein Ordner Geöffnet.".to_string(),
                                Some(ws) => ws
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_uppercase())
                                    .unwrap_or_else(|| "ORDNER".into()),
                            };
                            egui::CollapsingHeader::new(RichText::new(folder_title).size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    match m.workspace_root.clone() {
                                        None => {
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new("Sie haben noch keinen Ordner geöffnet.")
                                                        .size(11.5)
                                                        .color(TEXT_BRIGHT),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(8.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new("Ordner öffnen").color(Color32::WHITE))
                                                        .fill(BG_BUTTON_BLUE),
                                                )
                                                .clicked()
                                            {
                                                controller::execute_command(m, Command::OpenFolder, ctx);
                                            }
                                            ui.add_space(8.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new("Sie können ein Repository lokal klonen.")
                                                        .size(11.5)
                                                        .color(TEXT_MUTED),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(6.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new("Repository klonen").color(Color32::WHITE))
                                                        .fill(BG_BUTTON_BLUE),
                                                )
                                                .clicked()
                                            {
                                                m.git.show_clone_dialog = true;
                                            }
                                        }
                                        Some(ws) => {
                                            if let Ok(read_dir) = std::fs::read_dir(&ws) {
                                                let _ = read_dir;
                                                let ws_root = ws.clone();
                                                let mut to_delete: Option<std::path::PathBuf> = None;
                                                render_dir_tree(ui, &ws_root, &ws_root, m, ctx, &mut to_delete, 0);
                                                if let Some(target) = to_delete {
                                                    controller::delete_path(m, &target);
                                                }
                                            }
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 2: Gliederung (Outline der aktiven Datei) ──
                            egui::CollapsingHeader::new(RichText::new("Gliederung").size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_text = m
                                        .tabs
                                        .get(m.active_tab)
                                        .map(|t| t.content.clone())
                                        .unwrap_or_default();
                                    let mut symbols = Vec::new();
                                    for (idx, line) in active_text.lines().enumerate() {
                                        let tr = line.trim();
                                        let is_sym = tr.starts_with("fn ")
                                            || tr.starts_with("pub fn ")
                                            || tr.starts_with("struct ")
                                            || tr.starts_with("pub struct ")
                                            || tr.starts_with("enum ")
                                            || tr.starts_with("pub enum ")
                                            || tr.starts_with("impl ")
                                            || tr.starts_with("def ")
                                            || tr.starts_with("class ")
                                            || tr.starts_with("# ");
                                        if is_sym {
                                            symbols.push((idx + 1, tr.chars().take(48).collect::<String>()));
                                        }
                                    }
                                    if symbols.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new("Der aktive Editor kann keine Gliederungsinformationen angeben.")
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            )
                                            .wrap(),
                                        );
                                    } else {
                                        for (line_no, sym) in symbols {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!("{:>3}: {}", line_no, sym))
                                                        .size(11.0)
                                                        .color(TEXT_BRIGHT),
                                                )
                                                .truncate(),
                                            );
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 3: Zeitachse (Git-Verlauf der aktiven Datei) ──
                            egui::CollapsingHeader::new(RichText::new("Zeitachse").size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
                                    if let (Some(_ws), Some(file)) = (m.workspace_root.as_deref(), active_path) {
                                        if ui.small_button("↻ Verlauf laden (Terminal)").clicked() {
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.pty.send_line(&format!("git log -n 10 --oneline -- \"{}\"", file.display()));
                                        }
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new("Der aktive Editor kann keine Zeitachseninformationen bereitstellen.")
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            )
                                            .wrap(),
                                        );
                                    }
                                });
                        });
                }
                SidebarMode::Search => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Suchen").size(12.5).color(TEXT_BRIGHT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text("Suche leeren").clicked() {
                                m.search.clear();
                            }
                            if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                m.search.run_workspace(m.workspace_root.as_deref());
                            }
                        });
                    });
                    ui.separator();

                    // Suchen-Zeile mit Aa / ab / .*
                    ui.horizontal(|ui| {
                        let toggle = if m.search.show_replace { "⌄" } else { "›" };
                        if ui.small_button(toggle).on_hover_text("Ersetzen ein-/ausklappen").clicked() {
                            m.search.show_replace = !m.search.show_replace;
                        }
                        let resp = ui.add_sized(
                            [(ui.available_width() - 92.0).max(80.0), 22.0],
                            egui::TextEdit::singleline(&mut m.search.query).hint_text("Suchen"),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.match_case, "Aa").on_hover_text("Groß-/Kleinschreibung beachten").clicked() {
                            m.search.match_case = !m.search.match_case;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.whole_word, "ab").on_hover_text("Ganzes Wort").clicked() {
                            m.search.whole_word = !m.search.whole_word;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.use_regex, ".*").on_hover_text("Regulärer Ausdruck").clicked() {
                            m.search.use_regex = !m.search.use_regex;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                    });

                    // Ersetzen-Zeile
                    if m.search.show_replace {
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            ui.add_sized(
                                [(ui.available_width() - 36.0).max(80.0), 22.0],
                                egui::TextEdit::singleline(&mut m.search.replace).hint_text("Ersetzen"),
                            );
                            if ui.small_button("AB").on_hover_text("Alle ersetzen").clicked() {
                                m.search.replace_all_workspace(m.workspace_root.as_deref());
                            }
                        });
                    }

                    // ••• Details für Ein-/Ausschließen
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("•••").on_hover_text("Dateifilter ein-/ausklappen").clicked() {
                                m.search.show_details = !m.search.show_details;
                            }
                        });
                    });
                    if m.search.show_details {
                        ui.label(RichText::new("Dateien einschließen:").size(11.0).color(TEXT_MUTED));
                        ui.add_sized(
                            [ui.available_width(), 20.0],
                            egui::TextEdit::singleline(&mut m.search.include_glob).hint_text("z. B. *.rs, *.toml"),
                        );
                        ui.label(RichText::new("Dateien ausschließen:").size(11.0).color(TEXT_MUTED));
                        ui.add_sized(
                            [ui.available_width(), 20.0],
                            egui::TextEdit::singleline(&mut m.search.exclude_glob).hint_text("target, node_modules, .git"),
                        );
                    }

                    ui.add_space(4.0);

                    // Hinweis, wenn kein Ordner geöffnet ist (wie im VS-Code-Screenshot)
                    if m.workspace_root.is_none() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    "Sie haben keinen Ordner geöffnet oder angegeben.                                      Derzeit werden nur geöffnete Dateien durchsucht.",
                                )
                                .size(11.5)
                                .color(TEXT_MUTED),
                            )
                            .wrap(),
                        );
                        if ui.link("Ordner öffnen").clicked() {
                            controller::execute_command(m, Command::OpenFolder, ctx);
                        }
                    }

                    if !m.search.last_status.is_empty() {
                        ui.label(RichText::new(&m.search.last_status).size(11.0).color(ACCENT_BLUE));
                    }

                    ui.separator();

                    // Trefferliste
                    egui::ScrollArea::vertical()
                        .id_salt("search_results_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let hits = m.search.hits.clone();
                            for hit in hits {
                                let label = format!("{}:{}  {}", hit.display_path, hit.line_no, hit.line_text);
                                if ui
                                    .add(
                                        egui::Label::new(RichText::new(label).size(11.0).color(TEXT_BRIGHT))
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    controller::execute_command(m, Command::OpenFile { path: hit.path.to_string_lossy().to_string() }, ctx);
                                }
                            }
                        });
                }
                SidebarMode::Git => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Quellcodeverwaltung").size(12.5).color(TEXT_BRIGHT).strong());
                        if m.git.is_repo {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                    m.git.refresh(m.workspace_root.as_deref());
                                }
                            });
                        }
                    });
                    ui.separator();

                    match m.workspace_root.clone() {
                        // Zustand 1: Kein Ordner geöffnet (wie im VS-Code-Screenshot)
                        None => {
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        "Um Git-Features zu verwenden, können Sie einen Ordner                                          mit einem Git-Repository öffnen oder ein Repository                                          aus einer URL klonen.",
                                    )
                                    .size(12.0)
                                    .color(TEXT_BRIGHT),
                                )
                                .wrap(),
                            );
                            ui.add_space(12.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new("Ordner öffnen").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                controller::execute_command(m, Command::OpenFolder, ctx);
                            }
                            ui.add_space(6.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new("Repository klonen").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.git.show_clone_dialog = true;
                            }
                        }

                        // Zustand 2: Ordner geöffnet, aber noch kein Git-Repository
                        Some(ws) if !m.git.is_repo => {
                            ui.add(
                                egui::Label::new(
                                    RichText::new("Dieser Ordner ist noch kein Git-Repository.")
                                        .size(12.0)
                                        .color(TEXT_BRIGHT),
                                )
                                .wrap(),
                            );
                            ui.add_space(10.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new("Repository initialisieren").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.git.init_repo(&ws);
                            }
                            ui.add_space(6.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 28.0],
                                    egui::Button::new("Repository klonen"),
                                )
                                .clicked()
                            {
                                m.git.show_clone_dialog = true;
                            }
                        }

                        // Zustand 3: Aktives Git-Repository (Staged / Unstaged / Commit / Sync)
                        Some(ws) => {
                            if !m.git.branch.is_empty() {
                                ui.label(RichText::new(format!("⎇ {}", m.git.branch)).size(11.5).color(ACCENT_BLUE));
                            }
                            ui.add_sized(
                                [ui.available_width(), 44.0],
                                egui::TextEdit::multiline(&mut m.git.commit_msg).hint_text("Commit-Nachricht..."),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Commit").color(Color32::WHITE))
                                            .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    m.git.commit(&ws);
                                }
                                if ui.small_button("Pull").on_hover_text("Änderungen abrufen").clicked() {
                                    m.git.pull(&ws);
                                }
                                if ui.small_button("Push").on_hover_text("Commits hochladen").clicked() {
                                    m.git.push(&ws);
                                }
                                if ui.small_button("Sync").on_hover_text("Pull & Push").clicked() {
                                    m.git.sync(&ws);
                                }
                            });
                            if !m.git.last_output.is_empty() {
                                ui.add(
                                    egui::Label::new(RichText::new(&m.git.last_output).size(11.0).color(TEXT_MUTED))
                                        .wrap(),
                                );
                            }
                            ui.separator();

                            egui::ScrollArea::vertical().id_salt("git_scroll").auto_shrink([false, false]).show(ui, |ui| {
                                // Bereitgestellte Änderungen (Staged)
                                ui.label(
                                    RichText::new(format!("Bereitgestellt ({})", m.git.staged_changes.len()))
                                        .size(11.5)
                                        .color(TEXT_BRIGHT)
                                        .strong(),
                                );
                                let staged = m.git.staged_changes.clone();
                                for ch in staged {
                                    ui.horizontal(|ui| {
                                        let st_tip = if ch.staged { "Bereitgestellt (Staged)" } else { "Nicht bereitgestellt (Unstaged)" };
                                        ui.label(RichText::new(&ch.status).color(Color32::from_rgb(115, 201, 145)).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(TEXT_BRIGHT)).truncate().sense(egui::Sense::click()))
                                            .clicked()
                                        {
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.pty.send_line(&format!("git diff --cached -- \"{}\"", ch.path));
                                        }
                                        if ui.small_button("−").on_hover_text("Aus Staging entfernen").clicked() {
                                            m.git.unstage_file(&ws, &ch.path);
                                        }
                                    });
                                }

                                ui.add_space(8.0);

                                // Nicht bereitgestellte Änderungen (Changes)
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("Änderungen ({})", m.git.unstaged_changes.len()))
                                            .size(11.5)
                                            .color(TEXT_BRIGHT)
                                            .strong(),
                                    );
                                    if !m.git.unstaged_changes.is_empty() && ui.small_button("+ Alle").clicked() {
                                        m.git.stage_all(&ws);
                                    }
                                });
                                let unstaged = m.git.unstaged_changes.clone();
                                for ch in unstaged {
                                    ui.horizontal(|ui| {
                                        let st_tip = if ch.staged { "Bereitgestellt (Staged)" } else { "Nicht bereitgestellt (Unstaged)" };
                                        ui.label(RichText::new(&ch.status).color(ACCENT_BLUE).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(TEXT_BRIGHT)).truncate().sense(egui::Sense::click()))
                                            .clicked()
                                        {
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.pty.send_line(&format!("git diff -- \"{}\"", ch.path));
                                        }
                                        if ui.small_button("+").on_hover_text("Stagen").clicked() {
                                            m.git.stage_file(&ws, &ch.path);
                                        }
                                        if ui.small_button("↺").on_hover_text("Änderung verwerfen").clicked() {
                                            m.git.discard_file(&ws, &ch.path);
                                        }
                                    });
                                }
                            });
                        }
                    }
                }
                SidebarMode::Debug => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Ausführen Und Debuggen")
                                .size(12.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.small_button("•••").on_hover_text("Weitere Aktionen");
                        });
                    });
                    ui.separator();

                    let active_file = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());

                    if active_file.is_none() && !m.debug.active {
                        // Start-Ansicht exakt wie im VS-Code-Screenshot
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.link("Öffnen Sie eine Datei").clicked() {
                                controller::execute_command(m, Command::OpenFile { path: String::new() }, ctx);
                            }
                            ui.label(
                                RichText::new(", die gedebuggt oder ausgeführt werden kann.")
                                    .size(12.0)
                                    .color(TEXT_BRIGHT),
                            );
                        });
                        ui.add_space(12.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::new(
                                    RichText::new("Ausführen und debuggen").color(Color32::WHITE),
                                )
                                .fill(BG_BUTTON_BLUE),
                            )
                            .clicked()
                        {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            if let Some(ws) = m.workspace_root.as_deref() {
                                m.pty.start(Some(ws));
                                m.pty.send_line("cargo run");
                            } else {
                                m.status_message = "Bitte zuerst eine Datei oder einen Ordner öffnen.".into();
                            }
                        }
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new("Öffnen Sie zum Anpassen von „Ausführen und debuggen“")
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                            if ui.link("einen Ordner").clicked() {
                                controller::execute_command(m, Command::OpenFolder, ctx);
                            }
                            ui.label(
                                RichText::new(", und erstellen Sie eine launch.json-Datei.")
                                    .size(11.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                    } else {
                        // Aktive Run-&-Debug-Ansicht
                        if let Some(file) = &active_file {
                            let fname = file
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Datei".into());
                            ui.label(
                                RichText::new(format!("Aktive Datei: {}", fname))
                                    .size(11.5)
                                    .color(ACCENT_BLUE),
                            );
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("▶ Start (F5)").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.show_bottom_panel = true;
                                m.bottom_tab = BottomTab::Terminal;
                                let cmd = active_file
                                    .as_deref()
                                    .and_then(crate::debug::DebugState::run_command_for_file)
                                    .unwrap_or_else(|| "cargo run".to_string());
                                m.pty.send_line(&cmd);
                            }
                            if ui.small_button("⏭ F10").on_hover_text("Step Over").clicked() {
                                m.pty.send_line("n");
                            }
                            if ui.small_button("⤵ F11").on_hover_text("Step Into").clicked() {
                                m.pty.send_line("s");
                            }
                            if ui.small_button("■").on_hover_text("Stoppen").clicked() {
                                m.debug.active = false;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.small_button("Locals").on_hover_text("Lokale Variablen ausgeben").clicked() {
                                m.pty.send_line(m.debug.cmd_inspect_locals());
                            }
                            if ui.small_button("Backtrace").on_hover_text("Call-Stack ausgeben").clicked() {
                                m.pty.send_line(m.debug.cmd_backtrace());
                            }
                        });
                        ui.add_space(6.0);
                        ui.separator();

                        egui::ScrollArea::vertical()
                            .id_salt("debug_sidebar_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::CollapsingHeader::new(
                                    RichText::new("Variablen").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.variables.is_empty() {
                                        ui.label(
                                            RichText::new("Keine lokalen Variablen aktiv.")
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        for (k, v) in &m.debug.variables {
                                            ui.label(
                                                RichText::new(format!("{} = {}", k, v))
                                                    .size(11.0)
                                                    .color(TEXT_BRIGHT),
                                            );
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Watch").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let resp = ui.add_sized(
                                            [(ui.available_width() - 32.0).max(80.0), 20.0],
                                            egui::TextEdit::singleline(&mut m.debug.watch_expr)
                                                .hint_text("Ausdruck beobachten…"),
                                        );
                                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if (ui.small_button("+").clicked() || enter)
                                            && !m.debug.watch_expr.trim().is_empty()
                                        {
                                            let expr = m.debug.watch_expr.trim().to_string();
                                            m.debug.watch_results.push((expr.clone(), "(ausstehend)".into()));
                                            m.pty.send_line(&format!("p {}", expr));
                                            m.debug.watch_expr.clear();
                                        }
                                    });
                                    for (expr, val) in &m.debug.watch_results {
                                        ui.label(
                                            RichText::new(format!("{} = {}", expr, val))
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Aufrufliste").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.call_stack.is_empty() {
                                        ui.label(
                                            RichText::new("Kein aktiver Callstack.")
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        for frame in &m.debug.call_stack {
                                            ui.label(
                                                RichText::new(frame).size(11.0).color(TEXT_BRIGHT),
                                            );
                                        }
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Haltepunkte").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if let Some((cur_file, cur_line)) = &m.debug.current_line {
                                        let cur_name = cur_file
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| "Datei".into());
                                        ui.label(
                                            RichText::new(format!("→ Aktiv: {}:{}", cur_name, cur_line))
                                                .size(11.0)
                                                .color(ACCENT_BLUE),
                                        );
                                    }
                                    if let Some(file) = &active_file {
                                        let line_id = ui.id().with("bp_line_input");
                                        let mut line_str = ui.data_mut(|d| {
                                            d.get_temp::<String>(line_id).unwrap_or_else(|| "1".into())
                                        });
                                        ui.horizontal(|ui| {
                                            ui.add_sized(
                                                [56.0, 20.0],
                                                egui::TextEdit::singleline(&mut line_str).hint_text("Zeile"),
                                            );
                                            if let Ok(line_no) = line_str.trim().parse::<usize>() {
                                                let exists = m.debug.has_breakpoint(file, line_no);
                                                let btn_lbl = if exists { "− Entfernen" } else { "+ Setzen" };
                                                if ui.small_button(btn_lbl).clicked() && line_no > 0 {
                                                    m.debug.toggle_breakpoint(file, line_no);
                                                }
                                            }
                                        });
                                        ui.data_mut(|d| d.insert_temp(line_id, line_str));
                                    }
                                    if m.debug.breakpoints.is_empty() {
                                        ui.label(
                                            RichText::new("Keine Haltepunkte gesetzt.")
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        for (bp_file, lines) in &m.debug.breakpoints {
                                            let bp_name = bp_file
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| "Datei".into());
                                            for ln in lines {
                                                ui.label(
                                                    RichText::new(format!("● {}:{}", bp_name, ln))
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(229, 83, 75)),
                                                );
                                            }
                                        }
                                    }
                                });
                            });
                    }
                }
                SidebarMode::Extensions => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ERWEITERUNGEN")
                                .size(11.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                controller::search_openvsx(m);
                            }
                            if ui.small_button("Plugins").on_hover_text("Eigene installierte Plugins anzeigen").clicked() {
                                m.ext_search_query = "@installed".to_string();
                            }
                            if ui.small_button("+ Neu").on_hover_text("Neues lokales CodeCraft-Plugin anlegen").clicked() {
                                let local_count = m.extensions.iter().filter(|e| e.id.starts_with("local.")).count() + 1;
                                m.new_ext_id = format!("codecraft-plugin-{}", local_count);
                                m.new_ext_name = format!("CodeCraft Plugin {}", local_count);
                                m.new_ext_kind = "snippet".to_string();
                                m.new_ext_desc = "Lokales CodeCraft-Plugin".to_string();
                                m.show_new_ext_dialog = true;
                            }
                            if ui.small_button("?").on_hover_text("CodeCraft-Dokumentation öffnen").clicked() {
                                m.show_docs_menu = !m.show_docs_menu;
                            }
                            if ui.small_button(".vsix").on_hover_text("Lokale .vsix-Datei installieren").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("VS Code Extension", &["vsix"])
                                    .pick_file()
                                {
                                    controller::install_vsix_from_path(m, &path);
                                }
                            }
                            if ui.small_button("Open VSX").on_hover_text("Open VSX Registry durchsuchen").clicked() {
                                if m.ext_search_query.trim().eq_ignore_ascii_case("@installed")
                                    || m.ext_search_query.trim().is_empty()
                                {
                                    m.ext_search_query = "@popular".to_string();
                                }
                                controller::search_openvsx(m);
                            }
                        });
                    });
                    ui.separator();

                    // Suchleiste für Open VSX mit @-Autovervollständigung (wie VS Code)
                    const EXT_AT_FILTERS: &[&str] = &[
                        "@agentPlugins",
                        "@builtin",
                        "@deprecated",
                        "@disabled",
                        "@enabled",
                        "@featured",
                        "@installed",
                        "@mcp",
                        "@outdated",
                        "@popular",
                        "@recentlyPublished",
                        "@recentlyUpdated",
                    ];

                    let mut trigger_search = false;
                    let resp = ui.horizontal(|ui| {
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut m.ext_search_query)
                                .id_source("ext_search_input")
                                .hint_text("Erweiterungen durchsuchen (@ für Filter...)")
                                .desired_width((ui.available_width() - 62.0).max(80.0)),
                        );
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let btn = ui
                            .add_enabled(!m.ext_searching, egui::Button::new("Suche"))
                            .clicked();
                        if enter || btn {
                            trigger_search = true;
                        }
                        r
                    }).inner;

                    // @-Autocomplete-Dropdown direkt unter der Suchleiste
                    let q_trim = m.ext_search_query.trim().to_string();
                    if q_trim.starts_with('@') {
                        let q_lc = q_trim.to_lowercase();
                        let matches: Vec<&str> = EXT_AT_FILTERS
                            .iter()
                            .copied()
                            .filter(|f| f.to_lowercase().starts_with(&q_lc))
                            .collect();

                        let exact_match = matches.len() == 1 && matches[0].eq_ignore_ascii_case(&q_trim);
                        if !matches.is_empty() && !exact_match {
                            let ac_id = ui.id().with("ext_at_ac_idx");
                            let mut sel: usize = ui.data_mut(|d| d.get_temp(ac_id).unwrap_or(0));
                            if sel >= matches.len() {
                                sel = 0;
                            }

                            if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                                sel = (sel + 1) % matches.len();
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                                sel = if sel == 0 { matches.len() - 1 } else { sel - 1 };
                            }
                            let accept_key = ui.input(|i| i.key_pressed(egui::Key::Tab))
                                || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));

                            let mut chosen: Option<&str> = None;
                            if accept_key {
                                chosen = Some(matches[sel]);
                            }

                            egui::Frame::none()
                                .fill(Color32::from_rgb(37, 37, 38))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
                                .inner_margin(Margin::same(2.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    for (idx, tag) in matches.iter().enumerate() {
                                        let is_sel = idx == sel;
                                        let bg = if is_sel {
                                            Color32::from_rgb(4, 57, 94)
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let item = egui::Button::new(
                                            RichText::new(*tag)
                                                .size(12.0)
                                                .color(if is_sel { Color32::WHITE } else { TEXT_BRIGHT }),
                                        )
                                        .fill(bg)
                                        .frame(false)
                                        .min_size(egui::vec2(ui.available_width(), 20.0));
                                        let ir = ui.add(item);
                                        if ir.hovered() {
                                            sel = idx;
                                        }
                                        if ir.clicked() {
                                            chosen = Some(*tag);
                                        }
                                    }
                                });

                            ui.data_mut(|d| d.insert_temp(ac_id, sel));

                            if let Some(tag) = chosen {
                                m.ext_search_query = tag.to_string();
                                if !matches!(
                                    tag,
                                    "@installed" | "@enabled" | "@disabled" | "@builtin" | "@outdated"
                                ) {
                                    trigger_search = true;
                                }
                            }
                        }
                    }

                    if trigger_search {
                        controller::search_openvsx(m);
                    }

                    if m.ext_searching {
                        ui.add_space(4.0);
                        ui.label(RichText::new("Suche in Open VSX...").size(11.0).color(TEXT_MUTED));
                    }
                    if let Some(err) = &m.ext_search_error {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(err)
                                .size(11.0)
                                .color(Color32::from_rgb(244, 135, 113)),
                        );
                    }

                    ui.separator();

                    let filter_lc = m.ext_search_query.trim().to_lowercase();
                    let only_installed = matches!(filter_lc.as_str(), "@installed" | "@enabled");
                    let only_disabled = filter_lc == "@disabled";
                    let only_builtin = filter_lc == "@builtin";
                    let use_text_filter =
                        !filter_lc.starts_with('@') && !filter_lc.is_empty();

                    egui::ScrollArea::vertical()
                        .id_salt("extensions_sidebar_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut shown = 0usize;
                            let mut action_install: Option<String> = None;
                            let mut action_uninstall: Option<String> = None;
                            for ext in &m.extensions {
                                if only_installed && !ext.installed {
                                    continue;
                                }
                                if only_disabled && ext.installed {
                                    continue;
                                }
                                if only_builtin && !ext.id.starts_with("local.") {
                                    continue;
                                }
                                if use_text_filter
                                    && !ext.name.to_lowercase().contains(&filter_lc)
                                    && !ext.description.to_lowercase().contains(&filter_lc)
                                    && !ext.id.to_lowercase().contains(&filter_lc)
                                {
                                    continue;
                                }
                                shown += 1;
                                ui.group(|ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if ui
                                            .link(
                                                RichText::new(&ext.name)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(TEXT_BRIGHT),
                                            )
                                            .clicked()
                                        {
                                            m.active_ext_detail = Some(ext.name.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let lbl = if ext.installed { "Deinstallieren" } else { "Installieren" };
                                                let fill = if ext.installed {
                                                    Color32::from_rgb(60, 60, 60)
                                                } else {
                                                    BG_BUTTON_BLUE
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(lbl)
                                                                .size(10.5)
                                                                .color(Color32::WHITE),
                                                        )
                                                        .fill(fill),
                                                    )
                                                    .clicked()
                                                {
                                                    if ext.installed {
                                                        action_uninstall = Some(ext.id.clone());
                                                    } else {
                                                        action_install = Some(ext.id.clone());
                                                    }
                                                }
                                            },
                                        );
                                    });
                                    let meta = if ext.downloads > 0 {
                                        format!("{} · {} Downloads", ext.id, ext.downloads)
                                    } else {
                                        ext.id.clone()
                                    };
                                    ui.label(
                                        RichText::new(meta)
                                            .size(10.0)
                                            .color(ACCENT_BLUE),
                                    );
                                    ui.label(
                                        RichText::new(&ext.description)
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                });
                                ui.add_space(4.0);
                            }

                            if let Some(id) = action_install {
                                controller::install_openvsx_extension(m, &id);
                            }
                            if let Some(id) = action_uninstall {
                                controller::uninstall_extension(m, &id);
                            }

                            if shown == 0 && !m.ext_searching {
                                ui.label(
                                    RichText::new("Keine Erweiterungen gefunden.")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            }
                        });
                }
                SidebarMode::Testing => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Testen")
                                .size(12.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↻").on_hover_text("Tests im Workspace neu erkennen").clicked() {
                                let ws = m.workspace_root.clone();
                                m.testing.discover(ws.as_deref());
                            }
                            if ui.small_button("▶ Alle").on_hover_text("Alle erkannten Tests im Terminal ausführen").clicked() {
                                if m.testing.items.is_empty() {
                                    let ws = m.workspace_root.clone();
                                    m.testing.discover(ws.as_deref());
                                }
                                if let Some(cmd) = m.testing.run_all_command() {
                                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                                    m.show_bottom_panel = true;
                                    controller::run_terminal_command(m, &cmd);
                                }
                            }
                        });
                    });
                    ui.separator();

                    // Aktionen wie in VS Code
                    if ui.selectable_label(false, "▶ Run Local Tests").clicked() {
                        let ws = m.workspace_root.clone();
                        m.testing.discover(ws.as_deref());
                        if let Some(cmd) = m.testing.run_all_command() {
                            m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                            m.show_bottom_panel = true;
                            controller::run_terminal_command(m, &cmd);
                        }
                    }
                    if ui.selectable_label(false, "📊 Analyze Test Results").clicked() {
                        m.show_bottom_panel = true;
                        let summary = if m.testing.last_summary.is_empty() {
                            "Noch keine Tests erkannt. Klicke auf ↻.".to_string()
                        } else {
                            m.testing.last_summary.clone()
                        };
                        m.terminal_lines.push(format!("[Test-Analyse] {}", summary));
                    }

                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(
                        RichText::new("View Evaluation Results").size(11.5).color(TEXT_BRIGHT),
                    )
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new(
                            RichText::new("View Local Evaluation Results").size(11.5).color(TEXT_BRIGHT),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            if m.testing.items.is_empty() {
                                ui.label(
                                    RichText::new("Keine Tests geladen. Klicke auf ↻ oder öffne ein Projekt.")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            } else {
                                if !m.testing.last_summary.is_empty() {
                                    ui.label(
                                        RichText::new(&m.testing.last_summary)
                                            .size(10.5)
                                            .color(ACCENT_BLUE),
                                    );
                                    ui.add_space(2.0);
                                }
                                let mut run_cmd: Option<String> = None;
                                for item in &mut m.testing.items {
                                    let (icon, color) = match item.status {
                                        crate::testing::TestStatus::Passed => ("✔", Color32::from_rgb(115, 201, 145)),
                                        crate::testing::TestStatus::Failed => ("✖", Color32::from_rgb(244, 135, 113)),
                                        crate::testing::TestStatus::Unknown => ("○", TEXT_BRIGHT),
                                    };
                                    let label = format!("{} {}", icon, item.name);
                                    let resp = ui
                                        .selectable_label(false, RichText::new(label).size(11.0).color(color))
                                        .on_hover_text(format!("Befehl: {} (Rechtsklick: Status)", item.command));
                                    if resp.clicked() {
                                        run_cmd = Some(item.command.clone());
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button("✔ Als bestanden markieren").clicked() {
                                            item.status = crate::testing::TestStatus::Passed;
                                            ui.close_menu();
                                        }
                                        if ui.button("✖ Als fehlgeschlagen markieren").clicked() {
                                            item.status = crate::testing::TestStatus::Failed;
                                            ui.close_menu();
                                        }
                                        if ui.button("○ Zurücksetzen").clicked() {
                                            item.status = crate::testing::TestStatus::Unknown;
                                            ui.close_menu();
                                        }
                                    });
                                }
                                if let Some(cmd) = run_cmd {
                                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                                    m.show_bottom_panel = true;
                                    controller::run_terminal_command(m, &cmd);
                                }
                            }
                        });

                        egui::CollapsingHeader::new(
                            RichText::new("View Remote / Ollama Evals").size(11.5).color(TEXT_MUTED),
                        )
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("⚠ Keine Remote-Foundry konfiguriert (lokales Ollama aktiv).")
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });
                }
                SidebarMode::Extension(_) => {}
            });
    }


    // Explorer-Dialog (Neue Datei, Neuer Ordner, Umbenennen, Verschieben)
    if m.fs_dialog_mode != 0 {
        let title = match m.fs_dialog_mode {
            1 => "Neue Datei erstellen",
            2 => "Neuen Ordner erstellen",
            3 => "Umbenennen",
            _ => "Verschieben nach...",
        };
        let mut close = false;
        let mut confirm = false;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .show(ctx, |ui| {
                ui.label("Relativer Pfad im Workspace (z. B. src/test.html oder assets/img):");
                let r = ui.text_edit_singleline(&mut m.fs_dialog_input);
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
                ui.horizontal(|ui| {
                    if ui.button("Abbrechen").clicked() {
                        close = true;
                    }
                    if ui.add(egui::Button::new(RichText::new("OK").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        confirm = true;
                    }
                });
            });
        if confirm && !m.fs_dialog_input.trim().is_empty() {
            let input = m.fs_dialog_input.clone();
            match m.fs_dialog_mode {
                1 => controller::create_file_in_ws(m, &input),
                2 => controller::create_folder_in_ws(m, &input),
                3 | 4 => {
                    if let Some(target) = m.fs_dialog_target.clone() {
                        controller::rename_or_move_path(m, &target, &input);
                    }
                }
                _ => {}
            }
            close = true;
        }
        if close {
            m.fs_dialog_mode = 0;
            m.fs_dialog_input.clear();
            m.fs_dialog_target = None;
        }
    }

    // 6. UNTERES PANEL (mit echten umschaltbaren Tabs + oberer Zieh-Leiste!)
    if m.show_bottom_panel {
        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(false)
            .exact_height(m.bottom_panel_height)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 6.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Problems, "Probleme");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Output, "Ausgabe");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::DebugConsole, "Debugging-Konsole");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Terminal, "Terminal");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Ports, "Ports");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").clicked() {
                            m.show_bottom_panel = false;
                        }
                    });
                });
                ui.separator();
                match m.bottom_tab {
                    BottomTab::Terminal => {
                        let list_h = (ui.available_height() - 28.0).max(20.0);
                        egui::ScrollArea::vertical()
                            .id_salt("term_scroll")
                            .max_height(list_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if !m.pty.running {
                                    m.pty.start(m.workspace_root.as_deref());
                                }
                                ui.monospace(RichText::new(&m.pty.buffer).size(12.0).color(TEXT_BRIGHT));
                                for line in &m.terminal_lines {
                                    ui.monospace(RichText::new(line).size(11.5).color(TEXT_MUTED));
                                }
                            });
                        ui.horizontal(|ui| {
                            if ui.small_button(if m.pty.running { "Shell aktiv" } else { "Shell starten" }).clicked() {
                                m.pty.start(m.workspace_root.as_deref());
                            }
                            let r = ui.add_sized([ui.available_width(), 20.0], egui::TextEdit::singleline(&mut m.terminal_input).hint_text("Befehl in echter Shell ausführen..."));
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                let cmd = m.terminal_input.trim().to_string();
                                if !cmd.is_empty() {
                                    m.pty.send_line(&cmd);
                                    m.terminal_input.clear();
                                }
                                r.request_focus();
                            }
                        });
                    }
                    BottomTab::Problems => {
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
                    BottomTab::Output => {
                        ui.label(RichText::new(format!("Status: {}", m.status_message)).color(TEXT_BRIGHT));
                    }
                    BottomTab::DebugConsole => {
                        ui.label(RichText::new("Keine aktive Debug-Sitzung.").color(TEXT_MUTED));
                    }
                    BottomTab::Ports => {
                        if m.forwarded_ports.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    "Keine weitergeleitete Ports. Leiten Sie einen Port weiter, um über das Internet auf Ihre lokal ausgeführten Dienste zuzugreifen.",
                                )
                                .size(12.0)
                                .color(TEXT_BRIGHT),
                            );
                            ui.add_space(8.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("   Weiterleiten eines Ports   ").color(Color32::WHITE),
                                    )
                                    .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.show_port_dialog = true;
                            }
                        } else {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("+ Weiterleiten eines Ports").color(Color32::WHITE),
                                        )
                                        .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    m.show_port_dialog = true;
                                }
                                if ui.small_button("↻ Status prüfen").clicked() {
                                    for p in &mut m.forwarded_ports {
                                        let addr = format!("127.0.0.1:{}", p.port);
                                        p.active = std::net::TcpStream::connect_timeout(
                                            &addr.parse().unwrap(),
                                            std::time::Duration::from_millis(120),
                                        )
                                        .is_ok();
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            let mut remove_idx: Option<usize> = None;
                            egui::Grid::new("ports_table_grid")
                                .num_columns(4)
                                .spacing([18.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Port").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Name").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Status").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Aktionen").strong().color(TEXT_MUTED));
                                    ui.end_row();

                                    for (idx, p) in m.forwarded_ports.iter().enumerate() {
                                        ui.label(RichText::new(p.port.to_string()).color(TEXT_BRIGHT));
                                        ui.label(RichText::new(&p.label).color(TEXT_BRIGHT));
                                        let (st_txt, st_col) = if p.active {
                                            ("● Aktiv", Color32::from_rgb(80, 200, 120))
                                        } else {
                                            ("○ Inaktiv", TEXT_MUTED)
                                        };
                                        ui.label(RichText::new(st_txt).color(st_col));
                                        ui.horizontal(|ui| {
                                            if ui.small_button("Öffnen").on_hover_text("Im Browser öffnen").clicked() {
                                                let url = format!("http://127.0.0.1:{}", p.port);
                                                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                                            }
                                            if ui.small_button("✖").on_hover_text("Port entfernen").clicked() {
                                                remove_idx = Some(idx);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                            if let Some(idx) = remove_idx {
                                m.forwarded_ports.remove(idx);
                            }
                        }
                    }
                }
            });

        egui::TopBottomPanel::bottom("bottom_panel_resize_handle")
            .exact_height(6.0)
            .frame(egui::Frame::none().fill(BG_CHROME))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let resp = ui.interact(rect, ui.id().with("bp_drag"), egui::Sense::drag());
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    ui.painter().line_segment([rect.left_center(), rect.right_center()], Stroke::new(2.0_f32, ACCENT_BLUE));
                }
                if resp.dragged() {
                    m.bottom_panel_height = (m.bottom_panel_height - resp.drag_delta().y).clamp(80.0, 600.0);
                }
            });
    }

    // 7. ZENTRALER EDITOR (mit Registerkarten / Tab-Leiste!)
    egui::CentralPanel::default().frame(egui::Frame::none().fill(BG_EDITOR)).show(ctx, |ui| {
        let mut close_idx: Option<usize> = None;

        // Tab-Leiste oben im Hauptfenster
        egui::Frame::none()
            .fill(BG_CHROME)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let mut close_others: Option<usize> = None;
                    let mut close_right: Option<usize> = None;
                    let mut close_saved = false;
                    let mut close_all = false;

                    if m.show_welcome_tab {
                        let bg = if m.welcome_active || m.tabs.is_empty() { BG_EDITOR } else { BG_CHROME };
                        let frame_resp = egui::Frame::none()
                            .fill(bg)
                            .inner_margin(Margin::symmetric(12.0, 7.0))
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let lbl = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new("Willkommen").color(
                                                    if m.welcome_active || m.tabs.is_empty() {
                                                        Color32::WHITE
                                                    } else {
                                                        TEXT_MUTED
                                                    },
                                                ),
                                            )
                                            .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if lbl.clicked() {
                                        m.welcome_active = true;
                                    }
                                    lbl.context_menu(|ui| {
                                        if ui.button("Schließen (Strg+W)").clicked() {
                                            m.show_welcome_tab = false;
                                            m.welcome_active = false;
                                            ui.close_menu();
                                        }
                                        ui.separator();
                                        if ui.button("Gespeicherte schließen (Strg+K U)").clicked() {
                                            close_saved = true;
                                            ui.close_menu();
                                        }
                                        if ui.button("Alle schließen (Strg+K W)").clicked() {
                                            close_all = true;
                                            ui.close_menu();
                                        }
                                    });
                                    ui.add_space(6.0);
                                    if ui
                                        .add(
                                            egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        m.show_welcome_tab = false;
                                        m.welcome_active = false;
                                    }
                                });
                            });
                        let _ = frame_resp;
                    }
                    {
                        for i in 0..m.tabs.len() {
                            let is_active = i == m.active_tab && !m.welcome_active;
                            let bg = if is_active { BG_EDITOR } else { BG_CHROME };
                            let dirty_mark = if m.tabs[i].dirty { " *" } else { "" };
                            let title = format!("{}{}", m.tabs[i].title, dirty_mark);
                            egui::Frame::none()
                                .fill(bg)
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let lbl = ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(title).color(if is_active { Color32::WHITE } else { TEXT_MUTED }),
                                                )
                                                .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if lbl.clicked() {
                                            m.active_tab = i;
                                            m.welcome_active = false;
                                        }
                                        lbl.context_menu(|ui| {
                                            if ui.button("Schließen (Strg+W)").clicked() {
                                                close_idx = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button("Andere schließen").clicked() {
                                                close_others = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button("Rechts schließen").clicked() {
                                                close_right = Some(i);
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button("Gespeicherte schließen (Strg+K U)").clicked() {
                                                close_saved = true;
                                                ui.close_menu();
                                            }
                                            if ui.button("Alle schließen (Strg+K W)").clicked() {
                                                close_all = true;
                                                ui.close_menu();
                                            }
                                        });
                                        ui.add_space(6.0);
                                        if ui
                                            .add(
                                                egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                    .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            close_idx = Some(i);
                                        }
                                    });
                                });
                        }
                    }
                    ui.add_space(6.0);
                    if ui
                        .small_button("+")
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Neue Datei (Strg+N)")
                        .clicked()
                    {
                        controller::execute_command(m, Command::NewTab, ctx);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                            if ui.button("Geöffnete Editoren anzeigen").clicked() {
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("Alle schließen (Strg+K W)").clicked() {
                                close_all = true;
                                ui.close_menu();
                            }
                            if ui.button("Gespeicherte schließen (Strg+K U)").clicked() {
                                close_saved = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button("✓ Vorschau-Editoren aktivieren").clicked() {
                                ui.close_menu();
                            }
                            if ui.button("Gruppe sperren").clicked() {
                                ui.close_menu();
                            }
                            if ui.button("Editoren konfigurieren").clicked() {
                                controller::open_doc_file(m, "agents.json");
                                ui.close_menu();
                            }
                        });
                    });

                    if let Some(keep) = close_others {
                        let tab = m.tabs.swap_remove(keep);
                        m.tabs = vec![tab];
                        m.active_tab = 0;
                        m.welcome_active = false;
                    } else if let Some(keep) = close_right {
                        m.tabs.truncate(keep + 1);
                        if m.active_tab > keep {
                            m.active_tab = keep;
                        }
                    } else if close_saved {
                        m.tabs.retain(|t| t.dirty);
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                    } else if close_all {
                        m.tabs.clear();
                        m.active_tab = 0;
                        m.show_welcome_tab = true;
                        m.welcome_active = true;
                    }
                });
            });

        if let Some(i) = close_idx {
            let is_unsaved = m.tabs.get(i).map(|tab| {
                if let Some(p) = tab.path.as_deref() {
                    std::fs::read_to_string(p)
                        .map(|disk| disk != tab.content)
                        .unwrap_or(!tab.content.is_empty())
                } else {
                    !tab.content.is_empty()
                }
            }).unwrap_or(false);

            if is_unsaved {
                m.pending_close_tab = Some(i);
            } else {
                m.tabs.remove(i);
                if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                    m.active_tab = m.tabs.len() - 1;
                }
            }
        }

    // Inhalt unterhalb der Tab-Leiste
        if m.tabs.is_empty() || (m.show_welcome_tab && m.welcome_active) {
            egui::ScrollArea::vertical().id_salt("welcome_scroll").show(ui, |ui| {
                match m.welcome_page {
                    1 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Erste Schritte mit CodeCraft").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Richte deinen Workspace sauber ein und lerne die wichtigsten Abläufe von Anfang an kennen.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    ("1. Projektordner (Workspace) öffnen", "Klicke links im Explorer auf 'Ordner öffnen', um ein lokales Projektverzeichnis einzubinden. Danach siehst du die komplette Ordnerstruktur und kannst Dateien direkt mit einem Klick öffnen."),
                                    ("2. Dateien anlegen & bearbeiten", "Über das '+' in der Tab-Leiste oder Strg+N legst du jederzeit eine neue Registerkarte an. Syntax-Highlighting, Zeilennummern und die Bild-Vorschau (.png, .jpg, .webp) greifen automatisch."),
                                    ("3. Layout an deine Arbeitsweise anpassen", "Seitenleiste, Agenten-Panel rechts und Terminal unten lassen sich unabhängig nutzen, sodass du beim Programmieren sowohl Code als auch KI-Ausgaben und Build-Logs im Blick behältst."),
                                    ("4. Konfiguration & Datenhoheit", "Alle Anbieter-Einstellungen werden lokal in ~/.config/codecraft/providers.json gespeichert. Du arbeitest ohne Zwang zur Cloud direkt auf deinem System."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    2 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Grundlagen erlernen").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Verschaffe dir einen detaillierten Überblick über Navigation, Registerkarten und tägliche Werkzeuge.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    ("Registerkarten & Kontextmenüs", "Ein Rechtsklick auf jede Registerkarte öffnet das Kontextmenü mit 'Schließen', 'Andere schließen', 'Rechts schließen', 'Gespeicherte schließen' und 'Alle schließen'. Über das '…'-Menü ganz rechts steuerst du die gesamte Editorengruppe."),
                                    ("Willkommensseite & Unterseiten", "Die Willkommensseite bleibt über ihren Tab erreichbar und schaltet automatisch in den Hintergrund, sobald du eine Datei öffnest oder einen anderen Tab anklickst. Mit dem ×-Symbol kannst du sie schließen."),
                                    ("Suchen, Ersetzen & Navigation", "Nutze Strg+F / Strg+H für die Suche in der aktuellen Datei, Strg+Umschalt+F für die globale Suche über den gesamten Workspace und Strg+G, um direkt zu einer Zeilennummer zu springen."),
                                    ("Erweiterbarkeit & APIs", "Verbinde CodeCraft mit lokalen Modellen oder externen Cloud-APIs, um Code erklären, refaktorisieren oder generieren zu lassen."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .button("KI-Anbieter & APIs öffnen")
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                }
                            });
                    }
                    3 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Lokale KI & APIs (Ollama)").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Verwalte lokale Ollama-Instanzen, lade beliebige Modelle nach und binde Cloud-Anbieter zentral ein.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    ("Automatische Ollama-Erkennung", "Im Tab 'Lokale KI' prüft CodeCraft automatisch, ob Ollama installiert ist und ob der Server läuft. Bei Bedarf kannst du den Dienst starten oder Modelle direkt aus der Oberfläche heraus anstoßen."),
                                    ("Eigene Modelle herunterladen (Pull)", "Gib einfach einen Modellnamen (z. B. qwen2.5-coder:7b oder llama3:latest) ein. Der Download läuft asynchron im Hintergrund, damit der Editor währenddessen voll bedienbar bleibt."),
                                    ("Cloud-Presets & eigene Provider", "Über den Tab 'Presets' fügst du Anbieter wie OpenRouter, Gemini, OpenAI oder Claude mit wenigen Klicks hinzu. Deine API-Keys werden lokal in ~/.config/codecraft/providers.json gespeichert."),
                                    ("Netzwerk- & Remote-Endpoints", "Du kannst neben localhost:11434 auch eigene Ollama-Server im Heimnetz eintragen – ideal, wenn ein dedizierter Server die Rechenlast übernimmt."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .add(egui::Button::new(RichText::new("API-Manager (Lokale KI) öffnen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                    m.api_dialog_tab = 2;
                                }
                            });
                    }
                    4 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("KI-Agenten & Autopilot").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Steuere präzise, wie selbstständig die KI-Agenten in deinem Projekt arbeiten dürfen.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    ("Modus: Fragen (Sicher)", "Ideal zum Verstehen und Prüfen: Der Agent analysiert Code, beantwortet Fragen und schlägt konkrete Änderungen vor, ohne Dateien oder Befehle selbstständig auszuführen."),
                                    ("Modus: Smart (Halbautomatisch)", "Lese- und Suchvorgänge laufen ohne Unterbrechung durch. Vor schreibenden Dateiänderungen oder Terminal-Befehlen holt der Agent deine Bestätigung ein."),
                                    ("Modus: Auto (Vollautomatisch)", "Planner, Coder und Reviewer arbeiten zusammenhängende Aufgaben inklusive Tool-Aufrufen selbstständig ab – perfekt für größere Refaktorierungen."),
                                    ("Rollenverteilung", "Der Planner zerlegt die Aufgabe in klare Schritte, der Coder setzt die Änderungen um und der Reviewer kontrolliert das Ergebnis auf Fehler oder Unstimmigkeiten."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    5 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Terminal & Build-Workflows").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Nutze die volle Shell-Power direkt im Editor, ohne ständig das Fenster wechseln zu müssen.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    ("Integriertes PTY-Terminal", "Im unteren Bereich steht eine echte Shell-Sitzung bereit. Damit führst du cargo run, git status, Python-Skripte oder Systembefehle direkt im aktuellen Projektkontext aus."),
                                    ("Asynchrone Hintergrundbefehle", "Zeitintensive Aufgaben wie Modell-Downloads oder lange Kompilierungen blockieren die grafische Oberfläche nicht – du kannst währenddessen weiter im Code navigieren."),
                                    ("Direkte Fehlerkontrolle", "Compiler-Meldungen und Warnungen erscheinen unmittelbar im Terminal, sodass du Zeilennummern und Dateinamen sofort wiederfindest."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    6 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new("← Zurück zur Übersicht").color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Debuggen & Tests").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Grenze Fehler systematisch ein und verfolge den Programmfluss Zeile für Zeile.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (keys, desc) in [
                                    ("F5 – Starten / Fortsetzen", "Startet den Debugger oder setzt die Ausführung bis zum nächsten Breakpoint fort."),
                                    ("F10 – Step Over", "Führt die aktuelle Zeile aus, ohne in aufgerufene Funktionen hineinzuspringen."),
                                    ("F11 – Step Into", "Springt direkt in die aufgerufene Funktion hinein, um deren Logik im Detail zu prüfen."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(keys).strong().size(14.0).color(ACCENT_BLUE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    _ => {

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
                        RichText::new("Willkommen bei CodeCraft")
                            .size(26.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Deine plattformübergreifende IDE mit lokalen KI-Agenten, \
                             echtem PTY-Terminal, Syntax-Highlighting und integriertem Debugger.",
                        )
                        .size(13.5)
                        .color(TEXT_MUTED),
                    );
                });

                ui.add_space(28.0);
                ui.columns(2, |cols| {
                    // Linke Spalte: Schnellstart-Aktionen
                    cols[0].label(RichText::new("Start").size(16.0).strong().color(TEXT_BRIGHT));
                    cols[0].add_space(8.0);
                    if cols[0]
                        .add(
                            egui::Button::new(RichText::new("📁 Ordner öffnen").color(Color32::WHITE))
                                .fill(BG_BUTTON_BLUE),
                        )
                        .clicked()
                    {
                        controller::execute_command(m, Command::OpenFolder, ctx);
                    }
                    cols[0].add_space(6.0);
                    if cols[0].button("💻 PTY-Terminal öffnen").clicked() {
                        m.show_bottom_panel = true;
                        m.bottom_tab = BottomTab::Terminal;
                        m.pty.start(m.workspace_root.as_deref());
                    }
                    if cols[0].button("🔍 Im Workspace suchen (Strg+Umschalt+F)").clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Search;
                    }
                    if cols[0].button("🐞 Debuggen & Tests öffnen").clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Debug;
                    }

                    // Rechte Spalte: Kurze Einführung & Shortcuts
                    cols[1].label(RichText::new("Erste Schritte").size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(8.0);
                    cols[1].label(RichText::new("1. Öffne links einen Projektordner im Explorer.").color(TEXT_BRIGHT));
                    cols[1].label(RichText::new("2. Wähle eine Datei – Highlighting & Vorschläge starten automatisch.").color(TEXT_BRIGHT));
                    cols[1].label(RichText::new("3. Nutze die KI-Agenten rechts (Planner, Coder, Reviewer).").color(TEXT_BRIGHT));
                    cols[1].add_space(16.0);

                    cols[1].label(RichText::new("Wichtige Tastenkürzel").size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(6.0);
                    for (keys, desc) in [
                        ("Strg + F / H", "Suchen & Ersetzen"),
                        ("Strg + Umschalt + F", "Globale Suche"),
                        ("Strg + G", "Gehe zu Zeile"),
                        ("Tab / ↑↓", "Autovervollständigung"),
                        ("F5 / F10 / F11", "Debuggen / Over / Into"),
                    ] {
                        cols[1].horizontal(|ui| {
                            ui.monospace(RichText::new(keys).color(ACCENT_BLUE).size(11.5));
                            ui.label(RichText::new(format!("– {}", desc)).color(TEXT_MUTED).size(11.5));
                        });
                    }
                });
                        ui.add_space(24.0);
                        ui.separator();
                        ui.add_space(16.0);
                        ui.label(RichText::new("Exemplarische Vorgehensweisen").size(18.0).strong().color(Color32::WHITE));
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            for (page_id, icon, title, sub, badge) in [
                                (1u8, "01", "Erste Schritte mit CodeCraft", "Projektordner öffnen, Explorer nutzen, Dateien anlegen und den Workflow einrichten", None),
                                (2u8, "02", "Grundlagen erlernen", "Registerkarten, Kontextmenüs, globale Suche und die wichtigsten Tastenkürzel", None),
                                (3u8, "03", "Lokale KI & APIs (Ollama)", "Ollama automatisch erkennen, Modelle herunterladen und Cloud-Anbieter verwalten", Some("Neu")),
                                (4u8, "04", "KI-Agenten & Autopilot", "Arbeitsmodi Fragen, Smart und Auto sowie die Rollen Planner, Coder und Reviewer", None),
                                (5u8, "05", "Terminal & Build-Workflows", "Integriertes PTY-Terminal, Cargo-Builds, Git und Hintergrund-Downloads", None),
                                (6u8, "06", "Debuggen & Tests", "Breakpoints setzen, Schritt-für-Schritt-Steuerung mit F5/F10/F11 und Fehler finden", None),
                            ] {
                                let resp = egui::Frame::none()
                                    .fill(Color32::from_rgb(34, 36, 42))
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
                                            let stroke = Stroke::new(1.5_f32, ACCENT_BLUE);
                                            match page_id {
                                                1 => {
                                                    // Stern / Plus-Diamond (Erste Schritte)
                                                    p.line_segment([c + egui::vec2(0.0, -6.5), c + egui::vec2(0.0, 6.5)], stroke);
                                                    p.line_segment([c + egui::vec2(-6.5, 0.0), c + egui::vec2(6.5, 0.0)], stroke);
                                                    p.line_segment([c + egui::vec2(-4.5, -4.5), c + egui::vec2(4.5, 4.5)], Stroke::new(1.2_f32, ACCENT_BLUE));
                                                    p.line_segment([c + egui::vec2(-4.5, 4.5), c + egui::vec2(4.5, -4.5)], Stroke::new(1.2_f32, ACCENT_BLUE));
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
                                                    p.circle_filled(c, 2.0, ACCENT_BLUE);
                                                    p.circle_filled(c + egui::vec2(0.0, -7.5), 1.3, ACCENT_BLUE);
                                                    p.circle_filled(c + egui::vec2(0.0, 7.5), 1.3, ACCENT_BLUE);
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
                                                    ui.label(RichText::new(title).strong().size(13.5).color(Color32::WHITE));
                                                    if let Some(tag) = badge {
                                                        ui.add_space(6.0);
                                                        egui::Frame::none()
                                                            .fill(ACCENT_BLUE)
                                                            .rounding(Rounding::same(3.0))
                                                            .inner_margin(Margin::symmetric(5.0, 1.0))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(tag).size(10.0).color(Color32::WHITE));
                                                            });
                                                    }
                                                });
                                                ui.label(RichText::new(sub).size(11.5).color(TEXT_MUTED));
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
                }
            });
        } else if m.tabs.get(m.active_tab).is_some() {
            let split_tab_titles: Vec<(usize, String)> = m
                .tabs
                .iter()
                .enumerate()
                .map(|(i, t)| (i, t.title.clone()))
                .collect();
            let active_idx = m.active_tab;
            let split_idx_opt = m.split_tab.filter(|&i| i != active_idx && i < m.tabs.len());
            let (tab, mut split_tab_opt) = if let Some(s_idx) = split_idx_opt {
                if active_idx < s_idx {
                    let (left, right) = m.tabs.split_at_mut(s_idx);
                    (&mut left[active_idx], Some(&mut right[0]))
                } else {
                    let (left, right) = m.tabs.split_at_mut(active_idx);
                    (&mut right[0], Some(&mut left[s_idx]))
                }
            } else {
                (&mut m.tabs[active_idx], None)
            };
            let fname = tab
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| tab.title.clone());

            // 1. BILD-VORSCHAU im Editor für .png, .jpg, .webp, .gif, .bmp
            if is_image_file(&fname) {
                if let Some(img_path) = tab.path.clone() {
                    if !m.image_tex_cache.contains_key(&img_path) {
                        if let Some(tex) = load_image_texture(ctx, &img_path) {
                            m.image_tex_cache.insert(img_path.clone(), tex);
                        }
                    }
                    egui::Frame::none()
                        .fill(BG_EDITOR)
                        .inner_margin(Margin::same(24.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::both().show(ui, |ui| {
                                ui.label(RichText::new(format!("Bild-Vorschau: {}", fname)).color(ACCENT_BLUE).strong());
                                ui.add_space(10.0);
                                if let Some(tex) = m.image_tex_cache.get(&img_path) {
                                    let size = tex.size_vec2();
                                    let max_w = (ui.available_width() - 24.0).max(200.0);
                                    let scale = if size.x > max_w { max_w / size.x } else { 1.0 };
                                    ui.image((tex.id(), size * scale));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("{} × {} px", size.x as u32, size.y as u32)).size(11.0).color(TEXT_MUTED));

        


                                } else {
                                    ui.label(RichText::new("Bild konnte nicht geladen werden.").color(Color32::from_rgb(244, 135, 113)));
                                }
                            });
                        });
                }
            } else {
                // 2. Suchen & Ersetzen-Leiste (Strg+F / Strg+H)
                if m.show_find_bar {
                    egui::Frame::none()
                        .fill(BG_CHROME)
                        .inner_margin(Margin::symmetric(10.0, 4.0))
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Suchen:").size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.find_query));
                                ui.label(RichText::new("Ersetzen:").size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.replace_query));
                                if ui.small_button("Alle ersetzen").clicked() && !m.find_query.is_empty() {
                                    m.undo_stack.push(tab.content.clone());
                                    m.redo_stack.clear();
                                    let count = tab.content.matches(&m.find_query).count();
                                    tab.content = tab.content.replace(&m.find_query, &m.replace_query);
                                    tab.sync_rope();
                                    m.status_message = format!("{} Treffer ersetzt.", count);
                                }
                                if !m.find_query.is_empty() {
                                    let hits = tab.content.matches(&m.find_query).count();
                                    ui.label(RichText::new(format!("({} Treffer)", hits)).size(11.0).color(ACCENT_BLUE));
                                }
                                if ui.small_button("×").clicked() {
                                    m.show_find_bar = false;
                                }
                            });
                        });
                }

                // 3. Web-Dateien Kontext-Leiste (Code | Split | Vorschau | Browser)
                let is_web = fname.to_lowercase().ends_with(".html") || fname.to_lowercase().ends_with(".htm");
                if is_web {
                    egui::Frame::none()
                        .fill(BG_CHROME)
                        .inner_margin(Margin::symmetric(12.0, 4.0))
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut m.html_preview_mode, 0, "Code");
                                ui.selectable_value(&mut m.html_preview_mode, 1, "Split");
                                ui.selectable_value(&mut m.html_preview_mode, 2, "Vorschau");
                                ui.separator();
                                if ui.small_button("Im Browser öffnen").clicked() {
                                    if let Some(p) = &tab.path {
                                        controller::open_in_system_browser(p);
                                    }
                                }
                            });
                        });
                }

                // 4. Autovervollständigung mit Pfeiltasten & Tab-Übernahme
                let (ac_prefix, ac_items) = crate::autocomplete::suggest(&tab.content, &fname);
                let mut ac_accept: Option<String> = None;
                if !ac_items.is_empty() && (!is_web || m.html_preview_mode != 2) {
                    if m.ac_selected >= ac_items.len() {
                        m.ac_selected = 0;
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        m.ac_selected = (m.ac_selected + 1) % ac_items.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                        m.ac_selected = (m.ac_selected + ac_items.len() - 1) % ac_items.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Tab)) {
                        ac_accept = ac_items.get(m.ac_selected).cloned();
                    }

                    egui::Frame::none()
                        .fill(Color32::from_rgb(35, 39, 46))
                        .inner_margin(Margin::symmetric(10.0, 3.0))
                        .stroke(Stroke::new(1.0_f32, ACCENT_BLUE))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Tab / ↑↓:").size(11.0).color(ACCENT_BLUE));
                                for (i, item) in ac_items.iter().enumerate() {
                                    let selected = i == m.ac_selected;
                                    let btn = egui::Button::new(
                                        RichText::new(item).size(11.5).color(if selected { Color32::WHITE } else { TEXT_BRIGHT }),
                                    )
                                    .fill(if selected { BG_BUTTON_BLUE } else { Color32::from_rgb(45, 48, 55) });
                                    if ui.add(btn).clicked() {
                                        ac_accept = Some(item.clone());
                                    }
                                }
                            });
                        });
                }
                if let Some(chosen) = ac_accept {
                    m.undo_stack.push(tab.content.clone());
                    m.redo_stack.clear();
                    if tab.content.ends_with(&ac_prefix) {
                        let new_len = tab.content.len() - ac_prefix.len();
                        tab.content.truncate(new_len);
                    }
                    tab.content.push_str(&chosen);
                    tab.sync_rope();
                }

                // 4b. Split-Editor-Steuerung (2 Dateien nebeneinander)
                ui.horizontal(|ui| {
                    let split_active = m.split_tab.is_some();
                    if ui
                        .small_button(if split_active { "✕ Split schließen" } else { "◫ Split-Editor" })
                        .on_hover_text("Zweite Datei rechts daneben anzeigen")
                        .clicked()
                    {
                        if split_active {
                            m.split_tab = None;
                        } else if split_tab_titles.len() > 1 {
                            m.split_tab = Some((m.active_tab + 1) % split_tab_titles.len());
                        } else {
                            m.split_tab = Some(m.active_tab);
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut m.auto_save, RichText::new("Auto-Save").size(11.0).color(TEXT_MUTED))
                        .on_hover_text("Änderungen automatisch in die Datei schreiben");
                    if let Some(s_idx) = m.split_tab {
                        if split_tab_titles.len() > 1 {
                            let cur_title = split_tab_titles
                                .iter()
                                .find(|(i, _)| *i == s_idx)
                                .map(|(_, title)| title.clone())
                                .unwrap_or_else(|| "Tab".into());
                            egui::ComboBox::from_id_salt("split_tab_combo")
                                .selected_text(format!("Rechts: {}", cur_title))
                                .show_ui(ui, |ui| {
                                    for (i, title) in &split_tab_titles {
                                        ui.selectable_value(&mut m.split_tab, Some(*i), title);
                                    }
                                });
                        }
                    }
                });

                // 5. Editor mit ZEILENNUMMERN-SPALTE + Syntax-Highlighting
                let mode = if is_web { m.html_preview_mode } else { 0 };
                egui::Frame::none()
                    .fill(BG_EDITOR)
                    .inner_margin(Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                            let mut job = crate::highlight::highlight_to_layout_job(string, &fname, 13.5);
                            job.wrap.max_width = wrap_width;
                            ui.fonts(|f| f.layout_job(job))
                        };

                        match mode {
                            0 => {
                                egui::ScrollArea::both().show(ui, |ui| {
                                    ui.horizontal_top(|ui| {
                                        // Interaktive Gutter-Spalte: Breakpoints + Git-Diff-Balken + Zeilennummern
                                        let line_count = tab.content.lines().count().max(1);
                                        let file_path_opt = tab.path.clone();
                                        let git_diff_map = file_path_opt
                                            .as_deref()
                                            .map(crate::git::diff_lines)
                                            .unwrap_or_default();

                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            let font = egui::FontId::monospace(13.5);
                                            let row_h = ui.fonts(|f| f.row_height(&font));
                                            for n in 1..=line_count {
                                                let has_bp = file_path_opt
                                                    .as_deref()
                                                    .map(|p| m.debug.has_breakpoint(p, n))
                                                    .unwrap_or(false);
                                                let is_cur = file_path_opt
                                                    .as_ref()
                                                    .and_then(|p| m.debug.current_line.as_ref().map(|(cp, cl)| cp == p && *cl == n))
                                                    .unwrap_or(false);

                                                let (rect, resp) = ui.allocate_exact_size(
                                                    egui::vec2(52.0, row_h),
                                                    egui::Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(42, 46, 54));
                                                }
                                                if is_cur {
                                                    ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(55, 148, 255, 45));
                                                }
                                                let diag_prefix = format!("Zeile {}:", n);
                                                let diag_msg = m.lsp.diagnostics.iter().find(|d| d.starts_with(&diag_prefix));
                                                // Breakpoint-Punkt oder LSP-Diagnostic-Marker
                                                if has_bp {
                                                    ui.painter().circle_filled(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        4.5,
                                                        Color32::from_rgb(229, 83, 75),
                                                    );
                                                } else if diag_msg.is_some() {
                                                    ui.painter().text(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        egui::Align2::CENTER_CENTER,
                                                        "⚠",
                                                        egui::FontId::monospace(10.0),
                                                        Color32::from_rgb(229, 192, 123),
                                                    );
                                                } else if is_cur {
                                                    ui.painter().text(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        egui::Align2::CENTER_CENTER,
                                                        "▶",
                                                        egui::FontId::monospace(10.0),
                                                        ACCENT_BLUE,
                                                    );
                                                }
                                                // Zeilennummer
                                                ui.painter().text(
                                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                                    egui::Align2::RIGHT_CENTER,
                                                    format!("{}", n),
                                                    font.clone(),
                                                    if is_cur { TEXT_BRIGHT } else { TEXT_MUTED },
                                                );
                                                // Exakter Git-Diff-Balken am rechten Rand (A=Grün, M=Blau, D=Rot)
                                                if let Some(kind) = git_diff_map.get(&n) {
                                                    let diff_color = match kind {
                                                        'A' => Color32::from_rgb(115, 201, 145),
                                                        'D' => Color32::from_rgb(229, 83, 75),
                                                        _ => ACCENT_BLUE,
                                                    };
                                                    let bar = egui::Rect::from_min_max(
                                                        egui::pos2(rect.right() - 3.0, rect.top() + 1.0),
                                                        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
                                                    );
                                                    ui.painter().rect_filled(bar, 0.0, diff_color);
                                                }
                                                if let Some(msg) = diag_msg {
                                                    resp.on_hover_text(msg);
                                                } else if resp.clicked() {
                                                    if let Some(p) = file_path_opt.as_deref() {
                                                        m.debug.toggle_breakpoint(p, n);
                                                    }
                                                }
                                            }
                                        });
                                        ui.add_space(6.0);
                                        let before = tab.content.clone();
                                        let r = ui.add_sized(
                                            ui.available_size(),
                                            egui::TextEdit::multiline(&mut tab.content)
                                                .font(egui::FontId::monospace(13.5))
                                                .frame(false)
                                                .code_editor()
                                                .lock_focus(true)
                                                .layouter(&mut layouter),
                                        );
                                        if r.changed() {
                                            m.undo_stack.push(before);
                                            if m.undo_stack.len() > 100 {
                                                m.undo_stack.remove(0);
                                            }
                                            m.redo_stack.clear();
                                            tab.sync_rope();
                                            if m.auto_save {
                                                if let Some(p) = tab.path.as_deref() {
                                                    let _ = std::fs::write(p, &tab.content);
                                                }
                                            }
                                        }
                                    });
                                });
                                // Rechte Split-Editor-Spalte, falls aktiviert
                                if let Some(split_tab_data) = split_tab_opt.as_deref_mut() {
                                            ui.separator();
                                            let s_fname = split_tab_data
                                                .path
                                                .as_ref()
                                                .and_then(|p| p.file_name())
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| split_tab_data.title.clone());
                                            let mut s_layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                                let mut job = crate::highlight::highlight_to_layout_job(string, &s_fname, 13.5);
                                                job.wrap.max_width = wrap_width;
                                                ui.fonts(|f| f.layout_job(job))
                                            };
                                            egui::ScrollArea::both()
                                                .id_salt("split_editor_scroll")
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(format!("◫ {}", s_fname))
                                                            .size(11.0)
                                                            .color(ACCENT_BLUE),
                                                    );
                                                    let sr = ui.add_sized(
                                                        ui.available_size(),
                                                        egui::TextEdit::multiline(&mut split_tab_data.content)
                                                            .font(egui::FontId::monospace(13.5))
                                                            .frame(false)
                                                            .code_editor()
                                                            .layouter(&mut s_layouter),
                                                    );
                                                    if sr.changed() {
                                                        split_tab_data.sync_rope();
                                                    }
                                                });
                                }
                            }
                            1 => {
                                ui.columns(2, |cols| {
                                    egui::ScrollArea::both().id_salt("split_code").show(&mut cols[0], |ui| {
                                        let r = ui.add_sized(
                                            ui.available_size(),
                                            egui::TextEdit::multiline(&mut tab.content)
                                                .font(egui::FontId::monospace(13.5))
                                                .frame(false)
                                                .code_editor()
                                                .layouter(&mut layouter),
                                        );
                                        if r.changed() {
                                            tab.sync_rope();
                                        }
                                    });
                                    egui::ScrollArea::vertical().id_salt("split_prev").show(&mut cols[1], |ui| {
                                        ui.label(RichText::new("Live-Vorschau (Text-Extrakt)").color(ACCENT_BLUE).strong());
                                        ui.separator();
                                        let mut in_tag = false;
                                        let mut plain = String::new();
                                        for ch in tab.content.chars() {
                                            match ch {
                                                '<' => in_tag = true,
                                                '>' => { in_tag = false; plain.push(' '); }
                                                _ if !in_tag => plain.push(ch),
                                                _ => {}
                                            }
                                        }
                                        ui.label(RichText::new(plain.trim()).size(18.0).color(Color32::WHITE));
                                    });
                                });
                            }
                            _ => {
                                egui::ScrollArea::vertical().id_salt("full_prev").show(ui, |ui| {
                                    ui.label(RichText::new("Vorschau (für CSS/JS 'Im Browser öffnen' nutzen)").color(TEXT_MUTED).size(11.5));
                                    ui.separator();
                                    let mut in_tag = false;
                                    let mut plain = String::new();
                                    for ch in tab.content.chars() {
                                        match ch {
                                            '<' => in_tag = true,
                                            '>' => { in_tag = false; plain.push(' '); }
                                            _ if !in_tag => plain.push(ch),
                                            _ => {}
                                        }
                                    }
                                    ui.label(RichText::new(plain.trim()).size(22.0).color(Color32::WHITE));
                                });
                            }
                        }
                    });
            }
        }

    });

    if m.show_goto_line {
        let mut close = false;
        egui::Window::new("Gehe zu Zeile...")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .show(ctx, |ui| {
                ui.label("Zeilennummer eingeben:");
                let r = ui.text_edit_singleline(&mut m.goto_line_input);
                if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button("Springen").clicked() {
                    if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                        m.status_message = format!("Gesprungen zu Zeile {}", line_no);
                    }
                    close = true;
                }
                if ui.button("Abbrechen").clicked() {
                    close = true;
                }
            });
        if close {
            m.show_goto_line = false;
        }
    }





    if m.show_api_dialog {
        let mut close_api = false;
        let mut remove_idx: Option<usize> = None;

        if m.selected_api_idx >= m.llm_profiles.len() {
            m.selected_api_idx = 0;
        }

        egui::Window::new("KI-Anbieter & Modelle")
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .show(ctx, |ui| {
                // Klare 3-Tab-Navigation
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.api_dialog_tab, 0, "  Meine Provider  ");
                    ui.selectable_value(&mut m.api_dialog_tab, 1, "  + Hinzufügen (Presets)  ");
                    ui.selectable_value(&mut m.api_dialog_tab, 2, "  Lokale KI (Ollama)  ");
                });
                ui.separator();

                match m.api_dialog_tab {
                    0 => {
                        // Kompakte Provider-Liste oben
                        ui.label(RichText::new("Wähle ein Profil zum Bearbeiten:").size(11.0).color(TEXT_MUTED));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for (idx, p) in m.llm_profiles.iter().enumerate() {
                                let ready = p.is_ready();
                                let dot = if ready { "●" } else { "○" };
                                let label = format!("{} {} [{}]", dot, p.name, p.kind_badge());
                                let is_sel = m.selected_api_idx == idx;
                                let btn = egui::Button::new(
                                    RichText::new(label)
                                        .size(11.5)
                                        .color(if is_sel {
                                            Color32::WHITE
                                        } else if ready {
                                            Color32::from_rgb(137, 209, 133)
                                        } else {
                                            TEXT_MUTED
                                        }),
                                )
                                .fill(if is_sel { ACCENT_BLUE } else { Color32::from_rgb(40, 42, 48) });
                                if ui.add(btn).clicked() {
                                    m.selected_api_idx = idx;
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);

                        // Nur das ausgewählte Profil im Formular anzeigen
                        let profiles_len = m.llm_profiles.len();
                        if let Some(p) = m.llm_profiles.get_mut(m.selected_api_idx) {
                            let is_sel_idx = m.selected_api_idx;
                            egui::Frame::none()
                                .fill(Color32::from_rgb(34, 36, 42))
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let status_txt = if p.is_ready() {
                                            RichText::new("● Einsatzbereit").size(11.0).color(Color32::from_rgb(80, 200, 120))
                                        } else {
                                            RichText::new("○ API-Key fehlt").size(11.0).color(Color32::from_rgb(230, 170, 80))
                                        };
                                        ui.label(RichText::new(&p.name).strong().size(13.0).color(TEXT_BRIGHT));
                                        ui.add_space(8.0);
                                        ui.label(status_txt);
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if profiles_len > 1 && ui.small_button("🗑 Entfernen").clicked() {
                                                remove_idx = Some(is_sel_idx);
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                    egui::Grid::new("selected_api_grid")
                                        .num_columns(2)
                                        .spacing([12.0, 6.0])
                                        .show(ui, |ui| {
                                            ui.label("Name:");
                                            ui.text_edit_singleline(&mut p.name);
                                            ui.end_row();

                                            ui.label("Typ:");
                                            egui::ComboBox::from_id_salt("selected_api_kind")
                                                .selected_text(p.kind_badge())
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Ollama, "Ollama");
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::OpenAiCompat, "OpenAI-API");
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Anthropic, "Anthropic");
                                                });
                                            ui.end_row();

                                            ui.label("Base URL:");
                                            ui.text_edit_singleline(&mut p.base_url);
                                            ui.end_row();

                                            ui.label("Modell:");
                                            ui.text_edit_singleline(&mut p.model);
                                            ui.end_row();

                                            ui.label("ENV-Var:");
                                            ui.text_edit_singleline(&mut p.api_key_env);
                                            ui.end_row();

                                            ui.label("API-Key:");
                                            ui.add(egui::TextEdit::singleline(&mut p.api_key).password(true).hint_text("optional, falls ENV-Var gesetzt"));
                                            ui.end_row();
                                        });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("🔌 Verbindung testen").clicked() {
                                            match crate::llm::test_profile_connection(p) {
                                                Ok(msg) => m.api_test_status = format!("✔ {}: {}", p.name, msg),
                                                Err(err) => m.api_test_status = format!("✖ {}: {}", p.name, err),
                                            }
                                        }
                                        if ui.button("Als aktiv im Chat setzen").clicked() {
                                            m.active_llm_profile = is_sel_idx;
                                            m.api_test_status = format!("✔ '{}' ist jetzt im Chat aktiv.", p.name);
                                        }
                                    });
                                });
                        }
                    }

                    1 => {
                        ui.label(RichText::new("Klicke auf einen Anbieter, um ihn zu deiner Liste hinzuzufügen:").size(11.5).color(TEXT_BRIGHT));
                        ui.add_space(8.0);
                        for preset in crate::llm::preset_profiles() {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(34, 36, 42))
                                .rounding(Rounding::same(5.0))
                                .inner_margin(Margin::symmetric(10.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&preset.name).strong().color(TEXT_BRIGHT));
                                            ui.label(RichText::new(format!("{} · {}", preset.kind_badge(), preset.model)).size(10.5).color(TEXT_MUTED));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .add(egui::Button::new(RichText::new("+ Hinzufügen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                                .clicked()
                                            {
                                                m.llm_profiles.push(preset);
                                                m.selected_api_idx = m.llm_profiles.len() - 1;
                                                m.api_dialog_tab = 0;
                                                m.api_test_status = "Preset hinzugefügt — trage hier deinen API-Key ein & klicke auf Speichern.".into();
                                            }
                                        });
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        ui.add_space(4.0);
                        if ui.button("+ Eigenes OpenAI-kompatibles Profil (LM Studio, vLLM, Proxy...)").clicked() {
                            m.llm_profiles.push(crate::llm::LlmProviderProfile {
                                name: "Neuer Provider".into(),
                                kind: crate::llm::LlmProviderKind::OpenAiCompat,
                                base_url: "http://127.0.0.1:1234/v1".into(),
                                model: "local-model".into(),
                                api_key_env: String::new(),
                                api_key: String::new(),
                            });
                            m.selected_api_idx = m.llm_profiles.len() - 1;
                            m.api_dialog_tab = 0;
                        }
                    }

                    _ => {
                        let ollama_installed = std::process::Command::new("which")
                            .arg("ollama")
                            .output()
                            .map(|o| o.status.success())
                            .unwrap_or(false);

                        if !ollama_installed {
                            ui.label(RichText::new("Ollama ist auf diesem System noch nicht installiert.").color(TEXT_BRIGHT));
                            ui.add_space(6.0);
                            if ui
                                .add(egui::Button::new(RichText::new("⬇ Ollama jetzt installieren").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                .clicked()
                            {
                                controller::start_terminal_command_async(m, "curl -fsSL https://ollama.com/install.sh | sh");
                            }
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("● Ollama ist installiert").strong().color(Color32::from_rgb(80, 200, 120)));
                                if ui.button("▶ Server starten").clicked() {
                                    controller::start_terminal_command_async(
                                        m,
                                        "nohup ollama serve >/tmp/ollama.log 2>&1 & echo 'Ollama gestartet (Log: /tmp/ollama.log)'",
                                    );
                                }
                            });
                            ui.add_space(8.0);
                            ui.label(RichText::new("Schnell-Download beliebter Modelle:").size(11.5).color(TEXT_BRIGHT));
                            ui.horizontal_wrapped(|ui| {
                                for model in ["qwen2.5-coder:7b", "gemma2:9b", "llama3", "deepseek-r1:14b"] {
                                    if ui.button(format!("⬇ {}", model)).clicked() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", model));
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label("Eigenes Modell-Tag:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut m.pull_model_input)
                                        .desired_width(210.0)
                                        .hint_text("z. B. mistral:latest"),
                                );
                                if ui.button("⬇ Pull").clicked() {
                                    let tag = m.pull_model_input.trim().to_string();
                                    if !tag.is_empty() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", tag));
                                        m.pull_model_input.clear();
                                    }
                                }
                            });
                        }
                    }
                }

                if let Some(idx) = remove_idx {
                    if m.llm_profiles.len() > 1 {
                        m.llm_profiles.remove(idx);
                        if m.selected_api_idx >= m.llm_profiles.len() {
                            m.selected_api_idx = m.llm_profiles.len() - 1;
                        }
                        if m.active_llm_profile >= m.llm_profiles.len() {
                            m.active_llm_profile = 0;
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                if !m.api_test_status.is_empty() {
                    ui.label(RichText::new(&m.api_test_status).size(11.0).color(ACCENT_BLUE));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("Speichern").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                        .clicked()
                    {
                        match crate::llm::save_profiles(&m.llm_profiles) {
                            Ok(()) => m.api_test_status = "✔ Gespeichert in ~/.config/codecraft/providers.json".into(),
                            Err(e) => m.api_test_status = format!("✖ Speicherfehler: {}", e),
                        }
                    }
                    if ui.button("Schließen").clicked() {
                        close_api = true;
                    }
                });
            });

        if close_api {
            m.show_api_dialog = false;
        }
    }

    if m.show_port_dialog {
        let mut close_port = false;
        let mut add_port = false;
        egui::Window::new("Port weiterleiten")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("add_port_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label("Port (z. B. 11434):");
                    ui.text_edit_singleline(&mut m.new_port_input);
                    ui.end_row();

                    ui.label("Name (optional):");
                    ui.text_edit_singleline(&mut m.new_port_label);
                    ui.end_row();
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new("Hinzufügen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                        .clicked()
                    {
                        add_port = true;
                    }
                    if ui.button("Abbrechen").clicked() {
                        close_port = true;
                    }
                });
            });
        if add_port {
            if let Ok(port_num) = m.new_port_input.trim().parse::<u16>() {
                let label = if m.new_port_label.trim().is_empty() {
                    format!("Dienst {}", port_num)
                } else {
                    m.new_port_label.trim().to_string()
                };
                let addr = format!("127.0.0.1:{}", port_num);
                let active = std::net::TcpStream::connect_timeout(
                    &addr.parse().unwrap(),
                    std::time::Duration::from_millis(120),
                )
                .is_ok();
                m.forwarded_ports.push(crate::model::ForwardedPort {
                    port: port_num,
                    label,
                    active,
                });
                m.new_port_input.clear();
                m.new_port_label.clear();
                close_port = true;
            }
        }
        if close_port {
            m.show_port_dialog = false;
        }
    }

    if m.show_docs_menu {
        let mut close_docs = false;
        let mut open_name: Option<&str> = None;
        egui::Window::new("CodeCraft Dokumentation")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(RichText::new("Direkt als Tab im Editor öffnen:").size(11.0).color(TEXT_MUTED));
                ui.add_space(4.0);
                for (file, desc) in [
                    ("README.md", "Projekt-Übersicht & Schnellstart"),
                    ("ARCHITECTURE.md", "Aufbau der src/-Module"),
                    ("EXTENSIONS.md", "Open VSX, .vsix & lokale Plugins"),
                    ("AGENTS.md", "Agenten-Loop & Tool-Schema"),
                ] {
                    ui.horizontal(|ui| {
                        if ui.button(file).clicked() {
                            open_name = Some(file);
                            close_docs = true;
                        }
                        ui.label(RichText::new(desc).size(10.5).color(TEXT_MUTED));
                    });
                }
                ui.add_space(6.0);
                if ui.button("Schließen").clicked() {
                    close_docs = true;
                }
            });
        if let Some(f) = open_name {
            controller::open_doc_file(m, f);
        }
        if close_docs {
            m.show_docs_menu = false;
        }
    }

    if m.show_new_ext_dialog {
        let mut close_dialog = false;
        let mut create_now = false;
        egui::Window::new("Neue CodeCraft-Erweiterung")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("Legt ein lokales Plugin-Grundgerüst in ~/.codecraft/extensions/<id>/ an (inkl. package.json & README.md):")
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.label(
                    RichText::new("• snippet → snippets.json   • theme → theme.json   • mcp → Agenten-/Tool-Basis")
                        .size(10.5)
                        .color(ACCENT_BLUE),
                );
                ui.add_space(6.0);
                egui::Grid::new("new_ext_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label("Name:");
                    ui.text_edit_singleline(&mut m.new_ext_name);
                    ui.end_row();

                    ui.label("ID (Ordner):");
                    ui.text_edit_singleline(&mut m.new_ext_id);
                    ui.end_row();

                    ui.label("Typ:");
                    ui.horizontal(|ui| {
                        for k in ["snippet", "theme", "mcp"] {
                            ui.selectable_value(&mut m.new_ext_kind, k.to_string(), k);
                        }
                    });
                    ui.end_row();

                    ui.label("Beschreibung:");
                    ui.text_edit_singleline(&mut m.new_ext_desc);
                    ui.end_row();
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Erstellen").clicked() {
                        create_now = true;
                    }
                    if ui.button("Abbrechen").clicked() {
                        close_dialog = true;
                    }
                });
            });

        if create_now {
            let id = m.new_ext_id.trim().to_string();
            let name = m.new_ext_name.trim().to_string();
            let kind = m.new_ext_kind.clone();
            let desc = m.new_ext_desc.trim().to_string();
            if !id.is_empty() && !name.is_empty() {
                if controller::create_extension_scaffold(m, &id, &name, &kind, &desc).is_ok() {
                    m.ext_search_query = "@installed".to_string();
                    close_dialog = true;
                }
            }
        }
        if close_dialog {
            m.show_new_ext_dialog = false;
        }
    }

    if let Some(ext_name) = m.active_ext_detail.clone() {
        let mut close_ext = false;
        egui::Window::new(format!("Erweiterung: {}", ext_name))
            .collapsible(false)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                if let Some(ext) = m.extensions.iter_mut().find(|e| e.name == ext_name) {
                    ui.label(RichText::new(&ext.name).size(18.0).strong().color(Color32::WHITE));
                    ui.add(egui::Label::new(RichText::new(&ext.description).color(TEXT_BRIGHT)).wrap());
                    ui.add_space(10.0);
                    let btn_label = if ext.installed { "Deinstallieren" } else { "Installieren (.vsix)" };
                    if ui.add(egui::Button::new(RichText::new(btn_label).color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        ext.installed = !ext.installed;
                        m.status_message = if ext.installed {
                            format!("Erweiterung '{}' aktiviert.", ext.name)
                        } else {
                            format!("Erweiterung '{}' entfernt.", ext.name)
                        };
                    }
                }
                ui.add_space(8.0);
                if ui.button("Schließen").clicked() {
                    close_ext = true;
                }
            });
        if close_ext {
            m.active_ext_detail = None;
        }
    }

    if m.git.show_clone_dialog {
        let mut close_clone = false;
        egui::Window::new("Repository klonen")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label("GitHub- / Git-URL:");
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_url).hint_text("https://github.com/user/repo.git"));
                ui.add_space(6.0);
                ui.label("Zielordner (optional):");
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_target).hint_text("/home/rene/projekte/mein-repo"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new("Klonen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        let url = m.git.clone_url.clone();
                        let target = m.git.clone_target.clone();
                        match m.git.clone_repo(&url, &target) {
                            Ok(path) => {
                                m.status_message = format!("Geklont: {}", path.display());
                                close_clone = true;
                            }
                            Err(e) => {
                                m.git.last_output = e;
                            }
                        }
                    }
                    if ui.button("Abbrechen").clicked() {
                        close_clone = true;
                    }
                });
            });
        if close_clone {
            m.git.show_clone_dialog = false;
        }
    }

    // Befehlspalette (Strg+Umschalt+P)
    if m.show_palette {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            m.show_palette = false;
        }
        let mut chosen_cmd: Option<Command> = None;
        egui::Window::new("Befehlspalette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 52.0))
            .fixed_size(egui::vec2(480.0, 300.0))
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(37, 37, 38))
                    .rounding(Rounding::same(6.0))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::same(10.0)),
            )
            .show(ctx, |ui| {
                let edit = ui.add_sized(
                    [ui.available_width(), 26.0],
                    egui::TextEdit::singleline(&mut m.palette_query)
                        .hint_text("Befehl eingeben… (Esc zum Schließen)"),
                );
                edit.request_focus();

                let q = m.palette_query.trim().to_lowercase();
                let entries: Vec<_> = Command::palette_entries()
                    .into_iter()
                    .filter(|(label, _, _)| q.is_empty() || label.to_lowercase().contains(&q))
                    .collect();

                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some((_, _, cmd)) = entries.first() {
                        chosen_cmd = Some(cmd.clone());
                    }
                }

                ui.add_space(6.0);
                ui.separator();
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    if entries.is_empty() {
                        ui.label(RichText::new("Keine passenden Befehle gefunden.").color(TEXT_MUTED).size(12.0));
                    }
                    for (label, shortcut, cmd) in entries {
                        let resp = ui
                            .horizontal(|ui| {
                                ui.label(RichText::new(label).color(TEXT_BRIGHT).size(12.5));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.monospace(RichText::new(shortcut).color(TEXT_MUTED).size(11.0));
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            chosen_cmd = Some(cmd);
                        }
                    }
                });
            });

        if let Some(cmd) = chosen_cmd {
            m.show_palette = false;
            m.palette_query.clear();
            controller::execute_command(m, cmd, ctx);
        }
    }

    if m.show_about {
        let mut open = m.show_about;
        egui::Window::new("Über CodeCraft")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("CodeCraft IDE").size(18.0).strong().color(ACCENT_BLUE));
                ui.label(RichText::new("Version 0.1.0 · Native Rust / egui").size(12.0).color(TEXT_MUTED));
                ui.label(RichText::new("Autor: MrSyreal · ArtCraft Suite").size(12.0).color(TEXT_BRIGHT));
                ui.hyperlink_to("GitHub: github.com/MrSyreal/codecraft", "https://github.com/MrSyreal/codecraft");
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                let ws_str = m
                    .workspace_root
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Kein Ordner geöffnet".into());
                ui.label(RichText::new(format!("Workspace: {}", ws_str)).size(12.0).color(TEXT_BRIGHT));
                ui.label(RichText::new(format!("LSP-Server: {}", m.lsp.language)).size(12.0).color(TEXT_BRIGHT));
                ui.label(RichText::new(format!("LLM-Endpunkt: {}", m.active_endpoint_info)).size(12.0).color(TEXT_BRIGHT));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Schließen").clicked() {
                        m.show_about = false;
                    }
                });
            });
        if !open {
            m.show_about = false;
        }
    }


    if let Some(close_i) = m.pending_close_tab {
        let mut keep_open = true;
        let tab_title = m.tabs.get(close_i)
            .and_then(|t| t.path.as_ref())
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unbenannt".into());
        egui::Window::new("Ungespeicherte Änderungen")
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("'{}' hat ungespeicherte Änderungen.", tab_title)).size(13.0).color(TEXT_BRIGHT));
                ui.label(RichText::new("Möchtest du die Datei vor dem Schließen speichern?").size(12.0).color(TEXT_MUTED));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Speichern & Schließen").clicked() {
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
                    if ui.button("Verwerfen").clicked() {
                        if close_i < m.tabs.len() {
                            m.tabs.remove(close_i);
                        }
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                        m.pending_close_tab = None;
                    }
                    if ui.button("Abbrechen").clicked() {
                        m.pending_close_tab = None;
                    }
                });
            });
        if !keep_open {
            m.pending_close_tab = None;
        }
    }

    if m.show_goto_line {
        let mut open = m.show_goto_line;
        egui::Window::new("Gehe zu Zeile (Strg+G)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut m.goto_line_input)
                            .hint_text("Zeilennummer...")
                            .desired_width(140.0),
                    );
                    resp.request_focus();
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Springen").clicked() || enter {
                        if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                            let target = line_no.max(1);
                            m.status_message = format!("Sprung zu Zeile {}", target);
                        }
                        m.show_goto_line = false;
                    }
                });
            });
        if !open {
            m.show_goto_line = false;
        }
    }

}
