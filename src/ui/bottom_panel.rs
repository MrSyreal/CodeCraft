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
                        if ui.small_button("×").clicked() {
                            m.show_bottom_panel = false;
                        }
                    });
                });
                ui.separator();
                match m.bottom_tab {
                    BottomTab::Terminal => {
                        let list_h = (ui.available_height() - 28.0).max(20.0);
                        egui::ScrollArea::vertical()
                            .id_salt("term_scroll")
                            .max_height(list_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if !m.pty.running {
                                    m.pty.start(m.workspace_root.as_deref());
                                }
                                ui.monospace(RichText::new(&m.pty.buffer).size(12.0).color(TEXT_BRIGHT));
                                for line in &m.terminal_lines {
                                    ui.monospace(RichText::new(line).size(11.5).color(TEXT_MUTED));
                                }
                            });
                        ui.horizontal(|ui| {
                            if ui.small_button(if m.pty.running { "Shell aktiv" } else { "Shell starten" }).clicked() {
                                m.pty.start(m.workspace_root.as_deref());
                            }
                            let r = ui.add_sized([ui.available_width(), 20.0], egui::TextEdit::singleline(&mut m.terminal_input).hint_text(m.strings.tr("Run command in real shell...", "Befehl in echter Shell ausführen...")));
                            if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                let cmd = m.terminal_input.trim().to_string();
                                if !cmd.is_empty() {
                                    m.pty.send_line(&cmd);
                                    m.terminal_input.clear();
                                }
                                r.request_focus();
                            }
                        });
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
