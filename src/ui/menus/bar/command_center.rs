use eframe::egui::{self, Color32, Margin, Rounding, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use crate::ui::menus::widgets::*;

use super::quick_pick;

pub(super) fn render(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, center_rect: egui::Rect) {
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(center_rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    // Geschlossene Tabs aus der Navigations-Historie bereinigen
                    let tab_len = m.tabs.len();
                    m.nav_history.retain(|&idx| idx < tab_len);
                    if !m.nav_history.is_empty() && m.nav_pos >= m.nav_history.len() {
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let current_tab = m.groups
                        .get(m.active_group)
                        .and_then(|g| g.tabs.get(g.active_tab).copied())
                        .filter(|&i| i < tab_len)
                        .unwrap_or_else(|| m.active_tab.min(tab_len.saturating_sub(1)));

                    if tab_len > 0 && m.nav_history.get(m.nav_pos) != Some(&current_tab) {
                        if !m.nav_history.is_empty() && m.nav_pos + 1 < m.nav_history.len() {
                            m.nav_history.truncate(m.nav_pos + 1);
                        }
                        m.nav_history.push(current_tab);
                        m.nav_pos = m.nav_history.len() - 1;
                    }

                    let can_back = m.nav_pos > 0 && !m.nav_history.is_empty();
                    let can_fwd = m.nav_pos + 1 < m.nav_history.len();

                    let key_back = can_back && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft));
                    let key_fwd = can_fwd && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight));

                    if vs_nav_arrow(ui, true, can_back, m.strings.tr("Go Back (Alt+Left)", "Zurück (Alt+Links)")) || key_back {
                        m.nav_pos -= 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }
                    if vs_nav_arrow(ui, false, can_fwd, m.strings.tr("Go Forward (Alt+Right)", "Vorwärts (Alt+Rechts)")) || key_fwd {
                        m.nav_pos += 1;
                        if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                            focus_tab_across_groups(m, t_idx);
                        }
                    }

                    ui.add_space(4.0);

                    // Einheitlicher VS-Code-Pill-Container (Suchfeld + | + Agent-Icon + Chevron)
                    let pill_w = (ui.available_width() - 36.0).max(170.0);
                    let mut search_rect = egui::Rect::NOTHING;

                    egui::Frame::none()
                        .fill(Color32::from_rgb(34, 37, 42))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(66, 71, 80)))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 1.5))
                        .show(ui, |ui| {
                            ui.set_width(pill_w);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                let text_w = (pill_w - 64.0).max(110.0);
                                let ws_hint = m.workspace_root
                                    .as_ref()
                                    .and_then(|p| p.file_name())
                                    .map(|n| n.to_string_lossy().to_string())
                                    .unwrap_or_else(|| {
                                        m.strings.tr(
                                            "Search files (: line, @ symbol, > cmd)",
                                            "Dateien suchen (: Zeile, @ Symbol, > Befehl)",
                                        ).to_string()
                                    });

                                let search_resp = ui.add_sized(
                                    [text_w, 20.0],
                                    egui::TextEdit::singleline(&mut m.command_center_query)
                                        .frame(false)
                                        .hint_text(ws_hint),
                                );
                                search_rect = search_resp.rect;

                                if search_resp.gained_focus() || search_resp.changed() {
                                    m.command_center_open = true;
                                }

                                // Vertikaler Trennstrich wie in VS Code
                                let (div_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 16.0), egui::Sense::hover());
                                ui.painter().line_segment(
                                    [egui::pos2(div_rect.center().x, div_rect.top() + 1.0), egui::pos2(div_rect.center().x, div_rect.bottom() - 1.0)],
                                    Stroke::new(1.0_f32, Color32::from_rgb(72, 77, 86)),
                                );

                                // KI-Agenten-Toggle (Vektor-Icon)
                                if vs_agent_button(
                                    ui,
                                    m.show_right_chat,
                                    m.strings.tr("Toggle AI Agent Chat", "KI-Agenten-Chat umschalten"),
                                ) {
                                    m.show_right_chat = !m.show_right_chat;
                                }

                                // Vektor-Chevron mit Dropdown-Menü
                                let chev_resp = vs_chevron_button(
                                    ui,
                                    m.strings.tr("Agent & Quick Actions", "Agent & Schnellaktionen"),
                                );
                                let chev_popup = ui.make_persistent_id("vs_agent_chevron_popup");
                                if chev_resp.clicked() {
                                    ui.memory_mut(|mem| mem.toggle_popup(chev_popup));
                                }
                                egui::popup_below_widget(ui, chev_popup, &chev_resp, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                                    ui.set_min_width(190.0);
                                    if ui.button(m.strings.tr("Open Agent Chat", "Agenten-Chat öffnen")).clicked() {
                                        m.show_right_chat = true;
                                    }
                                    if ui.button(m.strings.tr("Command Palette (>)", "Befehlspalette (>)")).clicked() {
                                        controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                                    }
                                    if ui.button(m.strings.tr("Search in Workspace (%)", "Im Workspace suchen (%)")).clicked() {
                                        m.show_left_sidebar = true;
                                        m.sidebar_mode = SidebarMode::Search;
                                    }
                                });
                            });
                        });

                    ui.add_space(4.0);
                    let agent_hotkey = ctx.input(|i| i.modifiers.ctrl && i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::A));
                    if vs_agent_window_button(
                        ui,
                        m.agent_window_open,
                        m.strings.tr(
                            "Open in Agent Window (Ctrl+Shift+Alt+A)",
                            "Im Agenten-Fenster öffnen (STRG+UMSCHALTTASTE+ALT+A)",
                        ),
                    ) || agent_hotkey
                    {
                        m.agent_window_open = !m.agent_window_open;
                    }

                    // VS-Code Quick-Pick Dropdown direkt unter der Pill-Suchleiste
                    quick_pick::render(ctx, m, search_rect, pill_w, current_tab);
                });
}
