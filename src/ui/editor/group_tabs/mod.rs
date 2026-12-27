mod menus;
mod tab_strip;

use eframe::egui::{self, Color32, Stroke};
use crate::model::CodeCraftModel;

use super::*;

fn truncate_tab_title(s: &str, max_chars: usize) -> String {
    if max_chars == usize::MAX || s.chars().count() <= max_chars {
        return s.to_string();
    }
    let keep = max_chars.saturating_sub(1).max(3);
    let mut out: String = s.chars().take(keep).collect();
    out.push('…');
    out
}

fn tab_group_key(m: &CodeCraftModel, t_idx: usize, mode: u8) -> String {
    let Some(tab) = m.tabs.get(t_idx) else {
        return "Sonstige".into();
    };
    match mode {
        1 => tab
            .path
            .as_ref()
            .and_then(|p| p.parent())
            .and_then(|p| p.file_name())
            .map(|n| format!("📁 {}", n.to_string_lossy()))
            .unwrap_or_else(|| "📁 Workspace".into()),
        2 => tab
            .path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.to_ascii_lowercase()))
            .unwrap_or_else(|| "Text".into()),
        _ => String::new(),
    }
}

fn group_accent_color(key: &str) -> Color32 {
    let palette = [
        Color32::from_rgb(79, 193, 255),
        Color32::from_rgb(78, 201, 176),
        Color32::from_rgb(220, 180, 90),
        Color32::from_rgb(197, 134, 192),
        Color32::from_rgb(244, 135, 113),
        Color32::from_rgb(137, 209, 133),
    ];
    let hash = key.bytes().fold(0usize, |acc, b| acc.wrapping_mul(31).wrapping_add(b as usize));
    palette[hash % palette.len()]
}

pub(super) struct GroupTabContext {
    pub g_idx: usize,
    pub num_groups: usize,
    pub is_active_group: bool,
}

pub(super) struct GroupTabActions<'a> {
    pub pending_split: &'a mut Option<usize>,
    pub pending_close_tab: &'a mut Option<(usize, usize)>,
    pub pending_close_group: &'a mut Option<usize>,
    pub pending_focus_group: &'a mut Option<usize>,
}


pub(super) struct TabBarLayout {
    pub g_idx: usize,
    pub num_groups: usize,
    pub g_active_pos: usize,
    pub item_count: usize,
    pub group_tabs: Vec<usize>,
    pub visible_positions: Vec<usize>,
    pub hidden_positions: Vec<usize>,
    pub has_welcome: bool,
    pub show_welcome_inline: bool,
    pub show_inactive_close: bool,
    pub is_hamburger_tabs: bool,
    pub compact_right: bool,
    pub pad_x: f32,
    pub max_chars: usize,
    pub group_mode_id: egui::Id,
}

pub(super) fn render_group_tab_bar(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    tab_ctx: GroupTabContext,
    mut actions: GroupTabActions<'_>,
) {
    let GroupTabContext {
        g_idx,
        num_groups,
        is_active_group,
    } = tab_ctx;

    // Gruppierungsmodus: 0 = Aus, 1 = Nach Ordner, 2 = Nach Dateityp
    let group_mode_id = egui::Id::new("cc_tab_group_mode");
    let group_mode: u8 = ui.ctx().data_mut(|d| *d.get_persisted_mut_or(group_mode_id, 0u8));

    let pal = crate::ui::theme::current(ui.ctx());
    let header = egui::Frame::none()
        .fill(pal.bg_chrome)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .show(ui, |ui| {
            let total_bar_w = ui.available_width();
            let compact_right = total_bar_w < 320.0;
            let right_reserve = if compact_right { 34.0 } else { 88.0 };

            let group_tabs = m.groups[g_idx].tabs.clone();
            let g_active_pos = m.groups[g_idx].active_tab;
            let has_welcome = g_idx == 0 && m.show_welcome_tab;
            let item_count = group_tabs.len() + usize::from(has_welcome);

            let tabs_budget = (total_bar_w - right_reserve - 32.0).max(0.0);
            let per_tab = if item_count == 0 {
                160.0
            } else {
                tabs_budget / (item_count as f32)
            };

            // Stufe 1: dynamisch schrumpfen (Padding + Titelkürzung)
            let (pad_x, max_chars, base_inactive_close) = if per_tab >= 135.0 {
                (12.0_f32, usize::MAX, true)
            } else if per_tab >= 92.0 {
                (7.0_f32, 14usize, true)
            } else {
                (5.0_f32, 9usize, false)
            };
            let show_inactive_close = base_inactive_close
                && !crate::ui::settings::workbench_tab_close_active_only(ui.ctx());

            // Stufe 2 (•••) & Stufe 3 (☰)
            let is_hamburger_tabs = item_count > 0 && tabs_budget < 115.0;
            let needs_overflow = !is_hamburger_tabs && item_count > 1 && per_tab < 66.0;

            let mut visible_positions: Vec<usize> = Vec::new();
            let mut hidden_positions: Vec<usize> = Vec::new();
            let mut show_welcome_inline = has_welcome && !is_hamburger_tabs;

            if is_hamburger_tabs {
                hidden_positions.extend(0..group_tabs.len());
            } else if needs_overflow {
                let max_vis_total = ((tabs_budget - 34.0) / 76.0).floor().max(1.0) as usize;
                let max_vis_tabs = if show_welcome_inline && m.welcome_active {
                    max_vis_total.saturating_sub(1)
                } else {
                    if show_welcome_inline && group_tabs.len() >= max_vis_total {
                        show_welcome_inline = false;
                    }
                    max_vis_total
                };

                if !group_tabs.is_empty() && max_vis_tabs > 0 {
                    let center = g_active_pos.min(group_tabs.len() - 1);
                    let half = max_vis_tabs / 2;
                    let start = center.saturating_sub(half).min(group_tabs.len().saturating_sub(max_vis_tabs));
                    let end = (start + max_vis_tabs).min(group_tabs.len());
                    for pos in 0..group_tabs.len() {
                        if pos >= start && pos < end {
                            visible_positions.push(pos);
                        } else {
                            hidden_positions.push(pos);
                        }
                    }
                } else {
                    hidden_positions.extend(0..group_tabs.len());
                }
            } else {
                visible_positions.extend(0..group_tabs.len());
            }

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;

                let layout = TabBarLayout {
                    g_idx,
                    num_groups,
                    g_active_pos,
                    item_count,
                    group_tabs,
                    visible_positions,
                    hidden_positions,
                    has_welcome,
                    show_welcome_inline,
                    show_inactive_close,
                    is_hamburger_tabs,
                    compact_right,
                    pad_x,
                    max_chars,
                    group_mode_id,
                };
                tab_strip::render_tab_strip(ui, m, &layout, group_mode, &mut actions);
                menus::render_tab_menus(ui, ctx, m, &layout, group_mode, &mut actions);
            });
        });

    if is_active_group {
        let r = header.response.rect;
        ui.painter().line_segment(
            [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
            Stroke::new(2.0_f32, ACCENT_BLUE),
        );
    }
    if header.response.clicked() {
        *actions.pending_focus_group = Some(g_idx);
    }
}
