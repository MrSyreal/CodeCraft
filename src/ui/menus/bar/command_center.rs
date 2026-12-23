use eframe::egui::{self, Margin, Rounding, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};

use crate::ui::menus::widgets::*;

use super::quick_pick;

pub(super) fn render(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, center_rect: egui::Rect) {
    ui.allocate_new_ui(
        egui::UiBuilder::new()
            .max_rect(center_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;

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

            // Hotkeys bleiben unabhängig von der Overflow-Stufe aktiv
            let mut do_back = can_back && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft));
            let mut do_fwd = can_fwd && ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight));
            let mut do_toggle_agent_win = ctx.input(|i| {
                i.modifiers.ctrl && i.modifiers.shift && i.modifiers.alt && i.key_pressed(egui::Key::A)
            });

            // Stufen für die Mitte: 3 = Voll, 2 = Agentenfenster/Chevron in •••, 1 = auch ←/→/🤖 in •••, 0 = ☰
            let avail_w = center_rect.width();
            let stage: u8 = if avail_w >= 360.0 {
                3
            } else if avail_w >= 265.0 {
                2
            } else if avail_w >= 175.0 {
                1
            } else {
                0
            };

            if stage >= 2 {
                if vs_nav_arrow(ui, true, can_back, m.strings.tr("Go Back (Alt+Left)", "Zurück (Alt+Links)")) {
                    do_back = true;
                }
                if vs_nav_arrow(ui, false, can_fwd, m.strings.tr("Go Forward (Alt+Right)", "Vorwärts (Alt+Rechts)")) {
                    do_fwd = true;
                }
                ui.add_space(2.0);
            }

            let mut search_rect = center_rect;
            let mut pill_w = 240.0_f32;

            if stage >= 1 {
                // 16 px für den horizontalen Rahmen-Innenabstand (2 × 8 px) mit abziehen
                pill_w = if stage >= 2 {
                    (avail_w - 108.0).clamp(120.0, 520.0)
                } else {
                    (avail_w - 58.0).clamp(80.0, 520.0)
                };

                egui::Frame::none()
                    .fill(crate::ui::theme::current(ui.ctx()).bg_input)
                    .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::symmetric(8.0, 1.5))
                    .show(ui, |ui| {
                        ui.set_width(pill_w);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let text_w = if stage == 3 {
                                (pill_w - 64.0).max(56.0)
                            } else if stage == 2 {
                                (pill_w - 40.0).max(60.0)
                            } else {
                                (pill_w - 4.0).max(60.0)
                            };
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

                            if stage >= 2 {
                                // Vertikaler Trennstrich wie gewohnt
                                let (div_rect, _) = ui.allocate_exact_size(egui::vec2(6.0, 16.0), egui::Sense::hover());
                                ui.painter().line_segment(
                                    [egui::pos2(div_rect.center().x, div_rect.top() + 1.0), egui::pos2(div_rect.center().x, div_rect.bottom() - 1.0)],
                                    Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border),
                                );

                                // KI-Agenten-Toggle (Vektor-Icon)
                                if vs_agent_button(
                                    ui,
                                    m.show_right_chat,
                                    m.strings.tr("Toggle AI Agent Chat", "KI-Agenten-Chat umschalten"),
                                ) {
                                    m.show_right_chat = !m.show_right_chat;
                                }
                            }

                            if stage == 3 {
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
                            }
                        });
                    });

                ui.add_space(2.0);
            }

            if stage == 3 {
                if vs_agent_window_button(
                    ui,
                    m.agent_window_open,
                    m.strings.tr(
                        "Open in Agent Window (Ctrl+Shift+Alt+A)",
                        "Im Agenten-Fenster öffnen (STRG+UMSCHALTTASTE+ALT+A)",
                    ),
                ) {
                    do_toggle_agent_win = true;
                }
            } else {
                let is_hamburger = stage == 0;
                let ov_tip = if is_hamburger {
                    m.strings.tr("Search & Navigation Menu", "Suche & Navigationsmenü")
                } else {
                    m.strings.tr("More Navigation & Agent Actions...", "Weitere Navigations- & Agenten-Aktionen...")
                };
                let ov_id = ui.make_persistent_id("vs_cmd_center_overflow");
                let ov_resp = vs_overflow_icon(ui, is_hamburger, ov_tip);
                if is_hamburger {
                    search_rect = ov_resp.rect;
                    pill_w = 260.0;
                }
                if ov_resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(ov_id));
                }
                egui::popup_below_widget(
                    ui,
                    ov_id,
                    &ov_resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_min_width(235.0);
                        if stage == 0 {
                            if ui.button(m.strings.tr("Search Files / Quick Open...", "Dateien suchen / Schnellzugriff...")).clicked() {
                                m.command_center_open = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            ui.separator();
                        }
                        if stage < 2 {
                            if ui.add_enabled(can_back, egui::Button::new(m.strings.tr("Go Back (Alt+Left)", "Zurück (Alt+Links)"))).clicked() {
                                do_back = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if ui.add_enabled(can_fwd, egui::Button::new(m.strings.tr("Go Forward (Alt+Right)", "Vorwärts (Alt+Rechts)"))).clicked() {
                                do_fwd = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            ui.separator();
                            let chat_lbl = format!(
                                "{} {}",
                                if m.show_right_chat { "✓" } else { "  " },
                                m.strings.tr("AI Agent Chat", "KI-Agenten-Chat")
                            );
                            if ui.button(chat_lbl).clicked() {
                                m.show_right_chat = !m.show_right_chat;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        } else {
                            if ui.button(m.strings.tr("Open Agent Chat", "Agenten-Chat öffnen")).clicked() {
                                m.show_right_chat = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                        let aw_lbl = format!(
                            "{} {}",
                            if m.agent_window_open { "✓" } else { "  " },
                            m.strings.tr("Agent Window (Ctrl+Shift+Alt+A)", "Agenten-Fenster (Strg+Umschalt+Alt+A)")
                        );
                        if ui.button(aw_lbl).clicked() {
                            do_toggle_agent_win = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        ui.separator();
                        if ui.button(m.strings.tr("Command Palette (>)", "Befehlspalette (>)")).clicked() {
                            controller::execute_command(m, Command::ToggleCommandPalette, ctx);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if ui.button(m.strings.tr("Search in Workspace (%)", "Im Workspace suchen (%)")).clicked() {
                            m.show_left_sidebar = true;
                            m.sidebar_mode = SidebarMode::Search;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
            }

            if do_back && can_back {
                m.nav_pos -= 1;
                if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                    focus_tab_across_groups(m, t_idx);
                }
            }
            if do_fwd && can_fwd {
                m.nav_pos += 1;
                if let Some(&t_idx) = m.nav_history.get(m.nav_pos) {
                    focus_tab_across_groups(m, t_idx);
                }
            }
            if do_toggle_agent_win {
                m.agent_window_open = !m.agent_window_open;
            }

            // Quick-Pick Dropdown direkt unter der Pill-Suchleiste (bzw. unter ☰)
            quick_pick::render(ctx, m, search_rect, pill_w, current_tab);
        },
    );
}
