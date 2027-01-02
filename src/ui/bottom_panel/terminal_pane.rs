use std::path::Path;
use eframe::egui::{self, Color32, RichText};

use super::widgets::*;

struct TermInputCtx<'a> {
    ctx: &'a egui::Context,
    session: &'a mut crate::model::TerminalSession,
    workspace_root: Option<&'a Path>,
    strings: &'a crate::i18n::Strings,
    status_message: &'a mut String,
    handled_ctrl_c: bool,
    focus_search: bool,
}

#[derive(Clone, Copy)]
struct TermGrid {
    rect: egui::Rect,
    char_w: f32,
    row_h: f32,
    max_row: usize,
}

impl TermGrid {
    fn pos_to_cell(self, p: egui::Pos2) -> (usize, usize) {
        let r = (((p.y - self.rect.min.y).max(0.0) / self.row_h).floor() as usize).min(self.max_row);
        let c = ((p.x - self.rect.min.x).max(0.0) / self.char_w).round() as usize;
        (r, c)
    }
}

pub(super) fn render_terminal_pane(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut crate::model::TerminalSession,
    workspace_root: Option<&Path>,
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
        let mut ic = TermInputCtx {
            ctx,
            session,
            workspace_root,
            strings,
            status_message,
            handled_ctrl_c: false,
            focus_search: false,
        };
        handle_terminal_input(ui, term_id, &mut ic);
        focus_search = ic.focus_search;
    }

    let theme = crate::ui::theme::current(ui.ctx());
    let border_col = if has_focus { Color32::from_rgb(0, 122, 204) } else { theme.border };

    egui::Frame::none()
        .fill(theme.bg_editor)
        .stroke(egui::Stroke::new(1.0_f32, border_col))
        .rounding(egui::Rounding::ZERO)
        .inner_margin(egui::Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            if session.pty.search_open {
                render_search_bar(ui, session, strings, search_id, term_id, focus_search);
                ui.add_space(3.0);
            }
            render_terminal_viewport(
                ui,
                ctx,
                session,
                workspace_root,
                strings,
                (term_id, has_focus),
                pending_link,
            );
        });
}

fn handle_terminal_input(ui: &mut egui::Ui, term_id: egui::Id, ic: &mut TermInputCtx<'_>) {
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
    for ev in events {
        match ev {
            egui::Event::Text(text) if !text.is_empty() => {
                ic.session.pty.clear_selection();
                ic.session.pty.send_text_input(&text);
            }
            egui::Event::Paste(text) if !text.is_empty() => {
                ic.session.pty.clear_selection();
                ic.session.pty.send_bytes(text.as_bytes());
            }
            egui::Event::Copy => copy_selection_or_sigint(ic, true),
            egui::Event::Key { key, pressed: true, modifiers, .. } => {
                if modifiers.ctrl && !modifiers.alt {
                    handle_ctrl_key(ic, key, modifiers);
                } else if modifiers.ctrl && modifiers.alt && key == egui::Key::R {
                    ic.session.pty.send_bytes(b"\x12");
                } else if modifiers.alt && !modifiers.ctrl && key == egui::Key::Z {
                    ic.session.pty.word_wrap = !ic.session.pty.word_wrap;
                } else {
                    handle_plain_key(ic.session, ic.workspace_root, key);
                }
            }
            _ => {}
        }
    }
}

fn copy_selection_or_sigint(ic: &mut TermInputCtx<'_>, send_sigint_if_empty: bool) {
    if ic.handled_ctrl_c {
        return;
    }
    ic.handled_ctrl_c = true;
    if let Some(sel) = ic.session.pty.selected_text() {
        ic.ctx.copy_text(sel);
        ic.session.pty.clear_selection();
        *ic.status_message = ic.strings.t("tr.terminal_selection_copied_6beb48").to_string();
    } else if send_sigint_if_empty {
        ic.session.pty.send_bytes(b"\x03");
    }
}

