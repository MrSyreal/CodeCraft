use std::path::PathBuf;
use eframe::egui::{self, Color32, Margin, RichText, Stroke};

use crate::controller;
use crate::commands::Command;
use crate::model::CodeCraftModel;

use super::*;

pub(super) fn render_quick_open(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws_root = m.workspace_root.clone();
    let files: Vec<PathBuf> = if let Some(ref ws) = ws_root {
        collect_workspace_files(ws)
    } else {
        m.explorer_files.clone()
    };

    let mut scored: Vec<(i32, String, PathBuf)> = files
        .into_iter()
        .filter_map(|p| {
            let rel = ws_root
                .as_deref()
                .and_then(|ws| p.strip_prefix(ws).ok())
                .unwrap_or(&p)
                .to_string_lossy()
                .to_string();
            let s = fuzzy_score(&m.quick_open_query, &rel)?;
            Some((s, rel, p))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.len().cmp(&b.1.len())));
    scored.truncate(24);

    if m.quick_open_selected >= scored.len() {
        m.quick_open_selected = 0;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !scored.is_empty() {
        m.quick_open_selected = (m.quick_open_selected + 1) % scored.len();
    }
    if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !scored.is_empty() {
        m.quick_open_selected = if m.quick_open_selected == 0 {
            scored.len() - 1
        } else {
            m.quick_open_selected - 1
        };
    }

    let mut chosen_path: Option<PathBuf> = None;
    if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        if let Some((_, _, p)) = scored.get(m.quick_open_selected) {
            chosen_path = Some(p.clone());
        }
    }

    let screen = ctx.screen_rect();
    let width = 560.0_f32.min(screen.width() - 40.0);
    let pos = egui::pos2((screen.width() - width) * 0.5, 48.0);

    egui::Area::new(egui::Id::new("codecraft_quick_open_overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_OVERLAY)
                .stroke(Stroke::new(1.0_f32, BORDER_COL))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(Margin::same(10.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 8.0),
                    blur: 20.0,
                    spread: 2.0,
                    color: Color32::from_black_alpha(160),
                })
                .show(ui, |ui| {
                    ui.set_width(width);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Datei öffnen (Strg+P)").strong().color(ACCENT_BLUE));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("Esc zum Schließen").size(11.0).color(TEXT_MUTED));
                        });
                    });
                    ui.add_space(4.0);
                    let resp = ui.add_sized(
                        [width, 28.0],
                        egui::TextEdit::singleline(&mut m.quick_open_query)
                            .hint_text("Dateinamen oder Pfad tippen (Fuzzy-Suche)..."),
                    );
                    resp.request_focus();
                    ui.add_space(6.0);

                    if scored.is_empty() {
                        ui.label(RichText::new("Keine passenden Dateien gefunden.").color(TEXT_MUTED));
                    } else {
                        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                            for (idx, (_, rel, path)) in scored.iter().enumerate() {
                                let is_sel = idx == m.quick_open_selected;
                                let (rect, r) = ui.allocate_exact_size(
                                    egui::vec2(width - 4.0, 24.0),
                                    egui::Sense::click(),
                                );
                                if ui.is_rect_visible(rect) {
                                    if is_sel {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), BG_SELECT);
                                    } else if r.hovered() {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), BG_HOVER);
                                    }
                                    ui.painter().text(
                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        rel,
                                        egui::FontId::monospace(12.0),
                                        if is_sel { Color32::WHITE } else { TEXT_BRIGHT },
                                    );
                                }
                                if r.hovered() {
                                    m.quick_open_selected = idx;
                                }
                                if r.clicked() {
                                    chosen_path = Some(path.clone());
                                }
                            }
                        });
                    }
                });
        });

    if let Some(p) = chosen_path {
        m.quick_open_visible = false;
        controller::execute_command(
            m,
            Command::OpenFile {
                path: p.to_string_lossy().to_string(),
            },
            ctx,
        );
    }
}

