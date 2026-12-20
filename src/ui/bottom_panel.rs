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
                        if !m.pty.running {
                            m.pty.start(m.workspace_root.as_deref());
                        }
                        if m.pty.poll() {
                            ctx.request_repaint();
                        } else if m.pty.running {
                            ctx.request_repaint_after(std::time::Duration::from_millis(50));
                        }

                        let term_id = ui.make_persistent_id("interactive_pty_terminal");
                        let has_focus = ui.memory(|mem| mem.has_focus(term_id));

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
                                            m.pty.clear_selection();
                                            m.pty.send_bytes(text.as_bytes());
                                        }
                                    }
                                    egui::Event::Paste(text) => {
                                        if !text.is_empty() {
                                            m.pty.clear_selection();
                                            m.pty.send_bytes(text.as_bytes());
                                        }
                                    }
                                    egui::Event::Copy => {
                                        if !handled_ctrl_c {
                                            handled_ctrl_c = true;
                                            if let Some(sel) = m.pty.selected_text() {
                                                ctx.copy_text(sel);
                                                m.pty.clear_selection();
                                                m.status_message = m.strings.tr("Terminal selection copied.", "Terminal-Auswahl kopiert.").to_string();
                                            } else {
                                                m.pty.send_bytes(b"\x03");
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
                                                egui::Key::C => {
                                                    if !handled_ctrl_c {
                                                        handled_ctrl_c = true;
                                                        if let Some(sel) = m.pty.selected_text() {
                                                            ctx.copy_text(sel);
                                                            m.pty.clear_selection();
                                                            m.status_message = m.strings.tr("Terminal selection copied.", "Terminal-Auswahl kopiert.").to_string();
                                                        } else if !modifiers.shift {
                                                            m.pty.send_bytes(b"\x03");
                                                        }
                                                    }
                                                }
                                                egui::Key::A if modifiers.shift => {
                                                    m.pty.select_all();
                                                }
                                                egui::Key::D => m.pty.send_bytes(b"\x04"),
                                                egui::Key::Z => m.pty.send_bytes(b"\x1a"),
                                                egui::Key::L => {
                                                    m.pty.clear_selection();
                                                    m.pty.send_bytes(b"\x0c");
                                                }
                                                egui::Key::A => m.pty.send_bytes(b"\x01"),
                                                egui::Key::E => m.pty.send_bytes(b"\x05"),
                                                egui::Key::U => m.pty.send_bytes(b"\x15"),
                                                egui::Key::K => m.pty.send_bytes(b"\x0b"),
                                                egui::Key::W => m.pty.send_bytes(b"\x17"),
                                                egui::Key::R => m.pty.send_bytes(b"\x12"),
                                                _ => {}
                                            }
                                        } else {
                                            match key {
                                                egui::Key::Enter => {
                                                    m.pty.clear_selection();
                                                    m.pty.send_bytes(b"\r");
                                                }
                                                egui::Key::Backspace => {
                                                    m.pty.clear_selection();
                                                    m.pty.send_bytes(b"\x7f");
                                                }
                                                egui::Key::Tab => m.pty.send_bytes(b"\t"),
                                                egui::Key::Escape => {
                                                    if m.pty.has_selection() {
                                                        m.pty.clear_selection();
                                                    } else {
                                                        m.pty.send_bytes(b"\x1b");
                                                    }
                                                }
                                                egui::Key::ArrowUp => m.pty.send_bytes(b"\x1b[A"),
                                                egui::Key::ArrowDown => m.pty.send_bytes(b"\x1b[B"),
                                                egui::Key::ArrowRight => m.pty.send_bytes(b"\x1b[C"),
                                                egui::Key::ArrowLeft => m.pty.send_bytes(b"\x1b[D"),
                                                egui::Key::Home => m.pty.send_bytes(b"\x1b[H"),
                                                egui::Key::End => m.pty.send_bytes(b"\x1b[F"),
                                                egui::Key::Delete => m.pty.send_bytes(b"\x1b[3~"),
                                                egui::Key::PageUp => m.pty.send_bytes(b"\x1b[5~"),
                                                egui::Key::PageDown => m.pty.send_bytes(b"\x1b[6~"),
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
                            .stroke(egui::Stroke::new(1.0_f32, border_col))
                            .rounding(egui::Rounding::same(3.0))
                            .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                            .show(ui, |ui| {
                                let avail = ui.available_size();
                                let font_size = 12.5_f32;
                                let font_id = egui::FontId::monospace(font_size);
                                let char_w = ui.fonts(|f| f.glyph_width(&font_id, 'M')).max(1.0);
                                let row_h = ui.fonts(|f| f.row_height(&font_id)).max(1.0);

                                egui::ScrollArea::vertical()
                                    .id_salt("term_scroll")
                                    .max_height(avail.y.max(40.0))
                                    .stick_to_bottom(true)
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        let job = m.pty.build_layout_job(font_size, has_focus);
                                        let galley = ui.fonts(|f| f.layout_job(job));
                                        let min_w = ui.available_width().max(galley.size().x).max(100.0);
                                        let min_h = (avail.y - 4.0).max(galley.size().y).max(row_h);

                                        let (rect, resp) = ui.allocate_exact_size(
                                            egui::vec2(min_w, min_h),
                                            egui::Sense::click_and_drag(),
                                        );
                                        ui.painter().galley(rect.min, galley, TEXT_BRIGHT);

                                        let max_row = m.pty.line_count().saturating_sub(1);
                                        let pos_to_cell = |p: egui::Pos2| -> (usize, usize) {
                                            let r = (((p.y - rect.min.y).max(0.0) / row_h).floor() as usize).min(max_row);
                                            let c = ((p.x - rect.min.x).max(0.0) / char_w).round() as usize;
                                            (r, c)
                                        };

                                        if resp.double_clicked() {
                                            ui.memory_mut(|mem| mem.request_focus(term_id));
                                            if let Some(p) = resp.interact_pointer_pos() {
                                                let (r, c) = pos_to_cell(p);
                                                m.pty.select_word_at(r, c);
                                            }
                                        } else if resp.drag_started() {
                                            ui.memory_mut(|mem| mem.request_focus(term_id));
                                            let origin = ui.input(|i| i.pointer.press_origin())
                                                .or_else(|| resp.interact_pointer_pos());
                                            if let Some(p) = origin {
                                                let cell = pos_to_cell(p);
                                                m.pty.sel_start = Some(cell);
                                                m.pty.sel_end = Some(cell);
                                            }
                                        } else if resp.dragged() {
                                            if let Some(p) = resp.interact_pointer_pos() {
                                                m.pty.sel_end = Some(pos_to_cell(p));
                                            }
                                        } else if resp.clicked() {
                                            ui.memory_mut(|mem| mem.request_focus(term_id));
                                            m.pty.clear_selection();
                                        }

                                        resp.context_menu(|ui| {
                                            let has_sel = m.pty.has_selection();
                                            if ui.add_enabled(has_sel, egui::Button::new(m.strings.tr("Copy (Ctrl+C)", "Kopieren (STRG+C)"))).clicked() {
                                                if let Some(sel) = m.pty.selected_text() {
                                                    ctx.copy_text(sel);
                                                    m.pty.clear_selection();
                                                }
                                                ui.close_menu();
                                            }
                                            if ui.button(m.strings.tr("Select All", "Alles auswählen")).clicked() {
                                                m.pty.select_all();
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button(m.strings.tr("Clear Terminal", "Terminal leeren")).clicked() {
                                                m.pty.clear_selection();
                                                m.pty.send_bytes(b"\x0c");
                                                ui.close_menu();
                                            }
                                        });
                                    });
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
