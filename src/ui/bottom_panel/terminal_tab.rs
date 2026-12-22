use eframe::egui::{self};
use crate::model::CodeCraftModel;

use super::terminal_pane::render_terminal_pane;


pub(super) fn render_terminal_tab(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    let _ = ctx;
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
