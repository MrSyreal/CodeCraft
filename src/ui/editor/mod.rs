pub mod inline_edit;
mod lsp_features;
mod lsp_popups;
pub mod symbols;
mod merge_view;
use eframe::egui::{self, Color32, Margin};
use crate::model::CodeCraftModel;


mod group_tabs;
mod groups;
mod image_preview;
mod toolbar;
mod web_preview;

pub(super) const BG_EDITOR: Color32 = Color32::from_rgb(31, 31, 31);
pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::CentralPanel::default()
        .frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_editor))
        .show(ctx, |ui| {
            if let Some(req_left) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("split_req_left_tab"))) {
                if req_left < m.tabs.len() {
                    m.active_tab = req_left;
                }
            }

            let has_tabs = !m.tabs.is_empty();
            let active_idx = if has_tabs { m.active_tab.min(m.tabs.len() - 1) } else { 0 };
            let fname = if has_tabs {
                let tab = &m.tabs[active_idx];
                tab.path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| tab.title.clone())
            } else {
                String::new()
            };

            let single_group_welcome = m.groups.len() <= 1 && m.show_welcome_tab && m.welcome_active;
            if has_tabs && !single_group_welcome && image_preview::is_image_file(&fname) {
                image_preview::render_image_preview(ui, ctx, m, active_idx, &fname);
                return;
            }

            let is_web = has_tabs
                && !single_group_welcome
                && (fname.to_lowercase().ends_with(".html") || fname.to_lowercase().ends_with(".htm"));
            if has_tabs && !single_group_welcome {
                toolbar::render_find_and_autocomplete(ui, m, active_idx, &fname, is_web);
            }

            let mode = if is_web && m.groups.len() <= 1 { m.html_preview_mode } else { 0 };
            egui::Frame::none()
                .fill(crate::ui::theme::current(ctx).bg_editor)
                .inner_margin(Margin::symmetric(8.0, 6.0))
                .show(ui, |ui| match mode {
                    0 => groups::render_groups(ui, ctx, m, active_idx, &fname),
                    1 => web_preview::render_split_preview(ui, m, active_idx, &fname),
                    _ => web_preview::render_full_preview(ui, m, active_idx),
                });
        });
}
