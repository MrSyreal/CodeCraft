use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::model::{BottomTab, CodeCraftModel};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_bottom_panel {
        egui::TopBottomPanel::bottom("bottom_panel")
            .resizable(false)
            .exact_height(m.bottom_panel_height)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 6.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Problems, "Probleme");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Output, "Ausgabe");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::DebugConsole, "Debugging-Konsole");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Terminal, "Terminal");
                    ui.selectable_value(&mut m.bottom_tab, BottomTab::Ports, "Ports");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text(m.strings.tr("Close Panel", "Panel schließen")).clicked() {
                            m.show_bottom_panel = false;
                        }
                        if matches!(m.bottom_tab, BottomTab::Terminal) {
                            m.ensure_terminal_session();
                            let active_idx = m.active_terminal;
                            let active_title = m.terminals[active_idx].title.clone();

                            let vs_menu_item = |ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool| -> bool {
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(370.0, 26.0),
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

                            // ••• Menü (exakt wie Screenshot 1)
                            let more_resp = ui.menu_button("•••", |ui| {
                                ui.set_min_width(376.0);
                                if vs_menu_item(ui, m.strings.tr("Scroll to Previous Command", "Zu vorherigem Befehl scrollen"), "STRG+UpArrow", true) {
                                    m.terminals[active_idx].pty.scroll_to_prev_prompt();
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Scroll to Next Command", "Zu nächstem Befehl scrollen"), "STRG+DownArrow", true) {
                                    m.terminals[active_idx].pty.scroll_to_next_prompt();
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Clear Terminal", "Terminal löschen"), "", true) {
                                    m.terminals[active_idx].pty.clear_screen();
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Run Active File", "Aktive Datei ausführen"), "", true) {
                                    crate::controller::terminal_run_active_file(m);
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Run Selected Text", "Ausgewählten Text ausführen"), "", true) {
                                    crate::controller::terminal_run_selection(m, ctx);
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Start Dictation", "Diktat starten"), "", false) {
                                    ui.close_menu();
                                }
                                ui.separator();
                                if vs_menu_item(ui, m.strings.tr("Change to Current Directory...", "Zum aktuellen Verzeichnis wechseln..."), "STRG+G", true) {
                                    crate::controller::terminal_cd_workspace(m);
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Run Recently Used Command...", "Zuletzt verwendeten Befehl ausführen..."), "STRG+ALT+R", true) {
                                    crate::controller::terminal_run_last_command(m);
                                    ui.close_menu();
                                }
                            });
                            let _ = more_resp;

                            // 🗑 Aktives Terminal beenden
                            if paint_trash_icon(ui, 20.0)
                                .on_hover_text(m.strings.tr("Kill Terminal", "Terminal beenden"))
                                .clicked()
                            {
                                m.close_terminal_session(active_idx);
                            }

                            // | Terminal teilen
                            let is_split = m.split_terminal.is_some();
                            if paint_split_icon(ui, 20.0, is_split)
                                .on_hover_text(m.strings.tr("Split Terminal", "Terminal teilen"))
                                .clicked()
                            {
                                crate::controller::terminal_split(m);
                            }

                            // ⌄ Dropdown-Menü direkt neben + (VS-Code-Stil)
                            let chev_id = ui.make_persistent_id("vs_term_profile_menu");
                            let chev_resp = paint_chevron_down(ui, 20.0)
                                .on_hover_text(m.strings.tr("Launch Profile...", "Profil starten..."));
                            if chev_resp.clicked() {
                                ui.memory_mut(|mem| mem.toggle_popup(chev_id));
                            }
                            egui::popup::popup_below_widget(ui, chev_id, &chev_resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui: &mut egui::Ui| {
                                ui.set_min_width(376.0);
                                if vs_menu_item(ui, m.strings.tr("New Terminal", "Neues Terminal"), "", true) {
                                    let prof = m.default_shell_profile.clone();
                                    m.add_terminal_session_with_shell(Some(&prof), None);
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("New Terminal Window", "Neues Terminalfenster"), "", true) {
                                    crate::controller::terminal_open_new_window(m);
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Duplicate Terminal", "Terminal verdoppeln"), "STRG+UMSCHALTTASTE+5", true) {
                                    let prof = m.default_shell_profile.clone();
                                    m.add_terminal_session_with_shell(Some(&prof), None);
                                    ui.close_menu();
                                }
                                ui.separator();
                                if vs_menu_item(ui, "CodeCraft Agent CLI", "", true) {
                                    m.show_right_chat = true;
                                    ui.close_menu();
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
                                    ui.close_menu();
                                }
                                if vs_menu_item(ui, m.strings.tr("Configure Terminal Settings", "Terminaleinstellungen konfigurieren"), "", true) {
                                    m.show_settings = true;
                                    m.settings_search = "terminal".to_string();
                                    ui.close_menu();
                                }
                                ui.separator();
                                if vs_menu_item(ui, m.strings.tr("Run Task...", "Task ausführen..."), "", true) {
                                    crate::controller::terminal_run_active_file(m);
                                    ui.close_menu();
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

                            // >_ bash Badge (Linksklick: Session wechseln, Rechtsklick: VS-Code-Kontextmenü)
                            let badge_icon = m.terminals[active_idx].pty.tab_icon.clone();
                            let badge_col = m.terminals[active_idx].pty.tab_color.unwrap_or(TEXT_MUTED);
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

                            // Linksklick: nächste Session aktivieren (oder Popup)
                            if badge_resp.clicked() && m.terminals.len() > 1 {
                                m.active_terminal = (active_idx + 1) % m.terminals.len();
                            }

                            // Rechtsklick: VS-Code Bash-Kontextmenü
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
                    });
                });
                ui.separator();
                match m.bottom_tab {
                    BottomTab::Terminal => {
                        m.ensure_terminal_session();
                        let mut any_data = false;
                        let mut any_running = false;
                        for sess in &mut m.terminals {
                            if sess.pty.poll() {
                                any_data = true;
                            }
                            if sess.pty.running {
                                any_running = true;
                            }
                        }
                        if any_data {
                            ctx.request_repaint();
                        } else if any_running {
                            ctx.request_repaint_after(std::time::Duration::from_millis(50));
                        }

                        let ws_root = m.workspace_root.clone();
                        let active_idx = m.active_terminal;
                        let split_idx = m.split_terminal;
                        let total_h = ui.available_height().max(50.0);
                        let main_w = ui.available_width().max(120.0);

                        let action_add = false;
                        let action_split = false;
                        let action_select: Option<usize> = None;
                        let action_close: Option<usize> = None;
                        let mut pending_link: Option<crate::terminal::TerminalLink> = None;

                        ui.horizontal_top(|ui| {
                            // Linker Bereich: Einzelnes Terminal oder 2 Terminals im Split-View
                            ui.allocate_ui_with_layout(
                                egui::vec2(main_w, total_h),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    if let Some(sp_idx) = split_idx {
                                        if sp_idx != active_idx && sp_idx < m.terminals.len() {
                                            ui.columns(2, |cols| {
                                                let (left_sess, right_sess) = if active_idx < sp_idx {
                                                    let (a, b) = m.terminals.split_at_mut(sp_idx);
                                                    (&mut a[active_idx], &mut b[0])
                                                } else {
                                                    let (a, b) = m.terminals.split_at_mut(active_idx);
                                                    (&mut b[0], &mut a[sp_idx])
                                                };
                                                render_terminal_pane(
                                                    &mut cols[0],
                                                    ctx,
                                                    left_sess,
                                                    ws_root.as_deref(),
                                                    &m.strings,
                                                    &mut m.status_message,
                                                    &mut pending_link,
                                                );
                                                render_terminal_pane(
                                                    &mut cols[1],
                                                    ctx,
                                                    right_sess,
                                                    ws_root.as_deref(),
                                                    &m.strings,
                                                    &mut m.status_message,
                                                    &mut pending_link,
                                                );
                                            });
                                        } else {
                                            render_terminal_pane(
                                                ui,
                                                ctx,
                                                &mut m.terminals[active_idx],
                                                ws_root.as_deref(),
                                                &m.strings,
                                                &mut m.status_message,
                                                &mut pending_link,
                                            );
                                        }
                                    } else {
                                        render_terminal_pane(
                                            ui,
                                            ctx,
                                            &mut m.terminals[active_idx],
                                            ws_root.as_deref(),
                                            &m.strings,
                                            &mut m.status_message,
                                            &mut pending_link,
                                        );
                                    }
                                },
                            );



                        });
                        if action_add {
                            m.add_terminal_session();
                        }
                        if action_split {
                            m.split_active_terminal();
                        }
                        if let Some(idx) = action_select {
                            m.active_terminal = idx;
                            if m.split_terminal == Some(idx) {
                                m.split_terminal = None;
                            }
                        }
                        if let Some(idx) = action_close {
                            m.close_terminal_session(idx);
                        }
                        if let Some(link) = pending_link {
                            match link {
                                crate::terminal::TerminalLink::Url(url) => {
                                    crate::controller::open_url_in_browser(m, &url);
                                }
                                crate::terminal::TerminalLink::FilePath { path, line } => {
                                    let p = std::path::PathBuf::from(&path);
                                    let resolved = if p.is_absolute() {
                                        p
                                    } else if let Some(ws) = &m.workspace_root {
                                        ws.join(&p)
                                    } else {
                                        p
                                    };
                                    if resolved.is_file() {
                                        crate::controller::open_file_at_line(m, ctx, &resolved, line);
                                    } else {
                                        m.status_message = format!(
                                            "{} {}",
                                            m.strings.tr("File not found:", "Datei nicht gefunden:"),
                                            path
                                        );
                                    }
                                }
                            }
                        }
                    }
                    BottomTab::Problems => {
                        m.lsp.poll();
                        if m.lsp.diagnostics.is_empty() {
                            ui.label(RichText::new(format!("Keine Probleme. (LSP: {})", m.lsp.language)).color(TEXT_MUTED));
                        } else {
                            let mut clicked_diag: Option<String> = None;
                            for diag in &m.lsp.diagnostics {
                                if ui
                                    .selectable_label(
                                        false,
                                        RichText::new(diag).color(Color32::from_rgb(244, 135, 113)).size(12.0),
                                    )
                                    .on_hover_text("Klicken zum Hervorheben in der Statusleiste")
                                    .clicked()
                                {
                                    clicked_diag = Some(diag.clone());
                                }
                            }
                            if let Some(d) = clicked_diag {
                                m.status_message = format!("LSP-Problem: {}", d);
                            }
                        }
                    }
                    BottomTab::Output => {
                        ui.label(RichText::new(format!("Status: {}", m.status_message)).color(TEXT_BRIGHT));
                    }
                    BottomTab::DebugConsole => {
                        ui.label(RichText::new("Keine aktive Debug-Sitzung.").color(TEXT_MUTED));
                    }
                    BottomTab::Ports => {
                        if m.forwarded_ports.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    m.strings.tr("No forwarded ports. Forward a port to access your locally running services over the internet.", "Keine weitergeleiteten Ports. Leiten Sie einen Port weiter, um über das Internet auf Ihre lokal ausgeführten Dienste zuzugreifen."),
                                )
                                .size(12.0)
                                .color(TEXT_BRIGHT),
                            );
                            ui.add_space(8.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("   Weiterleiten eines Ports   ").color(Color32::WHITE),
                                    )
                                    .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.show_port_dialog = true;
                            }
                        } else {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("+ Weiterleiten eines Ports").color(Color32::WHITE),
                                        )
                                        .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    m.show_port_dialog = true;
                                }
                                if ui.small_button(m.strings.tr("↻ Check Status", "↻ Status prüfen")).clicked() {
                                    for p in &mut m.forwarded_ports {
                                        let addr = format!("127.0.0.1:{}", p.port);
                                        p.active = std::net::TcpStream::connect_timeout(
                                            &addr.parse().unwrap(),
                                            std::time::Duration::from_millis(120),
                                        )
                                        .is_ok();
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            let mut remove_idx: Option<usize> = None;
                            egui::Grid::new("ports_table_grid")
                                .num_columns(4)
                                .spacing([18.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Port").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Name").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Status").strong().color(TEXT_MUTED));
                                    ui.label(RichText::new("Aktionen").strong().color(TEXT_MUTED));
                                    ui.end_row();

                                    for (idx, p) in m.forwarded_ports.iter().enumerate() {
                                        ui.label(RichText::new(p.port.to_string()).color(TEXT_BRIGHT));
                                        ui.label(RichText::new(&p.label).color(TEXT_BRIGHT));
                                        let (st_txt, st_col) = if p.active {
                                            ("● Aktiv", Color32::from_rgb(80, 200, 120))
                                        } else {
                                            ("○ Inaktiv", TEXT_MUTED)
                                        };
                                        ui.label(RichText::new(st_txt).color(st_col));
                                        ui.horizontal(|ui| {
                                            if ui.small_button(m.strings.tr("Open", "Öffnen")).on_hover_text(m.strings.tr("Open in browser", "Im Browser öffnen")).clicked() {
                                                let url = format!("http://127.0.0.1:{}", p.port);
                                                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                                            }
                                            if ui.small_button("✖").on_hover_text("Port entfernen").clicked() {
                                                remove_idx = Some(idx);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                            if let Some(idx) = remove_idx {
                                m.forwarded_ports.remove(idx);
                            }
                        }
                    }
                }
            });

        egui::TopBottomPanel::bottom("bottom_panel_resize_handle")
            .exact_height(6.0)
            .frame(egui::Frame::none().fill(BG_CHROME))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let resp = ui.interact(rect, ui.id().with("bp_drag"), egui::Sense::drag());
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    ui.painter().line_segment([rect.left_center(), rect.right_center()], Stroke::new(2.0_f32, ACCENT_BLUE));
                }
                if resp.dragged() {
                    m.bottom_panel_height = (m.bottom_panel_height - resp.drag_delta().y).clamp(80.0, 600.0);
                }
            });
    }

}

