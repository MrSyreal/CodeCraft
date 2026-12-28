use eframe::egui::{self, Color32, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};


#[allow(unused_variables)]
pub(super) fn render_debug(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    if !m.debug.watches_loaded { m.debug.load_persisted_watches(); }
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(m.strings.tr("Run and Debug", "Ausführen Und Debuggen"))
                                .size(12.5)
                                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.menu_button("•••", |ui| {
                                if ui.button(m.strings.tr("Open/Create launch.json", "launch.json öffnen/anlegen")).clicked() {
                                    controller::run_open_or_create_launch_json(m, ctx);
                                    ui.close_menu();
                                }
                                if ui.button(m.strings.tr("Remove All Breakpoints", "Alle Haltepunkte entfernen")).clicked() {
                                    controller::debug_remove_all_breakpoints(m);
                                    ui.close_menu();
                                }
                                if !m.debug.watch_results.is_empty() {
                                    if ui.button(m.strings.tr("Refresh Watches", "Watches aktualisieren")).clicked() {
                                        let exprs: Vec<String> = m.debug.watch_results.iter().map(|(e, _)| e.clone()).collect();
                                        for expr in exprs {
                                            controller::debug_evaluate_watch(m, &expr);
                                        }
                                        ui.close_menu();
                                    }
                                    if ui.button(m.strings.tr("Clear Watches", "Watches leeren")).clicked() {
                                        m.debug.watch_results.clear();
                                        m.debug.save_persisted_watches();
                                        ui.close_menu();
                                    }
                                }
                            }).response.on_hover_text(m.strings.tr("More Actions", "Weitere Aktionen"));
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
                                RichText::new(m.strings.t("sidebar.debug.create_launch_json"))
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
                                .unwrap_or_else(|| m.strings.t("common.file").into());
                            ui.label(
                                RichText::new(format!("{} {}", m.strings.t("sidebar.debug.active_file"), fname))
                                    .size(11.5)
                                    .color(crate::ui::theme::current(ui.ctx()).accent),
                            );
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let start_lbl = if m.dap.is_running() { m.strings.t("sidebar.debug.continue") } else { m.strings.t("sidebar.debug.start") };
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(start_lbl).color(Color32::WHITE))
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                controller::run_start_debugging(m);
                            }
                            if ui.small_button("⏭ F10").on_hover_text("Step Over").clicked() {
                                controller::debug_step_over(m);
                            }
                            if ui.small_button("⤵ F11").on_hover_text("Step Into").clicked() {
                                controller::debug_step_into(m);
                            }
                            if ui.small_button("⤴").on_hover_text("Step Out (Shift+F11)").clicked() {
                                controller::debug_step_out(m);
                            }
                            if ui.small_button("■").on_hover_text(m.strings.t("common.stop")).clicked() {
                                controller::debug_stop(m);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.small_button("Locals").on_hover_text(m.strings.t("sidebar.debug.print_locals")).clicked() {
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
                                    RichText::new(m.strings.tr("Variables", "Variablen")).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.variables.is_empty() {
                                        ui.label(
                                            RichText::new(m.strings.t("sidebar.debug.no_locals"))
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        let mut expand_req: Option<i64> = None;
                                        for (k, v) in &m.debug.variables {
                                            let vref = m.debug.var_refs.get(k).copied().unwrap_or(0);
                                            if vref > 0 {
                                                ui.horizontal(|ui| {
                                                    if ui.small_button("▸").on_hover_text("Unterfelder laden").clicked() {
                                                        expand_req = Some(vref);
                                                    }
                                                    ui.label(
                                                        RichText::new(format!("{} = {}", k, v))
                                                            .size(11.0)
                                                            .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                    );
                                                });
                                                if let Some(children) = m.debug.expanded_vars.get(&vref) {
                                                    for (ck, cv) in children {
                                                        ui.label(
                                                            RichText::new(format!("    {} = {}", ck, cv))
                                                                .size(10.5)
                                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                                        );
                                                    }
                                                }
                                            } else {
                                                ui.label(
                                                    RichText::new(format!("{} = {}", k, v))
                                                        .size(11.0)
                                                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                );
                                            }
                                        }
                                        if let Some(vref) = expand_req {
                                            m.dap.expand_variable(vref);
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
                                            controller::debug_evaluate_watch(m, &expr);
                                            m.debug.save_persisted_watches();
                                            m.debug.watch_expr.clear();
                                        }
                                    });
                                    let mut remove_watch: Option<usize> = None;
                                    let mut refresh_watches: Vec<String> = Vec::new();
                                    if !m.debug.watch_results.is_empty()
                                        && ui.small_button(m.strings.tr("↻ Refresh Watches", "↻ Watches aktualisieren")).clicked()
                                    {
                                        refresh_watches = m.debug.watch_results.iter().map(|(e, _)| e.clone()).collect();
                                    }
                                    for (idx, (expr, val)) in m.debug.watch_results.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("{} = {}", expr, val))
                                                    .size(11.0)
                                                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                            );
                                            if ui.small_button("×").clicked() {
                                                remove_watch = Some(idx);
                                            }
                                        });
                                    }
                                    if let Some(idx) = remove_watch {
                                        m.debug.watch_results.remove(idx);
                                        m.debug.save_persisted_watches();
                                    }
                                    for expr in refresh_watches {
                                        controller::debug_evaluate_watch(m, &expr);
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new(m.strings.tr("Call Stack", "Aufrufliste")).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.call_stack.is_empty() {
                                        ui.label(
                                            RichText::new(m.strings.tr("No active call stack.", "Kein aktiver Callstack."))
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        let mut jump_frame: Option<(std::path::PathBuf, usize)> = None;
                                        for (idx, frame) in m.debug.call_stack.iter().enumerate() {
                                            let loc = m.debug.call_stack_locations.get(idx).and_then(|l| l.clone());
                                            if let Some((fp, fln)) = loc {
                                                if ui
                                                    .selectable_label(
                                                        false,
                                                        RichText::new(frame).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                    )
                                                    .clicked()
                                                {
                                                    jump_frame = Some((fp, fln));
                                                }
                                            } else {
                                                ui.label(
                                                    RichText::new(frame).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
                                                );
                                            }
                                        }
                                        if let Some((fp, fln)) = jump_frame {
                                            controller::open_file_at_line(m, ctx, &fp, Some(fln));
                                        }
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new(m.strings.tr("Breakpoints", "Haltepunkte")).size(11.5).strong().color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if let Some((cur_file, cur_line)) = &m.debug.current_line {
                                        let cur_name = cur_file
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_else(|| m.strings.t("common.file").into());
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
                                                let btn_lbl = if exists { m.strings.t("sidebar.debug.remove_bp") } else { m.strings.t("sidebar.debug.set_bp") };
                                                if ui.small_button(btn_lbl).clicked() && line_no > 0 {
                                                    m.debug.toggle_breakpoint(file, line_no);
                                                    if m.dap.is_running() {
                                                        let empty = std::collections::BTreeSet::new();
                                                        let lines = m.debug.breakpoints.get(file).unwrap_or(&empty);
                                                        m.dap.sync_breakpoints(file, lines);
                                                    }
                                                    if m.dap.is_running() {
                                                        let empty = std::collections::BTreeSet::new();
                                                        let lines = m.debug.breakpoints.get(file).unwrap_or(&empty);
                                                        m.dap.sync_breakpoints(file, lines);
                                                    }
                                                }
                                            }
                                        });
                                        ui.data_mut(|d| d.insert_temp(line_id, line_str));
                                    }
                                    if m.debug.breakpoints.is_empty() {
                                        ui.label(
                                            RichText::new(m.strings.t("sidebar.debug.no_breakpoints"))
                                                .size(11.0)
                                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                        );
                                    } else {
                                        let mut jump_bp: Option<(std::path::PathBuf, usize)> = None;
                                        for (bp_file, lines) in &m.debug.breakpoints {
                                            let bp_name = bp_file
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| m.strings.t("common.file").into());
                                            for ln in lines {
                                                if ui
                                                    .selectable_label(
                                                        false,
                                                        RichText::new(format!("● {}:{}", bp_name, ln))
                                                            .size(11.0)
                                                            .color(Color32::from_rgb(229, 83, 75)),
                                                    )
                                                    .clicked()
                                                {
                                                    jump_bp = Some((bp_file.clone(), *ln));
                                                }
                                            }
                                        }
                                        if let Some((jp, jln)) = jump_bp {
                                            controller::open_file_at_line(m, ctx, &jp, Some(jln));
                                        }
                                    }
                                });
                            });
                    }
                
}
