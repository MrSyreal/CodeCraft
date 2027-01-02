use eframe::egui::{self, Margin, Stroke};
use crate::model::{BottomTab, CodeCraftModel};

use super::widgets::*;

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    m.live_stage.poll();
    super::browser_tab::render_floating_browser(ctx, m);
    if m.show_bottom_panel {
        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(false)
            .exact_height(m.bottom_panel_height)
            .frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_chrome).inner_margin(Margin::symmetric(10.0, 6.0)).stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border)))
            .show(ctx, |ui| {
                super::header::render_header(ui, ctx, m);
                ui.separator();
                match m.bottom_tab {
                    BottomTab::Terminal => super::terminal_tab::render_terminal_tab(ui, ctx, m),
                    BottomTab::Problems => super::diagnostics_tabs::render_problems(ui, m),
                    BottomTab::Output => super::diagnostics_tabs::render_output(ui, m),
                    BottomTab::DebugConsole => super::diagnostics_tabs::render_debug_console(ui),
                    BottomTab::Ports => super::ports_tab::render_ports_tab(ui, m),
                    BottomTab::References => super::references_tab::render_references_tab(ui, ctx, m),
                    BottomTab::Simulator => super::simulator_tab::render_simulator_tab(ui, ctx, m),
                    BottomTab::GuiDesigner => super::gui_designer::render_gui_designer_tab(ui, ctx, m),
                    BottomTab::Browser => super::browser_tab::render_browser_tab(ui, ctx, m),
                }
            });

        egui::TopBottomPanel::bottom("bottom_panel_resize_handle")
            .exact_height(6.0)
            .frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_chrome))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let resp = ui.interact(rect, ui.id().with("bp_drag"), egui::Sense::drag());
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    ui.painter().line_segment([rect.left_center(), rect.right_center()], Stroke::new(2.0_f32, ACCENT_BLUE));
                }
                if resp.dragged() {
                    let max_h = (ctx.screen_rect().height() - 68.0).max(240.0);
                    m.bottom_panel_height = (m.bottom_panel_height - resp.drag_delta().y).clamp(80.0, max_h);
                }
            });
    }

}