fn read_terminal_clipboard() -> Option<String> {
    let cmds: &[(&str, &[&str])] = &[
        ("wl-paste", &["-n"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["-ob"]),
    ];
    for (bin, args) in cmds {
        if let Ok(out) = std::process::Command::new(bin).args(*args).output() {
            if out.status.success() {
                if let Ok(s) = String::from_utf8(out.stdout) {
                    return Some(s);
                }
            }
        }
    }
    None
}

fn paint_chevron_down(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(16.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(204, 204, 204)
        };
        if resp.hovered() {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), Color32::from_rgb(55, 55, 61));
        }
        let c = rect.center();
        let stroke = egui::Stroke::new(1.35_f32, col);
        ui.painter().line_segment([egui::pos2(c.x - 3.3, c.y - 1.5), egui::pos2(c.x, c.y + 2.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x, c.y + 2.0), egui::pos2(c.x + 3.3, c.y - 1.5)], stroke);
    }
    resp
}

fn paint_split_icon(ui: &mut egui::Ui, size: f32, active: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if active || resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(204, 204, 204)
        };
        if resp.hovered() || active {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), Color32::from_rgb(55, 55, 61));
        }
        let r = rect.shrink2(egui::vec2(4.0, 5.0));
        let stroke = egui::Stroke::new(1.25_f32, col);
        ui.painter().rect_stroke(r, egui::Rounding::same(1.5), stroke);
        ui.painter().line_segment([egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())], stroke);
    }
    resp
}