fn handle_ctrl_key(ic: &mut TermInputCtx<'_>, key: egui::Key, modifiers: egui::Modifiers) {
    match key {
        egui::Key::F => {
            ic.session.pty.search_open = true;
            ic.focus_search = true;
        }
        egui::Key::C => copy_selection_or_sigint(ic, !modifiers.shift),
        egui::Key::A if modifiers.shift => ic.session.pty.select_all(),
        egui::Key::V if modifiers.shift => {
            if let Some(clip) = read_terminal_clipboard() {
                if !clip.is_empty() {
                    ic.session.pty.clear_selection();
                    ic.session.pty.send_bytes(clip.as_bytes());
                }
            }
        }
        egui::Key::D => ic.session.pty.send_bytes(b"\x04"),
        egui::Key::Z => ic.session.pty.send_bytes(b"\x1a"),
        egui::Key::L => {
            ic.session.pty.clear_selection();
            ic.session.pty.send_bytes(b"\x0c");
        }
        egui::Key::A => ic.session.pty.send_bytes(b"\x01"),
        egui::Key::E => ic.session.pty.send_bytes(b"\x05"),
        egui::Key::U => ic.session.pty.send_bytes(b"\x15"),
        egui::Key::K => ic.session.pty.send_bytes(b"\x0b"),
        egui::Key::W => ic.session.pty.send_bytes(b"\x17"),
        egui::Key::R => ic.session.pty.send_bytes(b"\x12"),
        egui::Key::ArrowUp => ic.session.pty.scroll_to_prev_prompt(),
        egui::Key::ArrowDown => ic.session.pty.scroll_to_next_prompt(),
        egui::Key::G => {
            if let Some(ws) = ic.workspace_root {
                let esc = ws.display().to_string().replace('"', "\\\"");
                ic.session.pty.send_line(&format!("cd \"{}\"", esc));
            }
        }
        _ => {}
    }
}

