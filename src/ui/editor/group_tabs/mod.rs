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
    pub right_stage: u8,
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
            let group_tabs = m.groups[g_idx].tabs.clone();
            let g_active_pos = m.groups[g_idx].active_tab;
            let has_welcome = g_idx == 0 && m.show_welcome_tab;
            let item_count = group_tabs.len() + usize::from(has_welcome);

            let has_web_active = group_tabs
                .get(g_active_pos)
                .and_then(|&ti| m.tabs.get(ti))
                .and_then(|t| t.path.as_ref())
                .and_then(|p| p.extension())
                .and_then(|e| e.to_str())
                .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                .unwrap_or(false);

            // Stufenweises Einklappen rechts: 3 = …+Split+Minimap+🌐, 2 = …+Split+Minimap, 1 = …+Split, 0 = nur …
            let right_stage: u8 = if total_bar_w >= 430.0 {
                3
            } else if total_bar_w >= 330.0 {
                2
            } else if total_bar_w >= 245.0 {
                1
            } else {
                0
            };
            let right_reserve: f32 = 30.0
                + if right_stage >= 1 { 24.0 } else { 0.0 }
                + if right_stage >= 2 { 24.0 } else { 0.0 }
                + if right_stage >= 3 && has_web_active { 24.0 } else { 0.0 };

            // Bei aktiver Gruppierung Tabs nach Gruppen-Schlüssel clustern (Reihenfolge des ersten Auftretens)
            let mut ordered_positions: Vec<usize> = (0..group_tabs.len()).collect();
            if group_mode != 0 && ordered_positions.len() > 1 {
                let mut group_order: Vec<String> = Vec::new();
                let keys: Vec<String> = group_tabs
                    .iter()
                    .map(|&ti| {
                        let k = tab_group_key(m, ti, group_mode);
                        if !group_order.contains(&k) {
                            group_order.push(k.clone());
                        }
                        k
                    })
                    .collect();
                ordered_positions.sort_by_key(|&pos| {
                    group_order.iter().position(|k| k == &keys[pos]).unwrap_or(usize::MAX)
                });
            }

            let left_w = (total_bar_w - right_reserve).max(40.0);
            let tabs_budget = (left_w - 28.0).max(0.0); // Platz für +-Button
            let close_active_only = crate::ui::settings::workbench_tab_close_active_only(ui.ctx());
            let tab_font = egui::FontId::proportional(13.0);
            let chip_font = egui::FontId::proportional(10.5);

            let full_titles: Vec<String> = group_tabs
                .iter()
                .map(|&ti| {
                    m.tabs
                        .get(ti)
                        .map(|t| if t.dirty { format!("{} *", t.title) } else { t.title.clone() })
                        .unwrap_or_else(|| "Tab".into())
                })
                .collect();
            let welcome_title = m.strings.tr("Welcome", "Willkommen");

            let measure_w = |text: &str, font: &egui::FontId| -> f32 {
                ui.fonts(|f| f.layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x)
            };

            let calc_total = |pad: f32, mc: usize, inc_close: bool| -> (f32, Vec<f32>, f32) {
                let w_w = if has_welcome {
                    let w_act = m.welcome_active || m.tabs.is_empty();
                    let t = truncate_tab_title(welcome_title, mc);
                    measure_w(&t, &tab_font) + pad * 2.0 + if w_act || inc_close { 24.0 } else { 2.0 } + 2.0
                } else {
                    0.0
                };
                let mut last_k: Option<String> = None;
                let mut sum = w_w;
                let mut widths = vec![0.0_f32; group_tabs.len()];
                for &pos in &ordered_positions {
                    let t_idx = group_tabs[pos];
                    let is_cur = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                    let t = truncate_tab_title(&full_titles[pos], mc);
                    let mut w = measure_w(&t, &tab_font) + pad * 2.0 + if is_cur || inc_close { 24.0 } else { 2.0 } + 2.0;
                    if group_mode != 0 {
                        let k = tab_group_key(m, t_idx, group_mode);
                        if last_k.as_deref() != Some(k.as_str()) {
                            w += measure_w(&k, &chip_font) + 14.0;
                            last_k = Some(k);
                        }
                    }
                    widths[pos] = w;
                    sum += w;
                }
                (w_w, widths, sum)
            };

            // Erst volle Breite bis an die Buttons, dann stufenlos schrumpfen mit jedem zusätzlichen Tab
            let mut pad_x = 10.0_f32;
            let mut max_chars = usize::MAX;
            let mut show_inactive_close = !close_active_only;
            let (mut welcome_w, mut tab_widths, mut total_est_w) = calc_total(pad_x, max_chars, show_inactive_close);

            if total_est_w > tabs_budget && item_count > 1 {
                pad_x = 7.0;
                (welcome_w, tab_widths, total_est_w) = calc_total(pad_x, max_chars, show_inactive_close);
            }
            if total_est_w > tabs_budget && item_count > 1 {
                pad_x = 6.0;
                show_inactive_close = false;
                (welcome_w, tab_widths, total_est_w) = calc_total(pad_x, max_chars, false);
            }
            if total_est_w > tabs_budget && item_count > 1 {
                let mut best_mc = 6usize;
                for mc in (6..=26).rev() {
                    let p = if mc <= 8 { 4.5 } else { 5.5 };
                    let (ww, tw, tot) = calc_total(p, mc, false);
                    pad_x = p;
                    welcome_w = ww;
                    tab_widths = tw;
                    total_est_w = tot;
                    best_mc = mc;
                    if tot <= tabs_budget {
                        break;
                    }
                }
                max_chars = best_mc;
            }

            let is_hamburger_tabs = item_count > 0 && tabs_budget < 88.0;
            let needs_overflow = !is_hamburger_tabs && item_count > 1 && total_est_w > tabs_budget;

            let mut visible_positions: Vec<usize> = Vec::new();
            let mut hidden_positions: Vec<usize> = Vec::new();
            let mut show_welcome_inline = has_welcome && !is_hamburger_tabs;

            if is_hamburger_tabs {
                hidden_positions.extend(ordered_positions.iter().copied());
            } else if needs_overflow {
                let mut rem = (tabs_budget - 26.0).max(0.0); // Platz für •••-Overflow-Icon
                if show_welcome_inline {
                    if m.welcome_active && welcome_w <= rem {
                        rem -= welcome_w;
                    } else {
                        show_welcome_inline = false;
                    }
                }
                if !ordered_positions.is_empty() {
                    let active_ord = ordered_positions
                        .iter()
                        .position(|&p| p == g_active_pos)
                        .unwrap_or(0);
                    let mut vis = vec![false; ordered_positions.len()];
                    vis[active_ord] = true;
                    rem = (rem - tab_widths[ordered_positions[active_ord]]).max(0.0);
                    let mut left_i = active_ord;
                    let mut right_i = active_ord;
                    loop {
                        let mut added = false;
                        if right_i + 1 < ordered_positions.len()
                            && tab_widths[ordered_positions[right_i + 1]] <= rem
                        {
                            right_i += 1;
                            vis[right_i] = true;
                            rem -= tab_widths[ordered_positions[right_i]];
                            added = true;
                        }
                        if left_i > 0 && tab_widths[ordered_positions[left_i - 1]] <= rem {
                            left_i -= 1;
                            vis[left_i] = true;
                            rem -= tab_widths[ordered_positions[left_i]];
                            added = true;
                        }
                        if !added {
                            break;
                        }
                    }
                    for (ord_i, is_vis) in vis.into_iter().enumerate() {
                        if is_vis {
                            visible_positions.push(ordered_positions[ord_i]);
                        } else {
                            hidden_positions.push(ordered_positions[ord_i]);
                        }
                    }
                }
            } else {
                visible_positions.extend(ordered_positions.iter().copied());
            }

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
                right_stage,
                pad_x,
                max_chars,
                group_mode_id,
            };

            ui.horizontal(|ui| {
                ui.set_min_width(total_bar_w);
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(left_w, 30.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(left_w);
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.set_clip_rect(ui.max_rect().intersect(ui.clip_rect()));
                        tab_strip::render_tab_strip(ui, m, &layout, group_mode, &mut actions);
                        menus::render_left_tab_controls(ui, ctx, m, &layout, group_mode, &mut actions);
                    },
                );
                ui.allocate_ui_with_layout(
                    egui::vec2(right_reserve, 30.0),
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui| {
                        ui.set_min_width(right_reserve);
                        menus::render_right_tab_actions(ui, m, &layout, group_mode, &mut actions);
                    },
                );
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
