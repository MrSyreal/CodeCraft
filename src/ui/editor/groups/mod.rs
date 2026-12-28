mod minimap;
mod pane;

use eframe::egui::{self, Color32, Margin, RichText};
use crate::model::CodeCraftModel;

use super::*;

pub(super) fn render_groups(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, _active_idx: usize, _fname: &str) {
    super::lsp_popups::render_lsp_overlays(ctx, m);
    super::merge_view::render_merge_view(ctx, m);
    super::inline_edit::render_inline_edit_overlay(ctx, m);
            if let Some(req_left) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("split_req_left_tab"))) {
                if req_left < m.tabs.len() {
                    m.active_tab = req_left;
                }
            }
                                m.ensure_groups();

                                // Neu geöffnete Datei ggf. in die aktive Gruppe aufnehmen
                                if !m.tabs.is_empty() {
                                    let active_t = m.active_tab.min(m.tabs.len() - 1);
                                    let in_any = m.groups.iter().any(|g| g.tabs.contains(&active_t));
                                    if !in_any {
                                        let g = &mut m.groups[m.active_group];
                                        g.tabs.push(active_t);
                                        g.active_tab = g.tabs.len() - 1;
                                    }
                                }

                                let num_groups = m.groups.len();
                                let sep_w = 6.0_f32;
                                let total_w = ui.available_width();
                                let avail_h = ui.available_height().max(200.0);
                                let usable_w = (total_w - sep_w * (num_groups.saturating_sub(1) as f32)).max(150.0);
                                let sum_ratios: f32 = m.groups.iter().map(|g| g.width_ratio.max(0.1)).sum();

                                let mut pending_split: Option<usize> = None;
                                let mut pending_close_tab: Option<(usize, usize)> = None;
                                let mut pending_close_group: Option<usize> = None;
                                let mut pending_focus_group: Option<usize> = None;
                                let mut ratio_deltas: Vec<(usize, f32)> = Vec::new();

                                ui.horizontal_top(|ui| {
                                    for g_idx in 0..num_groups {
                                        let gw = (usable_w * (m.groups[g_idx].width_ratio.max(0.1) / sum_ratios)).max(120.0);
                                        let is_active_group = g_idx == m.active_group;

                                        ui.allocate_ui_with_layout(
                                            egui::vec2(gw, avail_h),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                super::group_tabs::render_group_tab_bar(
                                                    ui,
                                                    ctx,
                                                    m,
                                                    super::group_tabs::GroupTabContext {
                                                        g_idx,
                                                        num_groups,
                                                        is_active_group,
                                                    },
                                                    super::group_tabs::GroupTabActions {
                                                        pending_split: &mut pending_split,
                                                        pending_close_tab: &mut pending_close_tab,
                                                        pending_close_group: &mut pending_close_group,
                                                        pending_focus_group: &mut pending_focus_group,
                                                    },
                                                );

                                                // --- Schmale Breadcrumb-Zeile (wie gewohnt) ---
                                                if crate::ui::settings::workbench_show_breadcrumbs(ui.ctx())
                                                    && m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab).is_some()
                                                {
                                                    let b_idx = m.groups[g_idx].tabs[m.groups[g_idx].active_tab];
                                                    if let Some(b_path) = m.tabs.get(b_idx).and_then(|t| t.path.as_ref()) {
                                                        let rel = m.workspace_root.as_ref()
                                                            .and_then(|root| b_path.strip_prefix(root).ok())
                                                            .unwrap_or(b_path);
                                                        let crumbs = rel.to_string_lossy().replace('/', "  ›  ");
                                                        egui::Frame::none()
                                                            .fill(BG_EDITOR)
                                                            .inner_margin(Margin::symmetric(12.0, 2.5))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(crumbs).size(11.0).color(TEXT_MUTED));
                                                            });
                                                    }
                                                }
                                                // --- Editor-Inhalt dieser Gruppe (Gutter + TextEdit) ---
                                                if m.groups[g_idx].tabs.is_empty() && !(g_idx == 0 && m.show_welcome_tab) {
                                                    ui.vertical_centered(|ui| {
                                                        ui.add_space(avail_h * 0.28);
                                                        ui.label(
                                                            RichText::new("</>")
                                                                .size(72.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(55, 62, 74)),
                                                        );
                                                        ui.add_space(8.0);
                                                        ui.label(
                                                            RichText::new("CodeCraft")
                                                                .size(22.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(90, 98, 112)),
                                                        );
                                                        ui.add_space(18.0);
                                                        ui.label(RichText::new(m.strings.t("editor.empty.new_file")).monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new(m.strings.t("editor.empty.all_commands")).monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new(m.strings.t("editor.empty.open_chat")).monospace().size(12.5).color(TEXT_MUTED));
                                                    });
                                                }
                                                pane::render_editor_pane(ui, m, g_idx, gw, avail_h, &mut pending_focus_group);
                                            },
                                        );

                                        // Ziehbare Trennlinie zwischen Gruppe g_idx und g_idx + 1
                                        if g_idx + 1 < num_groups {
                                            let (sep_rect, sep_resp) = ui.allocate_exact_size(
                                                egui::vec2(sep_w, avail_h),
                                                egui::Sense::drag(),
                                            );
                                            let sep_color = if sep_resp.hovered() || sep_resp.dragged() {
                                                ACCENT_BLUE
                                            } else {
                                                Color32::from_rgb(60, 64, 72)
                                            };
                                            ui.painter().rect_filled(
                                                egui::Rect::from_center_size(sep_rect.center(), egui::vec2(2.0, avail_h)),
                                                0.0,
                                                sep_color,
                                            );
                                            if sep_resp.hovered() || sep_resp.dragged() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                            }
                                            if sep_resp.dragged() {
                                                ratio_deltas.push((g_idx, sep_resp.drag_delta().x));
                                            }
                                        }
                                    }
                                });

                                if let Some(g_idx) = pending_focus_group {
                                    m.active_group = g_idx;
                                }
                                for (g_idx, dx) in ratio_deltas {
                                    let dr = (dx / usable_w) * sum_ratios;
                                    if g_idx + 1 < m.groups.len() {
                                        let a = (m.groups[g_idx].width_ratio + dr).max(0.15);
                                        let b = (m.groups[g_idx + 1].width_ratio - dr).max(0.15);
                                        m.groups[g_idx].width_ratio = a;
                                        m.groups[g_idx + 1].width_ratio = b;
                                    }
                                }
                                if let Some(g_idx) = pending_split {
                                    m.split_group_right(g_idx);
                                }
                                if let Some((g_idx, pos)) = pending_close_tab {
                                    m.close_tab_in_group(g_idx, pos);
                                }
                                if let Some(g_idx) = pending_close_group {
                                    if m.groups.len() > 1 {
                                        m.groups.remove(g_idx);
                                        m.ensure_groups();
                                    }
                                }
                            
}