fn handle_plain_key(
    session: &mut crate::model::TerminalSession,
    workspace_root: Option<&Path>,
    key: egui::Key,
) {
    match key {
        egui::Key::Enter => {
            if session.pty.exited {
                session.pty.restart(workspace_root);
            } else {
                session.pty.clear_selection();
                session.pty.send_enter();
            }
        }
        egui::Key::Backspace => {
            session.pty.clear_selection();
            session.pty.send_backspace();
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

fn render_search_bar(
    ui: &mut egui::Ui,
    session: &mut crate::model::TerminalSession,
    strings: &crate::i18n::Strings,
    search_id: egui::Id,
    term_id: egui::Id,
    focus_search: bool,
) {
    ui.horizontal(|ui| {
        let s_resp = ui.add(
            egui::TextEdit::singleline(&mut session.pty.search_query)
                .id(search_id)
                .desired_width(180.0)
                .hint_text(strings.t("tr.find_in_terminal_29926c")),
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
                if shift { session.pty.search_prev(); } else { session.pty.search_next(); }
            } else if esc {
                session.pty.search_open = false;
                ui.memory_mut(|mem| mem.request_focus(term_id));
            }
        }

        let count_txt = if session.pty.search_matches.is_empty() {
            "0/0".to_string()
        } else {
            format!("{}/{}", session.pty.search_idx + 1, session.pty.search_matches.len())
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
}

fn render_terminal_viewport(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    session: &mut crate::model::TerminalSession,
    workspace_root: Option<&Path>,
    strings: &crate::i18n::Strings,
    (term_id, has_focus): (egui::Id, bool),
    pending_link: &mut Option<crate::terminal::TerminalLink>,
) {
    let avail = ui.available_size();
    let font_size = crate::ui::settings::terminal_font_size(ui.ctx());
    let font_id = egui::FontId::monospace(font_size);
    let char_w = ui.fonts(|f| f.glyph_width(&font_id, 'M')).max(1.0);
    let row_h = ui.fonts(|f| f.row_height(&font_id)).max(1.0);
    let dyn_cols = ((avail.x - 24.0).max(120.0) / char_w).floor() as u16;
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
            ui.painter().galley(rect.min, galley, pal.text_bright);

            if let Some(target_row) = session.pty.pending_scroll_row.take() {
                let y = rect.min.y + (target_row as f32) * row_h;
                let target_rect =
                    egui::Rect::from_min_size(egui::pos2(rect.min.x, y), egui::vec2(rect.width(), row_h));
                ui.scroll_to_rect(target_rect, Some(egui::Align::Center));
            }

            let grid = TermGrid {
                rect,
                char_w,
                row_h,
                max_row: session.pty.line_count().saturating_sub(1),
            };
            handle_pointer_interactions(ui, ctx, &resp, session, grid, pending_link);
            render_context_menu(&resp, ctx, session, workspace_root, strings);
        });
}

fn handle_pointer_interactions(
    ui: &egui::Ui,
    ctx: &egui::Context,
    resp: &egui::Response,
    session: &mut crate::model::TerminalSession,
    grid: TermGrid,
    pending_link: &mut Option<crate::terminal::TerminalLink>,
) {
    let ctrl_held = ui.input(|i| i.modifiers.ctrl);
    if ctrl_held && resp.hovered() {
        if let Some(p) = resp.hover_pos() {
            let (r, c) = grid.pos_to_cell(p);
            if session.pty.link_at(r, c).is_some() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
    }

    if resp.double_clicked() {
        resp.request_focus();
        if let Some(p) = resp.interact_pointer_pos() {
            let (r, c) = grid.pos_to_cell(p);
            session.pty.select_word_at(r, c);
        }
    } else if resp.drag_started() {
        resp.request_focus();
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .or_else(|| resp.interact_pointer_pos());
        if let Some(p) = origin {
            let cell = grid.pos_to_cell(p);
            session.pty.sel_start = Some(cell);
            session.pty.sel_end = Some(cell);
        }
    } else if resp.dragged() {
        if let Some(p) = resp.interact_pointer_pos() {
            session.pty.sel_end = Some(grid.pos_to_cell(p));
        }
    } else if resp.clicked() {
        if ctrl_held {
            if let Some(p) = resp.interact_pointer_pos() {
                let (r, c) = grid.pos_to_cell(p);
                if let Some(link) = session.pty.link_at(r, c) {
                    *pending_link = Some(link);
                }
            }
        } else {
            resp.request_focus();
            session.pty.clear_selection();
        }
    }
}

fn render_context_menu(
    resp: &egui::Response,
    ctx: &egui::Context,
    session: &mut crate::model::TerminalSession,
    workspace_root: Option<&Path>,
    strings: &crate::i18n::Strings,
) {
    resp.context_menu(|ui| {
        let has_sel = session.pty.has_selection();
        if ui
            .add_enabled(has_sel, egui::Button::new(strings.t("tr.copy_ctrl_c_019592")))
            .clicked()
        {
            if let Some(sel) = session.pty.selected_text() {
                ctx.copy_text(sel);
                session.pty.clear_selection();
            }
            ui.close_menu();
        }
        if ui.button(strings.t("tr.paste_ctrl_shift_v_734471")).clicked() {
            if let Some(clip) = read_terminal_clipboard() {
                if !clip.is_empty() {
                    session.pty.clear_selection();
                    session.pty.send_bytes(clip.as_bytes());
                }
            }
            ui.close_menu();
        }
        if ui.button(strings.t("tr.find_ctrl_f_492c53")).clicked() {
            session.pty.search_open = true;
            ui.close_menu();
        }
        if ui.button(strings.t("tr.select_all_45e96c")).clicked() {
            session.pty.select_all();
            ui.close_menu();
        }
        ui.separator();
        if ui.button(strings.t("tr.clear_terminal_5ab22f")).clicked() {
            session.pty.clear_selection();
            session.pty.send_bytes(b"\x0c");
            ui.close_menu();
        }
        if ui.button(strings.t("tr.restart_shell_fabb59")).clicked() {
            session.pty.restart(workspace_root);
            ui.close_menu();
        }
    });
}
