pub mod inline_edit;
mod lsp_popups;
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
    egui::CentralPanel::default().frame(egui::Frame::none().fill(crate::ui::theme::current(ctx).bg_editor)).show(ctx, |ui| {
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
            m.ensure_groups();
            if m.groups.is_empty() {
                m.groups.push(crate::model::EditorGroup {
                    tabs: vec![],
                    active_tab: 0,
                    width_ratio: 1.0,
                });
            }
            let num_groups = m.groups.len();
            let mut pending_split: Option<usize> = None;
            let mut pending_close_tab: Option<(usize, usize)> = None;
            let mut pending_close_group: Option<usize> = None;
            let mut pending_focus_group: Option<usize> = None;

            group_tabs::render_group_tab_bar(
                ui,
                ctx,
                m,
                group_tabs::GroupTabContext {
                    g_idx: 0,
                    num_groups,
                    is_active_group: true,
                },
                group_tabs::GroupTabActions {
                    pending_split: &mut pending_split,
                    pending_close_tab: &mut pending_close_tab,
                    pending_close_group: &mut pending_close_group,
                    pending_focus_group: &mut pending_focus_group,
                },
            );

            if let Some((g_idx, pos)) = pending_close_tab {
                if let Some(g) = m.groups.get_mut(g_idx) {
                    if pos < g.tabs.len() {
                        let t_idx = g.tabs.remove(pos);
                        if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                            g.active_tab = g.tabs.len() - 1;
                        }
                        if t_idx < m.tabs.len() {
                            m.tabs.remove(t_idx);
                            if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                                m.active_tab = m.tabs.len() - 1;
                            }
                            m.ensure_groups();
                        }
                    }
                }
            }
            if let Some(g_idx) = pending_focus_group {
                m.active_group = g_idx.min(m.groups.len().saturating_sub(1));
            }
            if pending_split.is_some() {
                crate::controller::execute_command(m, crate::commands::Command::NewTab, ctx);
                m.ensure_groups();
                m.welcome_active = false;
            }

            if m.show_welcome_tab {
                crate::ui::welcome::render(ui, m, ctx);
            } else {
                let pal = crate::ui::theme::current(ui.ctx());
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.28);
                    ui.label(egui::RichText::new("</>").size(72.0).strong().color(pal.border));
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("CodeCraft").size(22.0).strong().color(pal.text_muted));
                    ui.add_space(18.0);
                    ui.label(egui::RichText::new(m.strings.t("editor.empty.new_file")).monospace().size(12.5).color(pal.text_muted));
                    ui.label(egui::RichText::new(m.strings.t("editor.empty.all_commands")).monospace().size(12.5).color(pal.text_muted));
                    ui.label(egui::RichText::new(m.strings.t("editor.empty.open_chat")).monospace().size(12.5).color(pal.text_muted));
                });
            }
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
                    .fill(crate::ui::theme::current(ctx).bg_editor)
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
