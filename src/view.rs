use crate::model::{BottomTab, CodeCraftModel, SidebarMode};
use eframe::egui::{self, Color32, Stroke};

const BG_EDITOR: Color32 = Color32::from_rgb(31, 31, 31);
const BG_INPUT: Color32 = Color32::from_rgb(42, 42, 42);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);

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






pub fn render(m: &mut CodeCraftModel, ctx: &egui::Context) {
    // Debug-Shortcuts wie in VS Code
    if ctx.input(|i| i.key_pressed(egui::Key::F5) && !i.modifiers.shift) {
        if m.debug.active {
            { let c = m.debug.cmd_continue().to_string(); m.active_pty_mut().send_line(&c); }
        } else if let Some(p) = m.tabs.get(m.active_tab).and_then(|t| t.path.clone()) {
            if let Some((eng, cmds)) = m.debug.start_commands_for_file(&p) {
                m.show_bottom_panel = true;
                m.bottom_tab = BottomTab::Terminal;
                m.debug.engine = eng;
                m.debug.active = true;
                for c in cmds {
                    m.active_pty_mut().send_line(&c);
                }
            }
        }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F5) && i.modifiers.shift) && m.debug.active {
        { let c = m.debug.cmd_stop().to_string(); m.active_pty_mut().send_line(&c); }
        m.debug.active = false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F10)) && m.debug.active {
        { let c = m.debug.cmd_step_over().to_string(); m.active_pty_mut().send_line(&c); }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F11) && !i.modifiers.shift) && m.debug.active {
        { let c = m.debug.cmd_step_into().to_string(); m.active_pty_mut().send_line(&c); }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::F11) && i.modifiers.shift) && m.debug.active {
        { let c = m.debug.cmd_step_out().to_string(); m.active_pty_mut().send_line(&c); }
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
    crate::ui::menus::render(ctx, m);
    crate::ui::status_bar::render(ctx, m);

    // 3. ACTIVITY BAR
    crate::ui::activity_bar::render(ctx, m);

    crate::ui::sidebar::render(ctx, m);

    // 6. UNTERES PANEL (mit echten umschaltbaren Tabs + oberer Zieh-Leiste!)
    crate::ui::bottom_panel::render(ctx, m);

    // 7. ZENTRALER EDITOR (mit Registerkarten / Tab-Leiste!)
    crate::ui::editor::render(ctx, m);

    crate::ui::dialogs::render(ctx, m);

    crate::ui::settings::render(ctx, m);

}
