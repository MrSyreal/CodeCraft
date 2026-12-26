use eframe::egui::{self, Margin, RichText, Rounding, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

use crate::ui::menus::widgets::*;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel, search_rect: egui::Rect, pill_w: f32, current_tab: usize) {
                    if m.command_center_open {
                        let popup_pos = egui::pos2(search_rect.left() - 8.0, search_rect.bottom() + 6.0);
                        egui::Area::new(egui::Id::new("command_center_popup"))
                            .fixed_pos(popup_pos)
                            .order(egui::Order::Foreground)
                            .show(ctx, |ui| {
                                egui::Frame::popup(ui.style())
                                    .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                    .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border))
                                    .rounding(Rounding::same(6.0))
                                    .inner_margin(Margin::same(6.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(pill_w.max(420.0));
                                        let q = m.command_center_query.trim().to_string();

                                        // Modus "@": Symbole im aktuellen Editor auflisten
                                        if let Some(sym_filter) = q.strip_prefix('@') {
                                            ui.label(RichText::new(m.strings.tr("Symbols in Active Editor", "Symbole im aktiven Editor")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                            if let Some(tab) = m.tabs.get(current_tab) {
                                                let sf = sym_filter.trim().to_lowercase();
                                                let mut found = 0usize;
                                                for (idx, line) in tab.content.lines().enumerate() {
                                                    let t = line.trim();
                                                    let is_sym = t.starts_with("pub fn ")
                                                        || t.starts_with("fn ")
                                                        || t.starts_with("pub struct ")
                                                        || t.starts_with("struct ")
                                                        || t.starts_with("enum ")
                                                        || t.starts_with("def ")
                                                        || t.starts_with("class ")
                                                        || t.starts_with("function ");
                                                    if is_sym && (sf.is_empty() || t.to_lowercase().contains(&sf)) {
                                                        found += 1;
                                                        let label = format!("{}:{}  {}", m.strings.tr("Line", "Zeile"), idx + 1, t);
                                                        if ui.selectable_label(false, label).clicked() {
                                                            m.status_message = format!("{} {}", m.strings.tr("Symbol at line", "Symbol in Zeile"), idx + 1);
                                                            m.command_center_open = false;
                                                        }
                                                        if found >= 15 {
                                                            break;
                                                        }
                                                    }
                                                }
                                                if found == 0 {
                                                    ui.label(RichText::new(m.strings.tr("No matching symbols", "Keine passenden Symbole")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                                }
                                            }
                                        } else {
                                            let items: Vec<(&str, &str, &str)> = vec![
                                                (m.strings.tr("Go to File", "Zu Datei wechseln"), "Ctrl+P", "file"),
                                                (m.strings.tr("Show and Run Commands  >", "Befehle anzeigen und ausführen  >"), "Ctrl+Shift+P", "cmd"),
                                                (m.strings.tr("Search for Text  %", "Nach Text suchen  %"), "", "text"),
                                                (m.strings.tr("Open Quick Chat", "Schnellchat öffnen"), "Ctrl+Shift+Alt+L", "chat"),
                                                (m.strings.tr("Go to Symbol in Editor  @", "Gehe zu Symbol im Editor  @"), "Ctrl+Shift+O", "symbol"),
                                                (m.strings.tr("Start Debugging  debug", "Debuggen starten  debug"), "F5", "debug"),
                                                (m.strings.tr("Close Menu", "Schließen"), "Esc", "close"),
                                            ];

                                            for (label, shortcut, action) in items {
                                                if !q.is_empty()
                                                    && !q.starts_with('>')
                                                    && !q.starts_with('%')
                                                    && !label.to_lowercase().contains(&q.to_lowercase())
                                                    && action != "close"
                                                {
                                                    continue;
                                                }
                                                ui.horizontal(|ui| {
                                                    if ui.selectable_label(false, label).clicked() {
                                                        match action {
                                                            "cmd" => controller::execute_command(m, Command::ToggleCommandPalette, ctx),
                                                            "text" => {
                                                                m.show_left_sidebar = true;
                                                                m.sidebar_mode = SidebarMode::Search;
                                                            }
                                                            "chat" => m.show_right_chat = true,
                                                            "symbol" => {
                                                                m.command_center_query = "@".to_string();
                                                                return;
                                                            }
                                                            "debug" => {
                                                                m.show_bottom_panel = true;
                                                                m.bottom_tab = BottomTab::Terminal;
                                                            }
                                                            "file" => m.command_center_query.clear(),
                                                            _ => {}
                                                        }
                                                        m.command_center_open = false;
                                                    }
                                                    if !shortcut.is_empty() {
                                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                            ui.label(RichText::new(shortcut).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                                        });
                                                    }
                                                });
                                            }

                                            if !m.tabs.is_empty() {
                                                ui.separator();
                                                ui.label(RichText::new(m.strings.tr("Recently Opened", "Zuletzt geöffnet")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                                let ql = q.to_lowercase();
                                                let mut pick_tab: Option<usize> = None;
                                                for (idx, t) in m.tabs.iter().enumerate() {
                                                    let name = t.path.as_ref()
                                                        .and_then(|p| p.file_name())
                                                        .map(|n| n.to_string_lossy().to_string())
                                                        .unwrap_or_else(|| t.title.clone());
                                                    if !ql.is_empty() && !name.to_lowercase().contains(&ql) {
                                                        continue;
                                                    }
                                                    if ui.selectable_label(idx == current_tab, name).clicked() {
                                                        pick_tab = Some(idx);
                                                    }
                                                }
                                                if let Some(idx) = pick_tab {
                                                    focus_tab_across_groups(m, idx);
                                                    m.command_center_open = false;
                                                }
                                            }
                                        }
                                    });
                            });

                        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                            m.command_center_open = false;
                        }
                    }
}
