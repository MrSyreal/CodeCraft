use eframe::egui::{self, Color32, Margin, Rounding, Stroke};
use crate::controller;
use crate::model::{CodeCraftModel, LayoutDensity};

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
        .frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_chrome).inner_margin(Margin::symmetric(8.0, 4.0)).stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border)))
        .show(ctx, |ui| {
            // Native Optik: rahmenlose Menü-Buttons mit abgerundetem Hover-Effekt
            ui.spacing_mut().button_padding = egui::vec2(7.0, 3.0);
            ui.visuals_mut().button_frame = false;
            ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
            ui.visuals_mut().widgets.inactive.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.hovered.weak_bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.hovered.bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.hovered.bg_stroke = Stroke::NONE;
            ui.visuals_mut().widgets.hovered.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.active.weak_bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.active.bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.active.rounding = Rounding::same(5.0);
            ui.visuals_mut().widgets.open.weak_bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.open.bg_fill = crate::ui::theme::current(ctx).hover_bg;
            ui.visuals_mut().widgets.open.rounding = Rounding::same(5.0);
            ui.scope(|ui| {
                let row_rect = ui.max_rect();
                let total_w = row_rect.width();

                // Progressiver Overflow rechts: 4 Icons (Voll) -> 2 + ••• -> 1 + ••• -> ☰
                let right_visible: usize = if total_w >= 860.0 {
                    4
                } else if total_w >= 680.0 {
                    2
                } else if total_w >= 520.0 {
                    1
                } else {
                    0
                };
                let right_w: f32 = match right_visible {
                    4 => 118.0,
                    2 => 88.0,
                    1 => 60.0,
                    _ => 34.0,
                };

                let min_left_w = 58.0_f32;
                let max_center_w = (total_w - right_w - min_left_w - 16.0).max(40.0);
                let center_w = (total_w * 0.52).clamp(40.0, 780.0).min(max_center_w);
                let ideal_cx = (total_w - center_w) * 0.5;
                let min_cx = min_left_w + 6.0;
                let max_cx = (total_w - right_w - center_w - 8.0).max(min_cx);
                let center_x = ideal_cx.clamp(min_cx, max_cx);

                let left_rect = egui::Rect::from_min_max(
                    row_rect.min,
                    egui::pos2(row_rect.min.x + (center_x - 8.0).max(52.0), row_rect.max.y),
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

                // --- Command Center (Zurück/Vor + Pill-Suchleiste + Agent-Button) ---
                command_center::render(ui, ctx, m, center_rect);

                ui.allocate_new_ui(
                    egui::UiBuilder::new()
                        .max_rect(right_rect)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                    |ui| {
                        // Overflow-Button (••• oder ☰) ganz rechts, sobald nicht alle 4 Icons passen
                        if right_visible < 4 {
                            let is_hamburger = right_visible == 0;
                            let tip = if is_hamburger {
                                m.strings.tr("Layout Menu", "Layout-Menü")
                            } else {
                                m.strings.tr("More Layout Controls...", "Weitere Layout-Symbole...")
                            };
                            let pid = ui.make_persistent_id("vs_top_right_overflow");
                            let resp = vs_overflow_icon(ui, is_hamburger, tip);
                            if resp.clicked() {
                                ui.memory_mut(|mem| mem.toggle_popup(pid));
                            }
                            egui::popup_below_widget(
                                ui,
                                pid,
                                &resp,
                                egui::PopupCloseBehavior::CloseOnClickOutside,
                                |ui| {
                                    crate::ui::theme::chrome_popup_style(ui);
                                    ui.set_min_width(230.0);
                                    if right_visible < 1 {
                                        let lbl = format!(
                                            "{} {}",
                                            if m.show_right_chat { "✓" } else { "  " },
                                            m.strings.tr("Agent Chat (Ctrl+Alt+I)", "Agenten-Chat (Strg+Alt+I)")
                                        );
                                        if ui.button(lbl).clicked() {
                                            m.show_right_chat = !m.show_right_chat;
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                    }
                                    if right_visible < 2 {
                                        let lbl = format!(
                                            "{} {}",
                                            if m.show_left_sidebar { "✓" } else { "  " },
                                            m.strings.tr("Primary Side Bar (Ctrl+B)", "Linke Seitenleiste (Strg+B)")
                                        );
                                        if ui.button(lbl).clicked() {
                                            m.show_left_sidebar = !m.show_left_sidebar;
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                    }
                                    // Panel & Layout anpassen sind bei right_visible < 4 im Overflow
                                    let panel_lbl = format!(
                                        "{} {}",
                                        if m.show_bottom_panel { "✓" } else { "  " },
                                        m.strings.tr("Bottom Panel (Ctrl+J)", "Panel unten (Strg+J)")
                                    );
                                    if ui.button(panel_lbl).clicked() {
                                        m.show_bottom_panel = !m.show_bottom_panel;
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    ui.separator();
                                    let compact_now = matches!(m.layout_density, LayoutDensity::Compact);
                                    let dens_lbl = format!(
                                        "{} {}",
                                        if compact_now { "✓" } else { "  " },
                                        m.strings.tr("Compact Layout Density", "Kompaktes Layout")
                                    );
                                    if ui.button(dens_lbl).clicked() {
                                        let next = if compact_now {
                                            LayoutDensity::Default
                                        } else {
                                            LayoutDensity::Compact
                                        };
                                        controller::apply_layout_density(m, ctx, next);
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    if ui.button(m.strings.tr("Customize Layout...", "Layout anpassen...")).clicked() {
                                        m.show_settings = true;
                                        m.settings_category = 2;
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                },
                            );
                        }

                        if right_visible >= 1
                            && layout_icon(
                                ui,
                                m.show_right_chat,
                                2,
                                m.strings.tr("Agent Chat (Ctrl+Alt+I)", "Agent-Chat (Strg+Alt+I)"),
                            )
                        {
                            m.show_right_chat = !m.show_right_chat;
                        }
                        if right_visible >= 4
                            && layout_icon(
                                ui,
                                m.show_bottom_panel,
                                1,
                                m.strings.tr("Toggle Panel (Ctrl+J)", "Panel umschalten (Strg+J)"),
                            )
                        {
                            m.show_bottom_panel = !m.show_bottom_panel;
                        }
                        if right_visible >= 2
                            && layout_icon(
                                ui,
                                m.show_left_sidebar,
                                0,
                                m.strings.tr("Toggle Primary Side Bar (Ctrl+B)", "Linke Seitenleiste (Strg+B)"),
                            )
                        {
                            m.show_left_sidebar = !m.show_left_sidebar;
                        }
                        if right_visible >= 4 {
                            vs_layout_customize_button(ui, m);
                        }
                    },
                );
            });
        });

    // 2. STATUSLEISTE
    render_agent_window(ctx, m);
}
