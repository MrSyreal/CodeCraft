use eframe::egui::{self, Color32, RichText};
use crate::model::{BottomTab, CodeCraftModel};

use super::widgets::*;

pub(super) fn render_header(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    let row_w = ui.available_width();
    let is_term = matches!(m.bottom_tab, BottomTab::Terminal);

    // Rechts (Terminal-Aktionen): 4 = Voll, 3 = ohne bash-Badge, 2 = ohne Split/Kill, 1 = nur × + •••, 0 = ☰
    let term_stage: usize = if !is_term {
        if row_w >= 260.0 { 4 } else { 0 }
    } else if row_w >= 740.0 {
        4
    } else if row_w >= 600.0 {
        3
    } else if row_w >= 470.0 {
        2
    } else if row_w >= 340.0 {
        1
    } else {
        0
    };

    let right_reserve: f32 = if !is_term {
        34.0
    } else {
        match term_stage {
            4 => 255.0,
            3 => 172.0,
            2 => 116.0,
            1 => 64.0,
            _ => 34.0,
        }
    };

    let tabs: [(BottomTab, &str, f32); 5] = [
        (BottomTab::Problems, m.strings.tr("Problems", "Probleme"), 76.0),
        (BottomTab::Output, m.strings.tr("Output", "Ausgabe"), 72.0),
        (BottomTab::DebugConsole, m.strings.tr("Debug Console", "Debugging-Konsole"), 136.0),
        (BottomTab::Terminal, "Terminal", 72.0),
        (BottomTab::Ports, "Ports", 54.0),
    ];

    let left_avail = (row_w - right_reserve - 38.0).max(0.0);
    let mut used_w = 0.0_f32;
    let mut left_vis = 0usize;
    for &(_, _, est_w) in &tabs {
        if used_w + est_w <= left_avail {
            used_w += est_w;
            left_vis += 1;
        } else {
            break;
        }
    }

    ui.horizontal(|ui| {
        // --- LINKS: Panel-Tabs (Voll -> ••• -> ☰) ---
        for &(tab_kind, label, _) in &tabs[..left_vis] {
            ui.selectable_value(&mut m.bottom_tab, tab_kind, label);
        }

        if left_vis < tabs.len() {
            let is_hamburger = left_vis == 0;
            let active_label = tabs
                .iter()
                .find(|(k, _, _)| *k == m.bottom_tab)
                .map(|(_, l, _)| *l)
                .unwrap_or("Panel");
            let tip = if is_hamburger {
                format!("{}: {}", m.strings.tr("Panel Views", "Panel-Ansichten"), active_label)
            } else {
                m.strings.tr("More Panel Views...", "Weitere Panel-Tabs...") .to_string()
            };
            let pid = ui.make_persistent_id("vs_bp_tabs_overflow");
            let resp = crate::ui::menus::vs_overflow_icon(ui, is_hamburger, &tip);
            if resp.clicked() {
                ui.memory_mut(|mem| mem.toggle_popup(pid));
            }
            if is_hamburger && left_avail >= 60.0 {
                ui.label(
                    RichText::new(active_label)
                        .size(11.5)
                        .strong()
                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                );
            }
            egui::popup_below_widget(
                ui,
                pid,
                &resp,
                egui::PopupCloseBehavior::CloseOnClickOutside,
                |ui| {
                    ui.set_min_width(185.0);
                    for &(tab_kind, label, _) in &tabs[left_vis..] {
                        let sel = m.bottom_tab == tab_kind;
                        let item_lbl = format!("{} {}", if sel { "✓" } else { "  " }, label);
                        if ui.selectable_label(sel, item_lbl).clicked() {
                            m.bottom_tab = tab_kind;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    }
                },
            );
        }

        // --- RECHTS: Terminal-Aktionen & Schließen (Voll -> ••• -> ☰) ---
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if term_stage > 0 {
                if ui
                    .small_button("×")
                    .on_hover_text(m.strings.tr("Close Panel", "Panel schließen"))
                    .clicked()
                {
                    m.show_bottom_panel = false;
                }
            }

            if !is_term && term_stage == 0 {
                let pid = ui.make_persistent_id("vs_bp_right_min_menu");
                let resp = crate::ui::menus::vs_overflow_icon(
                    ui,
                    true,
                    m.strings.tr("Panel Actions", "Panel-Aktionen"),
                );
                if resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(pid));
                }
                egui::popup_below_widget(
                    ui,
                    pid,
                    &resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_min_width(170.0);
                        if ui.button(m.strings.tr("Close Panel", "Panel schließen")).clicked() {
                            m.show_bottom_panel = false;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
                return;
            }

            if is_term {
                m.ensure_terminal_session();
                let active_idx = m.active_terminal;
                let active_title = m.terminals[active_idx].title.clone();

                let vs_menu_item = |ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool| -> bool {
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2(350.0, 26.0),
                        if enabled { egui::Sense::click() } else { egui::Sense::hover() },
                    );
                    if ui.is_rect_visible(rect) {
                        let hovered = enabled && resp.hovered();
                        if hovered {
                            ui.painter().rect_filled(
                                rect.shrink2(egui::vec2(4.0, 1.0)),
                                egui::Rounding::same(4.0),
                                Color32::from_rgb(4, 57, 94),
                            );
                        }
                        let fg = if !enabled {
                            Color32::from_rgb(110, 110, 110)
                        } else if hovered {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(204, 204, 204)
                        };
                        ui.painter().text(
                            egui::pos2(rect.left() + 14.0, rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(12.5),
                            fg,
                        );
                        if !shortcut.is_empty() {
                            ui.painter().text(
                                egui::pos2(rect.right() - 14.0, rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                shortcut,
                                egui::FontId::proportional(11.0),
                                Color32::from_rgb(140, 140, 140),
                            );
                        }
                    }
                    enabled && resp.clicked()
                };

                // ••• oder ☰ Menü (enthält zusätzlich alle eingeklappten Terminal-Buttons)
                let is_term_hamburger = term_stage == 0;
                let more_id = ui.make_persistent_id("vs_term_more_overflow");
                let more_tip = if is_term_hamburger {
                    m.strings.tr("Terminal Menu", "Terminal-Menü")
                } else {
                    m.strings.tr("More Terminal Actions...", "Weitere Terminal-Aktionen...")
                };
                let more_resp = crate::ui::menus::vs_overflow_icon(ui, is_term_hamburger, more_tip);
                if more_resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(more_id));
                }
                egui::popup::popup_below_widget(
                    ui,
                    more_id,
                    &more_resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui: &mut egui::Ui| {
                        ui.set_min_width(356.0);

                        if term_stage < 4 {
                            if term_stage < 2 {
                                if vs_menu_item(ui, m.strings.tr("New Terminal (+)", "Neues Terminal (+)"), "", true) {
                                    let prof = m.default_shell_profile.clone();
                                    m.add_terminal_session_with_shell(Some(&prof), None);
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                                ui.menu_button(m.strings.tr("Launch Profile...", "Profil starten..."), |ui| {
                                    for (label, bin) in [
                                        ("bash", "/bin/bash"),
                                        ("zsh", "/bin/zsh"),
                                        ("sh", "/bin/sh"),
                                        ("python3", "python3"),
                                        ("JavaScript-Debugterminal", "node"),
                                    ] {
                                        if ui.button(label).clicked() {
                                            m.add_terminal_session_with_shell(Some(label), Some(bin));
                                            ui.close_menu();
                                        }
                                    }
                                });
                            }
                            if term_stage < 3 {
                                if vs_menu_item(ui, m.strings.tr("Split Terminal", "Terminal teilen"), "", true) {
                                    crate::controller::terminal_split(m);
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                                if vs_menu_item(ui, m.strings.tr("Kill Terminal", "Terminal beenden"), "Del", true) {
                                    m.close_terminal_session(active_idx);
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            }
                            if m.terminals.len() > 1 {
                                let sw_lbl = format!(
                                    "{} ({}/{})",
                                    m.strings.tr("Switch Terminal", "Terminal wechseln"),
                                    active_idx + 1,
                                    m.terminals.len()
                                );
                                if vs_menu_item(ui, &sw_lbl, "", true) {
                                    m.active_terminal = (active_idx + 1) % m.terminals.len();
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            }
                            if term_stage == 0 {
                                if vs_menu_item(ui, m.strings.tr("Close Panel", "Panel schließen"), "STRG+J", true) {
                                    m.show_bottom_panel = false;
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            }
                            ui.separator();
                        }

                        if active_idx < m.terminals.len() {
                            if vs_menu_item(ui, m.strings.tr("Scroll to Previous Command", "Zu vorherigem Befehl scrollen"), "STRG+UpArrow", true) {
                                m.terminals[active_idx].pty.scroll_to_prev_prompt();
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if vs_menu_item(ui, m.strings.tr("Scroll to Next Command", "Zu nächstem Befehl scrollen"), "STRG+DownArrow", true) {
                                m.terminals[active_idx].pty.scroll_to_next_prompt();
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                            if vs_menu_item(ui, m.strings.tr("Clear Terminal", "Terminal löschen"), "", true) {
                                m.terminals[active_idx].pty.clear_screen();
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                        if vs_menu_item(ui, m.strings.tr("Run Active File", "Aktive Datei ausführen"), "", true) {
                            crate::controller::terminal_run_active_file(m);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Run Selected Text", "Ausgewählten Text ausführen"), "", true) {
                            crate::controller::terminal_run_selection(m, ctx);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Start Dictation", "Diktat starten"), "", false) {
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        ui.separator();
                        if vs_menu_item(ui, m.strings.tr("Change to Current Directory...", "Zum aktuellen Verzeichnis wechseln..."), "STRG+G", true) {
                            crate::controller::terminal_cd_workspace(m);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Run Recently Used Command...", "Zuletzt verwendeten Befehl ausführen..."), "STRG+ALT+R", true) {
                            crate::controller::terminal_run_last_command(m);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );

                // 🗑 Aktives Terminal beenden (sichtbar ab Stufe 3)
                if term_stage >= 3
                    && paint_trash_icon(ui, 20.0)
                        .on_hover_text(m.strings.tr("Kill Terminal", "Terminal beenden"))
                        .clicked()
                {
                    m.close_terminal_session(active_idx);
                }

                // | Terminal teilen (sichtbar ab Stufe 3)
                if term_stage >= 3 {
                    let is_split = m.split_terminal.is_some();
                    if paint_split_icon(ui, 20.0, is_split)
                        .on_hover_text(m.strings.tr("Split Terminal", "Terminal teilen"))
                        .clicked()
                    {
                        crate::controller::terminal_split(m);
                    }
                }

                // ⌄ Dropdown-Menü direkt neben + (sichtbar ab Stufe 2)
                if term_stage >= 2 {
                    let chev_id = ui.make_persistent_id("vs_term_profile_menu");
                    let chev_resp = paint_chevron_down(ui, 20.0)
                        .on_hover_text(m.strings.tr("Launch Profile...", "Profil starten..."));
                    if chev_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(chev_id));
                    }
                    egui::popup::popup_below_widget(ui, chev_id, &chev_resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui: &mut egui::Ui| {
                        ui.set_min_width(356.0);
                        if vs_menu_item(ui, m.strings.tr("New Terminal", "Neues Terminal"), "", true) {
                            let prof = m.default_shell_profile.clone();
                            m.add_terminal_session_with_shell(Some(&prof), None);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("New Terminal Window", "Neues Terminalfenster"), "", true) {
                            crate::controller::terminal_open_new_window(m);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Duplicate Terminal", "Terminal verdoppeln"), "STRG+UMSCHALTTASTE+5", true) {
                            let prof = m.default_shell_profile.clone();
                            m.add_terminal_session_with_shell(Some(&prof), None);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        ui.separator();
                        if vs_menu_item(ui, "CodeCraft Agent CLI", "", true) {
                            m.show_right_chat = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        ui.separator();
                        for (label, bin) in [
                            ("bash", "/bin/bash"),
                            ("zsh", "/bin/zsh"),
                            ("sh", "/bin/sh"),
                            ("python3", "python3"),
                            ("JavaScript-Debugterminal", "node"),
                        ] {
                            if vs_menu_item(ui, label, "", true) {
                                m.add_terminal_session_with_shell(Some(label), Some(bin));
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                        ui.menu_button(m.strings.tr("Split Terminal with Profile", "Terminal mit Profil teilen"), |ui| {
                            for (label, bin) in [("bash", "/bin/bash"), ("zsh", "/bin/zsh"), ("sh", "/bin/sh"), ("python3", "python3")] {
                                if ui.button(label).clicked() {
                                    m.split_active_terminal_with_shell(Some(label), Some(bin));
                                    ui.close_menu();
                                }
                            }
                        });
                        ui.separator();
                        if vs_menu_item(ui, m.strings.tr("Select Default Profile", "Standardprofil auswählen"), "", true) {
                            m.show_settings = true;
                            m.settings_search = "terminal".to_string();
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Configure Terminal Settings", "Terminaleinstellungen konfigurieren"), "", true) {
                            m.show_settings = true;
                            m.settings_search = "terminal".to_string();
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        ui.separator();
                        if vs_menu_item(ui, m.strings.tr("Run Task...", "Task ausführen..."), "", true) {
                            crate::controller::terminal_run_active_file(m);
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if vs_menu_item(ui, m.strings.tr("Configure Tasks...", "Aufgaben konfigurieren..."), "", true) {
                            m.show_settings = true;
                            m.settings_search = "tasks".to_string();
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    });

                    // + Neues Terminal
                    if ui.small_button("+").on_hover_text(m.strings.tr("New Terminal", "Neues Terminal")).clicked() {
                        let prof = m.default_shell_profile.clone();
                        m.add_terminal_session_with_shell(Some(&prof), None);
                    }
                }

                // >_ bash Badge (sichtbar ab Stufe 4 = Voll)
                if term_stage >= 4 && active_idx < m.terminals.len() {
                    let badge_icon = m.terminals[active_idx].pty.tab_icon.clone();
                    let badge_col = m.terminals[active_idx]
                        .pty
                        .tab_color
                        .unwrap_or(crate::ui::theme::current(ui.ctx()).text_muted);
                    let badge_label = if m.terminals.len() > 1 {
                        format!("{} {} ({}/{})", badge_icon, active_title, active_idx + 1, m.terminals.len())
                    } else {
                        format!("{} {}", badge_icon, active_title)
                    };
                    let badge_resp = ui
                        .add(
                            egui::Label::new(RichText::new(badge_label).size(11.5).color(badge_col))
                                .sense(egui::Sense::click()),
                        )
                        .on_hover_text(m.strings.tr(
                            "Click to switch terminal · Right-click for options",
                            "Klicken zum Wechseln · Rechtsklick für Terminal-Optionen",
                        ));

                    if badge_resp.clicked() && m.terminals.len() > 1 {
                        m.active_terminal = (active_idx + 1) % m.terminals.len();
                    }

                    badge_resp.context_menu(|ui| {
                        ui.set_min_width(310.0);
                        if vs_menu_item(ui, m.strings.tr("Duplicate Terminal", "Terminal verdoppeln"), "STRG+UMSCHALTTASTE+5", true) {
                            let prof = m.default_shell_profile.clone();
                            m.add_terminal_session_with_shell(Some(&prof), None);
                            ui.close_menu();
                        }
                        if vs_menu_item(ui, m.strings.tr("Move Terminal into Editor Area", "Terminal im Editorbereich verschieben"), "", true) {
                            crate::controller::terminal_split(m);
                            ui.close_menu();
                        }
                        if vs_menu_item(ui, m.strings.tr("Move Terminal into New Window", "Terminal in neues Fenster verschieben"), "", true) {
                            crate::controller::terminal_open_new_window(m);
                            ui.close_menu();
                        }
                        ui.separator();
                        ui.menu_button(m.strings.tr("Change Color...", "Farbe ändern..."), |ui| {
                            for (name, col) in [
                                ("Standard", None),
                                ("Blau", Some(Color32::from_rgb(79, 193, 255))),
                                ("Grün", Some(Color32::from_rgb(78, 201, 176))),
                                ("Gelb", Some(Color32::from_rgb(220, 220, 170))),
                                ("Rot", Some(Color32::from_rgb(244, 135, 113))),
                                ("Lila", Some(Color32::from_rgb(197, 134, 192))),
                            ] {
                                if ui.button(name).clicked() {
                                    m.terminals[active_idx].pty.tab_color = col;
                                    ui.close_menu();
                                }
                            }
                        });
                        ui.menu_button(m.strings.tr("Change Icon", "Symbol ändern"), |ui| {
                            for ic in [">_", "$", "#", "λ", "⚡"] {
                                if ui.button(ic).clicked() {
                                    m.terminals[active_idx].pty.tab_icon = ic.to_string();
                                    ui.close_menu();
                                }
                            }
                        });
                        if vs_menu_item(ui, m.strings.tr("Toggle Size to Content Width", "Größe auf Inhaltsbreite umschalten"), "ALT+Z", true) {
                            m.terminals[active_idx].pty.word_wrap = !m.terminals[active_idx].pty.word_wrap;
                            ui.close_menu();
                        }
                        ui.menu_button(m.strings.tr("Rename... (F2)", "Umbenennen... (F2)"), |ui| {
                            ui.horizontal(|ui| {
                                let r = ui.text_edit_singleline(&mut m.terminals[active_idx].title);
                                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    ui.close_menu();
                                }
                            });
                        });
                        ui.separator();
                        if vs_menu_item(ui, m.strings.tr("Kill Terminal", "Terminal beenden"), "Del", true) {
                            m.close_terminal_session(active_idx);
                            ui.close_menu();
                        }
                    });
                }
            }
        });
    });
}
