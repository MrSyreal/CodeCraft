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

                                        let grp_out = ui.allocate_ui_with_layout(
                                            egui::vec2(gw, avail_h),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                ui.set_min_width(gw);
                                                ui.set_max_width(gw);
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

                                                let show_welcome_here = g_idx == 0
                                                    && m.show_welcome_tab
                                                    && (m.welcome_active || m.groups[0].tabs.is_empty());

                                                // --- Breadcrumb-Zeile mit klickbarem Symbol-Menü & aktiven Inlay Hints ---
                                                let mut pending_sym_jump: Option<(usize, usize, usize)> = None;
                                                if !show_welcome_here
                                                    && crate::ui::settings::workbench_show_breadcrumbs(ui.ctx())
                                                    && m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab).is_some()
                                                {
                                                    let b_idx = m.groups[g_idx].tabs[m.groups[g_idx].active_tab];
                                                    if let Some(b_tab) = m.tabs.get(b_idx) {
                                                        let b_lang = crate::completions::detect_language(
                                                            m.status_language_override.as_deref(),
                                                            b_tab.path.as_deref(),
                                                            &b_tab.title,
                                                        );
                                                        let mut syms = m.lsp.current_document_symbols(&b_lang, b_tab.path.as_deref());
                                                        if syms.is_empty() {
                                                            syms = super::symbols::extract_symbols(&b_tab.content, b_tab.path.as_deref());
                                                        }
                                                        let cur_sym = super::symbols::active_symbol(&syms, m.editor_cursor_line);
                                                        let line_hints: Vec<String> = m
                                                            .lsp
                                                            .current_inlay_hints(&b_lang, b_tab.path.as_deref())
                                                            .into_iter()
                                                            .filter(|h| h.line_1based == m.editor_cursor_line)
                                                            .take(4)
                                                            .map(|h| format!("@{} {}", h.col_1based, h.label))
                                                            .collect();
                                                        let crumbs = match b_tab.path.as_ref() {
                                                            Some(b_path) => m.workspace_root.as_ref()
                                                                .and_then(|root| b_path.strip_prefix(root).ok())
                                                                .unwrap_or(b_path)
                                                                .to_string_lossy()
                                                                .replace('/', "  ›  "),
                                                            None => b_tab.title.clone(),
                                                        };
                                                        egui::Frame::none()
                                                            .fill(BG_EDITOR)
                                                            .inner_margin(Margin::symmetric(12.0, 2.5))
                                                            .show(ui, |ui| {
                                                                ui.horizontal(|ui| {
                                                                    ui.label(RichText::new(crumbs).size(11.0).color(TEXT_MUTED));
                                                                    if !syms.is_empty() {
                                                                        let menu_lbl = match cur_sym {
                                                                            Some(s) => format!("›  {} {}", s.kind, s.name),
                                                                            None => format!("›  {}", m.strings.tr("Symbols", "Symbole")),
                                                                        };
                                                                        ui.menu_button(RichText::new(menu_lbl).size(11.0).color(ACCENT_BLUE), |ui| {
                                                                            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                                                                                for sym in &syms {
                                                                                    let indent = "  ".repeat(sym.depth.min(3));
                                                                                    let lbl = format!("{}{:<6} {}  :{}", indent, sym.kind, sym.name, sym.line_1based);
                                                                                    let selected = cur_sym.is_some_and(|c| c.line_1based == sym.line_1based && c.name == sym.name);
                                                                                    if ui.selectable_label(selected, RichText::new(lbl).monospace().size(11.0)).clicked() {
                                                                                        pending_sym_jump = Some((b_idx, sym.line_1based, sym.col_1based));
                                                                                        ui.close_menu();
                                                                                    }
                                                                                }
                                                                            });
                                                                        });
                                                                    }
                                                                    if !line_hints.is_empty() {
                                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                            ui.label(
                                                                                RichText::new(format!("↳ {}", line_hints.join("  ·  ")))
                                                                                    .monospace()
                                                                                    .size(10.0)
                                                                                    .color(TEXT_MUTED),
                                                                            );
                                                                        });
                                                                    }
                                                                });
                                                            });
                                                    }
                                                }
                                                if let Some((t_idx, ln, col)) = pending_sym_jump {
                                                    super::symbols::jump_to_symbol(m, ctx, t_idx, ln, col);
                                                }
                                                // --- Editor-Inhalt dieser Gruppe (Willkommen, Leerzustand oder Gutter + TextEdit) ---
                                                if show_welcome_here {
                                                    crate::ui::welcome::render(ui, m, ctx);
                                                } else if m.groups[g_idx].tabs.is_empty() {
                                                    let pal = crate::ui::theme::current(ui.ctx());
                                                    ui.vertical_centered(|ui| {
                                                        ui.add_space(avail_h * 0.28);
                                                        ui.label(RichText::new("</>").size(72.0).strong().color(pal.border));
                                                        ui.add_space(8.0);
                                                        ui.label(RichText::new("CodeCraft").size(22.0).strong().color(pal.text_muted));
                                                        ui.add_space(18.0);
                                                        ui.label(RichText::new(m.strings.t("editor.empty.new_file")).monospace().size(12.5).color(pal.text_muted));
                                                        ui.label(RichText::new(m.strings.t("editor.empty.all_commands")).monospace().size(12.5).color(pal.text_muted));
                                                        ui.label(RichText::new(m.strings.t("editor.empty.open_chat")).monospace().size(12.5).color(pal.text_muted));
                                                    });
                                                } else {
                                                    pane::render_editor_pane(ui, m, g_idx, gw, avail_h, &mut pending_focus_group);
                                                }
                                            },
                                        );
                                        if ui.rect_contains_pointer(grp_out.response.rect)
                                            && ui.input(|i| i.pointer.any_pressed())
                                        {
                                            pending_focus_group = Some(g_idx);
                                        }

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
                                    let splitting_welcome = g_idx == 0
                                        && m.show_welcome_tab
                                        && (m.welcome_active || m.groups[0].tabs.is_empty());
                                    if splitting_welcome || m.groups[g_idx].tabs.is_empty() {
                                        m.untitled_counter += 1;
                                        m.tabs.push(crate::editor::EditorTab::new_untitled(m.untitled_counter));
                                        let new_t = m.tabs.len() - 1;
                                        let insert_at = (g_idx + 1).min(m.groups.len());
                                        let old_ratio = m.groups[g_idx].width_ratio.max(0.2);
                                        m.groups[g_idx].width_ratio = old_ratio * 0.5;
                                        m.groups.insert(
                                            insert_at,
                                            crate::model::EditorGroup {
                                                tabs: vec![new_t],
                                                active_tab: 0,
                                                width_ratio: old_ratio * 0.5,
                                            },
                                        );
                                        m.active_group = insert_at;
                                        m.active_tab = new_t;
                                    } else {
                                        m.split_group_right(g_idx);
                                    }
                                }
                                if m.groups.len() > 1 && m.groups[0].tabs.is_empty() && !m.show_welcome_tab {
                                    m.groups.remove(0);
                                    m.ensure_groups();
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

