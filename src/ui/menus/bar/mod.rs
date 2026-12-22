use eframe::egui::{self, Color32, Margin, Rounding, Stroke};
use crate::controller;
use crate::model::CodeCraftModel;

use crate::ui::menus::widgets::*;
use crate::ui::menus::agent_window::*;


mod command_center;
mod menu_strip;
mod quick_pick;

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::Z)) {
        m.word_wrap = !m.word_wrap;
    }
    if ctx.input(|i| i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::B)) {
        controller::terminal_run_build_task(m);
    }
    if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::F5)) {
        controller::terminal_run_active_file(m);
    } else if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::F5)) {
        controller::run_start_debugging(m);
    }
    if ctx.input(|i| !i.modifiers.any() && i.key_pressed(egui::Key::F9)) {
        controller::debug_toggle_breakpoint_at_cursor(m, ctx);
    }
    egui::TopBottomPanel::top("top_bar")
        .exact_height(34.0)
        .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(8.0, 4.0)).stroke(Stroke::new(1.0_f32, BORDER)))
        .show(ctx, |ui| {
            // VS-Code-Optik: rahmenlose Menü-Buttons mit abgerundetem Hover-Effekt
            ui.spacing_mut().button_padding = egui::vec2(7.0, 3.0);
            ui.visuals_mut().button_frame = false;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(58, 63, 72);
            ui.visuals_mut().widgets.hovered.bg_fill = Color32::from_rgb(58, 63, 72);
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
            ui.visuals_mut().widgets.hovered.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.active.weak_bg_fill = Color32::from_rgb(68, 74, 84);
            ui.visuals_mut().widgets.active.bg_fill = Color32::from_rgb(68, 74, 84);
            ui.visuals_mut().widgets.active.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.open.weak_bg_fill = Color32::from_rgb(62, 68, 78);
            ui.visuals_mut().widgets.open.bg_fill = Color32::from_rgb(62, 68, 78);
            ui.visuals_mut().widgets.open.rounding = Rounding::same(5.0);
            ui.scope(|ui| {
                let row_rect = ui.max_rect();
                let total_w = row_rect.width();
                let right_w = 118.0_f32;
                let center_w = (total_w * 0.46)
                    .clamp(250.0, 580.0)
                    .min((total_w - right_w - 72.0).max(180.0));
                let ideal_cx = (total_w - center_w) * 0.5;
                let min_cx = 64.0_f32;
                let max_cx = (total_w - right_w - center_w - 8.0).max(min_cx);
                let center_x = ideal_cx.clamp(min_cx, max_cx);

                let left_rect = egui::Rect::from_min_max(
                    row_rect.min,
                    egui::pos2(row_rect.min.x + (center_x - 8.0).max(56.0), row_rect.max.y),
                );
                let center_rect = egui::Rect::from_min_max(
                    egui::pos2(row_rect.min.x + center_x, row_rect.min.y),
                    egui::pos2(row_rect.min.x + center_x + center_w, row_rect.max.y),
                );
                let right_rect = egui::Rect::from_min_max(
                    egui::pos2(row_rect.max.x - right_w, row_rect.min.y),
                    row_rect.max,
                );
                menu_strip::render(ui, ctx, m, left_rect);

                // --- VS Code Command Center (Zurück/Vor + Pill-Suchleiste + Agent-Button) ---
                command_center::render(ui, ctx, m, center_rect);
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(right_rect).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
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
    render_agent_window(ctx, m);
}
