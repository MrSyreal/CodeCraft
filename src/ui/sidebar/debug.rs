use eframe::egui::{self, Color32, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};


#[allow(unused_variables)]
pub(super) fn render_debug(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(m.strings.tr("Run and Debug", "Ausführen Und Debuggen"))
                                .size(12.5)
                                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.small_button("•••").on_hover_text("Weitere Aktionen");
                        });
                    });
                    ui.separator();

                    let active_file = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());

                    if active_file.is_none() && !m.debug.active {
                        // Start-Ansicht exakt wie in der Referenzansicht
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.link(m.strings.tr("Open a file", "Öffnen Sie eine Datei")).clicked() {
                                controller::execute_command(m, Command::OpenFile { path: String::new() }, ctx);
                            }
                            ui.label(
                                RichText::new(m.strings.tr(" to debug or run.", ", die gedebuggt oder ausgeführt werden kann."))
                                    .size(12.0)
                                    .color(crate::ui::theme::current(ui.ctx()).text_bright),
                            );
                        });
                        ui.add_space(12.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::new(
                                    RichText::new(m.strings.tr("Run and Debug", "Ausführen und debuggen")).color(Color32::WHITE),
                                )
                                .fill(crate::ui::theme::current(ui.ctx()).accent),
                            )
                            .clicked()
                        {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            if let Some(ws) = m.workspace_root.clone() {
                                    m.active_pty_mut().start(Some(ws.as_path()));
                                m.active_pty_mut().send_line("cargo run");
                            } else {
                                m.status_message = m.strings.tr("Please open a file or folder first.", "Bitte zuerst eine Datei oder einen Ordner öffnen.").into();
                            }
                        }
                        ui.add_space(14.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(m.strings.tr("To customize Run and Debug, open", "Öffnen Sie zum Anpassen von „Ausführen und debuggen“"))
                                    .size(11.5)
                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            );
                            if ui.link(m.strings.tr("a folder", "einen Ordner")).clicked() {
                                controller::execute_command(m, Command::OpenFolder, ctx);
                            }
                            ui.label(
                                RichText::new(", und erstellen Sie eine launch.json-Datei.")
                                    .size(11.5)
                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            );
                        });
                    } else {
                        // Aktive Run-&-Debug-Ansicht
                        if let Some(file) = &active_file {
                            let fname = file
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Datei".into());
                            ui.label(
                                RichText::new(format!("Aktive Datei: {}", fname))
                                    .size(11.5)
                                    .color(crate::ui::theme::current(ui.ctx()).accent),
                            );
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("▶ Start (F5)").color(Color32::WHITE))
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                m.show_bottom_panel = true;
                                m.bottom_tab = BottomTab::Terminal;
                                let cmd = active_file
                                    .as_deref()
                                    .and_then(crate::debug::DebugState::run_command_for_file)
                                    .unwrap_or_else(|| "cargo run".to_string());
                                m.active_pty_mut().send_line(&cmd);
                            }
                            if ui.small_button("⏭ F10").on_hover_text("Step Over").clicked() {
                                m.active_pty_mut().send_line("n");
                            }
                            if ui.small_button("⤵ F11").on_hover_text("Step Into").clicked() {
                                m.active_pty_mut().send_line("s");
                            }
                            if ui.small_button("■").on_hover_text("Stoppen").clicked() {
                                m.debug.active = false;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.small_button("Locals").on_hover_text("Lokale Variablen ausgeben").clicked() {
                                { let c = m.debug.cmd_inspect_locals().to_string(); m.active_pty_mut().send_line(&c); }
                            }
                            if ui.small_button("Backtrace").on_hover_text("Call-Stack ausgeben").clicked() {
                                { let c = m.debug.cmd_backtrace().to_string(); m.active_pty_mut().send_line(&c); }
                            }
                        });
                        ui.add_space(6.0);
                        ui.separator();

                        egui::ScrollArea::vertical()
                            .id_salt("debug_sidebar_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::CollapsingHeader::new(
                                    RichText::new("Variablen").size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.variables.is_empty() {
                                        ui.label(
                                            RichText::new("Keine lokalen Variablen aktiv.")
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        for (k, v) in &m.debug.variables {
                                            ui.label(
                                                RichText::new(format!("{} = {}", k, v))
                                                    .size(11.0)
                                                    .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                            );
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Watch").size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let resp = ui.add_sized(
                                            [(ui.available_width() - 32.0).max(80.0), 20.0],
                                            egui::TextEdit::singleline(&mut m.debug.watch_expr)
                                                .hint_text("Ausdruck beobachten…"),
                                        );
                                        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if (ui.small_button("+").clicked() || enter)
                                            && !m.debug.watch_expr.trim().is_empty()
                                        {
                                            let expr = m.debug.watch_expr.trim().to_string();
                                            m.debug.watch_results.push((expr.clone(), "(ausstehend)".into()));
                                            m.active_pty_mut().send_line(&format!("p {}", expr));
                                            m.debug.watch_expr.clear();
                                        }
                                    });
                                    for (expr, val) in &m.debug.watch_results {
                                        ui.label(
                                            RichText::new(format!("{} = {}", expr, val))
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Aufrufliste").size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.call_stack.is_empty() {
                                        ui.label(
                                            RichText::new("Kein aktiver Callstack.")
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        for frame in &m.debug.call_stack {
                                            ui.label(
                                                RichText::new(frame).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                            );
                                        }
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Haltepunkte").size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if let Some((cur_file, cur_line)) = &m.debug.current_line {
                                        let cur_name = cur_file
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| "Datei".into());
                                        ui.label(
                                            RichText::new(format!("→ Aktiv: {}:{}", cur_name, cur_line))
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).accent),
                                        );
                                    }
                                    if let Some(file) = &active_file {
                                        let line_id = ui.id().with("bp_line_input");
                                        let mut line_str = ui.data_mut(|d| {
                                            d.get_temp::<String>(line_id).unwrap_or_else(|| "1".into())
                                        });
                                        ui.horizontal(|ui| {
                                            ui.add_sized(
                                                [56.0, 20.0],
                                                egui::TextEdit::singleline(&mut line_str).hint_text("Zeile"),
                                            );
                                            if let Ok(line_no) = line_str.trim().parse::<usize>() {
                                                let exists = m.debug.has_breakpoint(file, line_no);
                                                let btn_lbl = if exists { "− Entfernen" } else { "+ Setzen" };
                                                if ui.small_button(btn_lbl).clicked() && line_no > 0 {
                                                    m.debug.toggle_breakpoint(file, line_no);
                                                }
                                            }
                                        });
                                        ui.data_mut(|d| d.insert_temp(line_id, line_str));
                                    }
                                    if m.debug.breakpoints.is_empty() {
                                        ui.label(
                                            RichText::new("Keine Haltepunkte gesetzt.")
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        for (bp_file, lines) in &m.debug.breakpoints {
                                            let bp_name = bp_file
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| "Datei".into());
                                            for ln in lines {
                                                ui.label(
                                                    RichText::new(format!("● {}:{}", bp_name, ln))
                                                        .size(11.0)
                                                        .color(Color32::from_rgb(229, 83, 75)),
                                                );
                                            }
                                        }
                                    }
                                });
                            });
                    }
                
}
