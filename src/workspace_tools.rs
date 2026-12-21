use std::path::{Path, PathBuf};
use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use walkdir::WalkDir;

use crate::controller;
use crate::commands::Command;
use crate::model::CodeCraftModel;

const BG_OVERLAY: Color32 = Color32::from_rgb(31, 31, 31);
const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
const BORDER_COL: Color32 = Color32::from_rgb(69, 69, 69);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(220, 220, 220);
const TEXT_MUTED: Color32 = Color32::from_rgb(145, 145, 145);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "venv" | "__pycache__" | "dist" | "build" | ".next" | ".idea"
    )
}

fn collect_workspace_files(ws: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in WalkDir::new(ws)
        .max_depth(8)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                if let Some(n) = e.file_name().to_str() {
                    return !is_ignored_dir(n);
                }
            }
            true
        })
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            files.push(entry.into_path());
            if files.len() >= 2000 {
                break;
            }
        }
    }
    files
}

/// Einfaches, schnelles Fuzzy-Scoring (Subsequence + Bonus für exakte/Wortanfang-Treffer).
fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_ascii_lowercase().chars().collect();
    let c: Vec<char> = candidate.to_ascii_lowercase().chars().collect();
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut consecutive = 0i32;

    for (ci, &ch) in c.iter().enumerate() {
        if qi < q.len() && ch == q[qi] {
            score += 10 + consecutive * 6;
            if ci == 0 || matches!(c[ci - 1], '/' | '\\' | '_' | '-' | '.') {
                score += 15;
            }
            consecutive += 1;
            qi += 1;
        } else {
            consecutive = 0;
        }
    }
    if qi == q.len() {
        Some(score - (c.len() as i32 / 4))
    } else {
        None
    }
}

/// Erkennt automatisch den passenden Run-Befehl für das Projekt oder die aktive Datei.
pub fn detect_run_command(m: &CodeCraftModel) -> Option<(&'static str, String)> {
    if let Some(ws) = m.workspace_root.as_deref() {
        if ws.join("Cargo.toml").exists() {
            return Some(("cargo run", "cargo run".to_string()));
        }
        if ws.join("package.json").exists() {
            if let Ok(txt) = std::fs::read_to_string(ws.join("package.json")) {
                if txt.contains("\"dev\"") {
                    return Some(("npm run dev", "npm run dev".to_string()));
                }
            }
            return Some(("npm start", "npm start".to_string()));
        }
        if ws.join("go.mod").exists() {
            return Some(("go run .", "go run .".to_string()));
        }
        if ws.join("Makefile").exists() {
            return Some(("make", "make".to_string()));
        }
    }

    if let Some(tab) = m.tabs.get(m.active_tab) {
        if let Some(path) = tab.path.as_deref() {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let p_str = path.to_string_lossy();
            return match ext.as_str() {
                "py" => Some(("python3", format!("python3 \"{}\"", p_str))),
                "js" | "mjs" => Some(("node", format!("node \"{}\"", p_str))),
                "sh" | "bash" => Some(("bash", format!("bash \"{}\"", p_str))),
                "rb" => Some(("ruby", format!("ruby \"{}\"", p_str))),
                "php" => Some(("php", format!("php \"{}\"", p_str))),
                "lua" => Some(("lua", format!("lua \"{}\"", p_str))),
                "go" => Some(("go run", format!("go run \"{}\"", p_str))),
                _ => None,
            };
        }
    }
    None
}

/// Übergibt aktuelle LSP-Diagnosen + aktiven Dateikontext direkt an den KI-Agenten.
pub fn send_errors_to_agent(m: &mut CodeCraftModel) {
    if m.lsp.diagnostics.is_empty() {
        return;
    }
    let active_file = m
        .tabs
        .get(m.active_tab)
        .and_then(|t| t.path.as_ref())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Unbenannte Datei".to_string());
    let diags = m
        .lsp
        .diagnostics
        .iter()
        .take(15)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "Bitte analysiere und behebe folgende aktuelle LSP-Diagnosen in {}:\n\n{}\n\nGib mir einen kurzen, konkreten Fix.",
        active_file, diags
    );
    controller::send_agent_message(m, Some(prompt));
}

/// Berechnet den Zeichenindex für (1-basierte Zeile, 1-basierte Spalte) in `content`.
pub fn line_col_to_char_idx(content: &str, target_line: usize, target_col: usize) -> usize {
    let mut cur_line = 1usize;
    let mut char_idx = 0usize;
    for ch in content.chars() {
        if cur_line == target_line {
            let mut col = 1usize;
            for c2 in content[content.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(content.len())..].chars() {
                if col >= target_col || c2 == '\n' {
                    break;
                }
                col += 1;
                char_idx += 1;
            }
            return char_idx;
        }
        char_idx += 1;
        if ch == '\n' {
            cur_line += 1;
        }
    }
    char_idx
}

/// Verarbeitet globale Shortcuts (Strg+P, Strg+Shift+F), Datei-Sprünge (F12 / Suche) & Overlays.
pub fn render_overlays(m: &mut CodeCraftModel, ctx: &egui::Context) {
    // 1. Ausstehenden Datei-Sprung (von F12 oder Projekt-Suche) zuerst öffnen
    if let Some((ref target_path, _, _)) = m.pending_jump.clone() {
        let already_active = m
            .tabs
            .get(m.active_tab)
            .and_then(|t| t.path.as_ref())
            .map(|p| p == target_path)
            .unwrap_or(false);
        if !already_active {
            controller::execute_command(
                m,
                Command::OpenFile {
                    path: target_path.to_string_lossy().to_string(),
                },
                ctx,
            );
            ctx.request_repaint();
        }
    }

    // 2. Globale Tastenkürzel abfragen
    let (open_quick_p, open_proj_search, esc_pressed) = ctx.input(|i| {
        (
            i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::P),
            i.modifiers.command && i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::F),
            i.key_pressed(egui::Key::Escape),
        )
    });

    if open_quick_p {
        m.quick_open_visible = !m.quick_open_visible;
        m.project_search_visible = false;
        m.quick_open_query.clear();
        m.quick_open_selected = 0;
    }
    if open_proj_search {
        m.project_search_visible = !m.project_search_visible;
        m.quick_open_visible = false;
        m.project_search_last_query.clear();
    }
    if esc_pressed {
        m.quick_open_visible = false;
        m.project_search_visible = false;
    }

    if m.quick_open_visible {
        render_quick_open(m, ctx);
    }
    if m.project_search_visible {
        render_project_search(m, ctx);
    }
}

fn render_quick_open(m: &mut CodeCraftModel, ctx: &egui::Context) {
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

fn render_project_search(m: &mut CodeCraftModel, ctx: &egui::Context) {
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
