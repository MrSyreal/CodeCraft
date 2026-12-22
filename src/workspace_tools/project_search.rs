use std::path::PathBuf;
use eframe::egui::{self, Color32, Margin, RichText, Stroke};

use crate::model::CodeCraftModel;

use super::*;

pub(super) fn render_project_search(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let ws_root = m.workspace_root.clone();
    let q_trim = m.project_search_query.trim().to_string();

    if q_trim.len() >= 2 && q_trim != m.project_search_last_query {
        m.project_search_last_query = q_trim.clone();
        m.project_search_results.clear();
        let q_low = q_trim.to_ascii_lowercase();
        if let Some(ref ws) = ws_root {
            'outer: for path in collect_workspace_files(ws) {
                let Ok(meta) = std::fs::metadata(&path) else { continue; };
                if meta.len() > 2 * 1024 * 1024 {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else { continue; };
                for (ln_idx, line) in text.lines().enumerate() {
                    if line.to_ascii_lowercase().contains(&q_low) {
                        let preview: String = line.trim().chars().take(100).collect();
                        m.project_search_results.push((path.clone(), ln_idx + 1, preview));
                        if m.project_search_results.len() >= 120 {
                            break 'outer;
                        }
                    }
                }
            }
        }
    } else if q_trim.len() < 2 {
        m.project_search_results.clear();
        m.project_search_last_query.clear();
    }

    let screen = ctx.screen_rect();
    let width = 660.0_f32.min(screen.width() - 40.0);
    let pos = egui::pos2((screen.width() - width) * 0.5, 48.0);
    let mut jump_target: Option<(PathBuf, usize)> = None;

    egui::Area::new(egui::Id::new("codecraft_project_search_overlay"))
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
                        ui.label(
                            RichText::new(format!(
                                "Projektweite Suche (Strg+Shift+F) · {} Treffer",
                                m.project_search_results.len()
                            ))
                            .strong()
                            .color(ACCENT_BLUE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new("Esc zum Schließen").size(11.0).color(TEXT_MUTED));
                        });
                    });
                    ui.add_space(4.0);
                    let resp = ui.add_sized(
                        [width, 28.0],
                        egui::TextEdit::singleline(&mut m.project_search_query)
                            .hint_text("Suchbegriff im gesamten Projekt (mind. 2 Zeichen)..."),
                    );
                    resp.request_focus();
                    ui.add_space(6.0);

                    if ws_root.is_none() {
                        ui.label(RichText::new("Bitte zuerst einen Projektordner öffnen.").color(TEXT_MUTED));
                    } else if m.project_search_results.is_empty() && q_trim.len() >= 2 {
                        ui.label(RichText::new("Keine Treffer gefunden.").color(TEXT_MUTED));
                    } else {
                        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                            for (path, ln, preview) in &m.project_search_results {
                                let rel = ws_root
                                    .as_deref()
                                    .and_then(|ws| path.strip_prefix(ws).ok())
                                    .unwrap_or(path)
                                    .to_string_lossy();
                                let (rect, r) = ui.allocate_exact_size(
                                    egui::vec2(width - 4.0, 34.0),
                                    egui::Sense::click(),
                                );
                                if ui.is_rect_visible(rect) {
                                    if r.hovered() {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), BG_HOVER);
                                    }
                                    ui.painter().text(
                                        egui::pos2(rect.left() + 8.0, rect.top() + 9.0),
                                        egui::Align2::LEFT_CENTER,
                                        format!("{}:{}", rel, ln),
                                        egui::FontId::proportional(11.0),
                                        ACCENT_BLUE,
                                    );
                                    ui.painter().text(
                                        egui::pos2(rect.left() + 8.0, rect.top() + 24.0),
                                        egui::Align2::LEFT_CENTER,
                                        preview,
                                        egui::FontId::monospace(11.5),
                                        TEXT_BRIGHT,
                                    );
                                }
                                if r.clicked() {
                                    jump_target = Some((path.clone(), *ln));
                                }
                            }
                        });
                    }
                });
        });

    if let Some((path, ln)) = jump_target {
        m.project_search_visible = false;
        m.pending_jump = Some((path, ln, 1));
    }
}
