use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};


mod explorer;
mod search;
mod git;
mod debug;
mod extensions;
mod testing;

pub(super) const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_left_sidebar {
        let screen_w = ctx.screen_rect().width();
        let compact = screen_w > 0.0 && screen_w <= 960.0;
        let (min_w, def_w, max_w) = if compact {
            (140.0_f32, 180.0_f32, 200.0_f32)
        } else {
            let max_normal = if screen_w.is_finite() && screen_w > 0.0 {
                (screen_w * 0.40).max(250.0)
            } else {
                500.0
            };
            (150.0_f32, 250.0_f32, max_normal)
        };
        egui::SidePanel::left("left_sidebar")
            .default_width(def_w)
            .min_width(min_w)
            .max_width(max_w)
            .resizable(true)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| match m.sidebar_mode {
                SidebarMode::Explorer => { explorer::render_explorer(ui, ctx, m); }
                SidebarMode::Search => { search::render_search(ui, ctx, m); }
                SidebarMode::Git => { git::render_git(ui, ctx, m); }
                SidebarMode::Debug => { debug::render_debug(ui, ctx, m); }
                SidebarMode::Extensions => { extensions::render_extensions(ui, ctx, m); }
                SidebarMode::Testing => { testing::render_testing(ui, ctx, m); }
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
                ui.label(m.strings.relative_path_hint());
                let r = ui.text_edit_singleline(&mut m.fs_dialog_input);
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
                ui.horizontal(|ui| {
                    if ui.button(m.strings.cancel()).clicked() {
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

}


pub(super) fn focus_active_tab_in_group(m: &mut CodeCraftModel, to_side: bool) {
    m.ensure_groups();
    let tab_idx = m.active_tab;
    if to_side {
        if m.groups.len() == 1 {
            m.split_group_right(0);
            m.active_group = 1;
        } else if m.active_group + 1 < m.groups.len() {
            m.active_group += 1;
        }
    }
    let g_idx = m.active_group.min(m.groups.len().saturating_sub(1));
    let g = &mut m.groups[g_idx];
    if let Some(pos) = g.tabs.iter().position(|&t| t == tab_idx) {
        g.active_tab = pos;
    } else {
        g.tabs.push(tab_idx);
        g.active_tab = g.tabs.len() - 1;
    }
}
