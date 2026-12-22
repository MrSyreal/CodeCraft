use eframe::egui::{self, Color32, Margin};
use crate::model::CodeCraftModel;


mod group_tabs;
mod groups;
mod image_preview;
mod toolbar;
mod web_preview;
mod welcome_bar;

pub(super) const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
pub(super) const BG_EDITOR: Color32 = Color32::from_rgb(31, 31, 31);
pub(super) const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::CentralPanel::default().frame(egui::Frame::none().fill(BG_EDITOR)).show(ctx, |ui| {
        let close_idx: Option<usize> = None;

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
            welcome_bar::render_welcome_bar(ui, ctx, m);
        } else {
            if let Some(req_left) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("split_req_left_tab"))) {
                if req_left < m.tabs.len() {
                    m.active_tab = req_left;
                }
            }
            let active_idx = m.active_tab;
            let fname = {
                let tab = &m.tabs[active_idx];
                tab.path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| tab.title.clone())
            };

            if image_preview::is_image_file(&fname) {
                image_preview::render_image_preview(ui, ctx, m, active_idx, &fname);
            } else {
                let is_web = fname.to_lowercase().ends_with(".html") || fname.to_lowercase().ends_with(".htm");
                toolbar::render_find_and_autocomplete(ui, m, active_idx, &fname, is_web);

                let mode = if is_web { m.html_preview_mode } else { 0 };
                egui::Frame::none()
                    .fill(BG_EDITOR)
                    .inner_margin(Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        match mode {
                            0 => groups::render_groups(ui, ctx, m, active_idx, &fname),
                            1 => web_preview::render_split_preview(ui, m, active_idx, &fname),
                            _ => web_preview::render_full_preview(ui, m, active_idx),
                        }
                    });
            }
        }
    });
}
