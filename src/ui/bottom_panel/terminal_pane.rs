use eframe::egui::{self, Color32, RichText};

use super::widgets::*;

pub(super) fn render_terminal_pane(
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
        crate::ui::theme::current(ui.ctx()).border
    };

    egui::Frame::none()
        .fill(crate::ui::theme::current(ui.ctx()).bg_editor)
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
                    ui.label(RichText::new(count_txt).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
            let font_size = crate::ui::settings::terminal_font_size(ui.ctx());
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
                    let pal = crate::ui::theme::current(ui.ctx());
                    let job = session.pty.build_layout_job(font_size, has_focus, pal.text_bright, pal.bg_editor);
                    let galley = ui.fonts(|f| f.layout_job(job));
                    let min_w = ui.available_width().max(galley.size().x).max(80.0);
                    let min_h = (avail.y - 4.0).max(galley.size().y).max(row_h);

                    let (_, rect) = ui.allocate_space(egui::vec2(min_w, min_h));
                    let resp = ui.interact(rect, term_id, egui::Sense::click_and_drag());
                    ui.painter().galley(rect.min, galley, crate::ui::theme::current(ui.ctx()).text_bright);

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