fn paint_trash_icon(ui: &mut egui::Ui, size: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(20.0, size), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let col = if resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(204, 204, 204)
        };
        if resp.hovered() {
            ui.painter().rect_filled(rect.shrink(1.0), egui::Rounding::same(3.0), Color32::from_rgb(55, 55, 61));
        }
        let c = rect.center();
        let stroke = egui::Stroke::new(1.2_f32, col);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y - 3.5), egui::pos2(c.x + 4.5, c.y - 3.5)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 2.0, c.y - 5.2), egui::pos2(c.x + 2.0, c.y - 5.2)], stroke);
        ui.painter().rect_stroke(
            egui::Rect::from_min_max(egui::pos2(c.x - 3.3, c.y - 3.5), egui::pos2(c.x + 3.3, c.y + 5.0)),
            egui::Rounding::same(0.8),
            stroke,
        );
    }
    resp
}

fn render_terminal_pane(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut crate::model::TerminalSession,
    workspace_root: Option<&std::path::Path>,
    strings: &crate::i18n::Strings,
    status_message: &mut String,
    pending_link: &mut Option<crate::terminal::TerminalLink>,
) {
    if !session.pty.running && !session.pty.exited {
        session.pty.start(workspace_root);
    }

    let term_id = ui.make_persistent_id(("interactive_pty_terminal", session.id));
    let search_id = ui.make_persistent_id(("interactive_pty_search", session.id));
    let has_focus = ui.memory(|mem| mem.has_focus(term_id));
    let mut focus_search = false;

    if has_focus {
        ui.memory_mut(|mem| {
            mem.set_focus_lock_filter(
                term_id,
                egui::EventFilter {
                    tab: true,
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: true,
                },
            );
        });

        let events = ui.input(|i| i.events.clone());
        let mut handled_ctrl_c = false;
        for ev in events {
            match ev {
                egui::Event::Text(text) => {
                    if !text.is_empty() {
                        session.pty.clear_selection();
                        session.pty.send_bytes(text.as_bytes());
                    }
                }
                egui::Event::Paste(text) => {
                    if !text.is_empty() {
                        session.pty.clear_selection();
                        session.pty.send_bytes(text.as_bytes());
                    }
                }
                egui::Event::Copy => {
                    if !handled_ctrl_c {
                        handled_ctrl_c = true;
                        if let Some(sel) = session.pty.selected_text() {
                            ctx.copy_text(sel);
                            session.pty.clear_selection();
                            *status_message = strings
                                .tr("Terminal selection copied.", "Terminal-Auswahl kopiert.")
                                .to_string();
                        } else {
                            session.pty.send_bytes(b"\x03");
                        }
                    }
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if modifiers.ctrl && !modifiers.alt {
                        match key {
                            egui::Key::F => {
                                session.pty.search_open = true;
                                focus_search = true;
                            }
                            egui::Key::C => {
                                if !handled_ctrl_c {
                                    handled_ctrl_c = true;
                                    if let Some(sel) = session.pty.selected_text() {
                                        ctx.copy_text(sel);
                                        session.pty.clear_selection();
                                        *status_message = strings
                                            .tr("Terminal selection copied.", "Terminal-Auswahl kopiert.")
                                            .to_string();
                                    } else if !modifiers.shift {
                                        session.pty.send_bytes(b"\x03");
                                    }
                                }
                            }
                            egui::Key::A if modifiers.shift => {
                                session.pty.select_all();
                            }
                            egui::Key::V if modifiers.shift => {
                                if let Some(clip) = read_terminal_clipboard() {
                                    if !clip.is_empty() {
                                        session.pty.clear_selection();
                                        session.pty.send_bytes(clip.as_bytes());
                                    }
                                }
                            }
                            egui::Key::D => session.pty.send_bytes(b"\x04"),
                            egui::Key::Z => session.pty.send_bytes(b"\x1a"),
                            egui::Key::L => {
                                session.pty.clear_selection();
                                session.pty.send_bytes(b"\x0c");
                            }
                            egui::Key::A => session.pty.send_bytes(b"\x01"),
                            egui::Key::E => session.pty.send_bytes(b"\x05"),
                            egui::Key::U => session.pty.send_bytes(b"\x15"),
                            egui::Key::K => session.pty.send_bytes(b"\x0b"),
                            egui::Key::W => session.pty.send_bytes(b"\x17"),
                            egui::Key::R => session.pty.send_bytes(b"\x12"),
                            egui::Key::ArrowUp => session.pty.scroll_to_prev_prompt(),
                            egui::Key::ArrowDown => session.pty.scroll_to_next_prompt(),
                            egui::Key::G => {
                                if let Some(ws) = workspace_root {
                                    let esc = ws.display().to_string().replace('"', "\\\"");
                                    session.pty.send_line(&format!("cd \"{}\"", esc));
                                }
                            }
                            _ => {}
                        }
                    } else if modifiers.ctrl && modifiers.alt && key == egui::Key::R {
                        session.pty.send_bytes(b"\x12");
                    } else if modifiers.alt && !modifiers.ctrl && key == egui::Key::Z {
                        session.pty.word_wrap = !session.pty.word_wrap;
                    } else {
                        match key {
                            egui::Key::Enter => {
                                if session.pty.exited {
                                    session.pty.restart(workspace_root);
                                } else {
                                    session.pty.clear_selection();
                                    session.pty.send_bytes(b"\r");
                                }
                            }
                            egui::Key::Backspace => {
                                session.pty.clear_selection();
                                session.pty.send_bytes(b"\x7f");
                            }
                            egui::Key::Tab => session.pty.send_bytes(b"\t"),
                            egui::Key::Escape => {
                                if session.pty.search_open {
                                    session.pty.search_open = false;
                                } else if session.pty.has_selection() {
                                    session.pty.clear_selection();
                                } else {
                                    session.pty.send_bytes(b"\x1b");
                                }
                            }
                            egui::Key::ArrowUp => session.pty.send_bytes(b"\x1b[A"),
                            egui::Key::ArrowDown => session.pty.send_bytes(b"\x1b[B"),
                            egui::Key::ArrowRight => session.pty.send_bytes(b"\x1b[C"),
                            egui::Key::ArrowLeft => session.pty.send_bytes(b"\x1b[D"),
                            egui::Key::Home => session.pty.send_bytes(b"\x1b[H"),
                            egui::Key::End => session.pty.send_bytes(b"\x1b[F"),
                            egui::Key::Delete => session.pty.send_bytes(b"\x1b[3~"),
                            egui::Key::PageUp => session.pty.send_bytes(b"\x1b[5~"),
                            egui::Key::PageDown => session.pty.send_bytes(b"\x1b[6~"),
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let border_col = if has_focus {
        Color32::from_rgb(0, 122, 204)
    } else {
        Color32::from_rgb(45, 45, 48)
    };

    egui::Frame::none()
        .fill(Color32::from_rgb(24, 24, 24))
        .stroke(egui::Stroke::new(if has_focus { 1.0_f32 } else { 0.5_f32 }, border_col))
        .rounding(egui::Rounding::ZERO)
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            if session.pty.search_open {
                ui.horizontal(|ui| {
                    let s_resp = ui.add(
                        egui::TextEdit::singleline(&mut session.pty.search_query)
                            .id(search_id)
                            .desired_width(180.0)
                            .hint_text(strings.tr("Find in terminal...", "Im Terminal suchen...")),
                    );
                    if focus_search {
                        s_resp.request_focus();
                    }
                    if s_resp.changed() {
                        session.pty.update_search(true);
                    }
                    if s_resp.has_focus() {
                        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let shift = ui.input(|i| i.modifiers.shift);
                        let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                        if enter {
                            if shift {
                                session.pty.search_prev();
                            } else {
                                session.pty.search_next();
                            }
                        } else if esc {
                            session.pty.search_open = false;
                            ui.memory_mut(|mem| mem.request_focus(term_id));
                        }
                    }

                    let count_txt = if session.pty.search_matches.is_empty() {
                        "0/0".to_string()
                    } else {
                        format!(
                            "{}/{}",
                            session.pty.search_idx + 1,
                            session.pty.search_matches.len()
                        )
                    };
                    ui.label(RichText::new(count_txt).size(11.0).color(TEXT_MUTED));
                    if ui.small_button("↑").clicked() {
                        session.pty.search_prev();
                    }
                    if ui.small_button("↓").clicked() {
                        session.pty.search_next();
                    }
                    if ui.small_button("×").clicked() {
                        session.pty.search_open = false;
                        ui.memory_mut(|mem| mem.request_focus(term_id));
                    }
                });
                ui.add_space(3.0);
            }

            let avail = ui.available_size();
            let font_size = 12.5_f32;
            let font_id = egui::FontId::monospace(font_size);
            let char_w = ui.fonts(|f| f.glyph_width(&font_id, 'M')).max(1.0);
            let row_h = ui.fonts(|f| f.row_height(&font_id)).max(1.0);
            let dyn_cols = ((avail.x - 16.0).max(120.0) / char_w).floor() as u16;
            let dyn_rows = ((avail.y - 8.0).max(60.0) / row_h).floor() as u16;
            session.pty.resize(dyn_rows, dyn_cols);

            egui::ScrollArea::vertical()
                .id_salt(("term_scroll", session.id))
                .max_height(avail.y.max(40.0))
                .stick_to_bottom(!session.pty.search_open)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let job = session.pty.build_layout_job(font_size, has_focus);
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let min_w = ui.available_width().max(galley.size().x).max(80.0);
                    let min_h = (avail.y - 4.0).max(galley.size().y).max(row_h);

                    let (_, rect) = ui.allocate_space(egui::vec2(min_w, min_h));
                    let resp = ui.interact(rect, term_id, egui::Sense::click_and_drag());
                    ui.painter().galley(rect.min, galley, TEXT_BRIGHT);

                    if let Some(target_row) = session.pty.pending_scroll_row.take() {
                        let y = rect.min.y + (target_row as f32) * row_h;
                        let target_rect =
                            egui::Rect::from_min_size(egui::pos2(rect.min.x, y), egui::vec2(rect.width(), row_h));
                        ui.scroll_to_rect(target_rect, Some(egui::Align::Center));
                    }

                    let max_row = session.pty.line_count().saturating_sub(1);
                    let pos_to_cell = |p: egui::Pos2| -> (usize, usize) {
                        let r = (((p.y - rect.min.y).max(0.0) / row_h).floor() as usize).min(max_row);
                        let c = ((p.x - rect.min.x).max(0.0) / char_w).round() as usize;
                        (r, c)
                    };

                    let ctrl_held = ui.input(|i| i.modifiers.ctrl);
                    if ctrl_held && resp.hovered() {
                        if let Some(p) = resp.hover_pos() {
                            let (r, c) = pos_to_cell(p);
                            if session.pty.link_at(r, c).is_some() {
                                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                        }
                    }

                    if resp.double_clicked() {
                        resp.request_focus();
                        if let Some(p) = resp.interact_pointer_pos() {
                            let (r, c) = pos_to_cell(p);
                            session.pty.select_word_at(r, c);
                        }
                    } else if resp.drag_started() {
                        resp.request_focus();
                        let origin = ui
                            .input(|i| i.pointer.press_origin())
                            .or_else(|| resp.interact_pointer_pos());
                        if let Some(p) = origin {
                            let cell = pos_to_cell(p);
                            session.pty.sel_start = Some(cell);
                            session.pty.sel_end = Some(cell);
                        }
                    } else if resp.dragged() {
                        if let Some(p) = resp.interact_pointer_pos() {
                            session.pty.sel_end = Some(pos_to_cell(p));
                        }
                    } else if resp.clicked() {
                        if ctrl_held {
                            if let Some(p) = resp.interact_pointer_pos() {
                                let (r, c) = pos_to_cell(p);
                                if let Some(link) = session.pty.link_at(r, c) {
                                    *pending_link = Some(link);
                                }
                            }
                        } else {
                            resp.request_focus();
                            session.pty.clear_selection();
                        }
                    }

                    resp.context_menu(|ui| {
                        let has_sel = session.pty.has_selection();
                        if ui
                            .add_enabled(
                                has_sel,
                                egui::Button::new(strings.tr("Copy (Ctrl+C)", "Kopieren (STRG+C)")),
                            )
                            .clicked()
                        {
                            if let Some(sel) = session.pty.selected_text() {
                                ctx.copy_text(sel);
                                session.pty.clear_selection();
                            }
                            ui.close_menu();
                        }
                        if ui
                            .button(strings.tr("Paste (Ctrl+Shift+V)", "Einfügen (STRG+UMSCHALT+V)"))
                            .clicked()
                        {
                            if let Some(clip) = read_terminal_clipboard() {
                                if !clip.is_empty() {
                                    session.pty.clear_selection();
                                    session.pty.send_bytes(clip.as_bytes());
                                }
                            }
                            ui.close_menu();
                        }
                        if ui
                            .button(strings.tr("Find (Ctrl+F)", "Suchen (STRG+F)"))
                            .clicked()
                        {
                            session.pty.search_open = true;
                            ui.close_menu();
                        }
                        if ui
                            .button(strings.tr("Select All", "Alles auswählen"))
                            .clicked()
                        {
                            session.pty.select_all();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui
                            .button(strings.tr("Clear Terminal", "Terminal leeren"))
                            .clicked()
                        {
                            session.pty.clear_selection();
                            session.pty.send_bytes(b"\x0c");
                            ui.close_menu();
                        }
                        if ui
                            .button(strings.tr("Restart Shell", "Shell neu starten"))
                            .clicked()
                        {
                            session.pty.restart(workspace_root);
                            ui.close_menu();
                        }
                    });
                });
        });
}
