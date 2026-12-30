use eframe::egui::{self, Color32, RichText};
use crate::controller;
use crate::model::CodeCraftModel;

#[allow(unused_variables)]
pub(super) fn render_testing(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    if ui.button(format!("🧪 {}", m.strings.t("qa_win.open_btn"))).clicked() {
        m.show_workspace_qa = true;
    }
    ui.set_max_width(ui.available_width());
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(m.strings.tr("Testing", "Testen"))
                .size(12.5)
                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("↻").on_hover_text("Tests im Workspace neu erkennen").clicked() {
                let ws = m.workspace_root.clone();
                m.testing.discover(ws.as_deref());
            }
            if ui
                .small_button(m.strings.tr("▶ All", "▶ Alle"))
                .on_hover_text(m.strings.tr(
                    "Run all detected tests in terminal",
                    "Alle erkannten Tests im Terminal ausführen",
                ))
                .clicked()
            {
                if m.testing.items.is_empty() {
                    let ws = m.workspace_root.clone();
                    m.testing.discover(ws.as_deref());
                }
                if let Some(cmd) = m.testing.run_all_command() {
                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                    m.show_bottom_panel = true;
                    controller::run_terminal_command(m, &cmd);
                }
            }
        });
    });
    ui.separator();

    ui.checkbox(
        &mut m.testing.run_on_save,
        RichText::new(m.strings.tr("Run tests on save", "Tests bei Save ausführen")).size(11.0),
    );
    ui.add(
        egui::TextEdit::singleline(&mut m.testing.filter)
            .desired_width(ui.available_width())
            .hint_text(m.strings.tr("Filter tests...", "Tests filtern...")),
    );
    ui.add_space(4.0);

    if ui.selectable_label(false, m.strings.tr("▶ Run Local Tests", "▶ Lokale Tests ausführen")).clicked() {
        let ws = m.workspace_root.clone();
        m.testing.discover(ws.as_deref());
        if let Some(cmd) = m.testing.run_all_command() {
            m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
            m.show_bottom_panel = true;
            controller::run_terminal_command(m, &cmd);
        }
    }
    if ui.selectable_label(false, m.strings.tr("📊 Analyze Terminal Output", "📊 Terminal-Ausgabe auswerten")).clicked() {
        let joined = m.terminal_lines.join("\n");
        let (p, f) = m.testing.apply_cargo_output(&joined);
        m.status_message = format!("Test-Analyse: {} bestanden, {} fehlgeschlagen", p, f);
    }

    ui.add_space(4.0);
    if m.testing.items.is_empty() {
        ui.label(
            RichText::new(m.strings.tr(
                "No tests loaded. Click ↻ or open a project.",
                "Keine Tests geladen. Klicke auf ↻ oder öffne ein Projekt.",
            ))
            .size(11.0)
            .color(crate::ui::theme::current(ui.ctx()).text_muted),
        );
        return;
    }

    if !m.testing.last_summary.is_empty() {
        ui.label(
            RichText::new(&m.testing.last_summary)
                .size(10.5)
                .color(crate::ui::theme::current(ui.ctx()).accent),
        );
        ui.add_space(2.0);
    }

    let groups = m.testing.grouped_indices();
    let mut run_cmd: Option<String> = None;
    let mut jump_fail: Option<(String, usize)> = None;

    egui::ScrollArea::vertical()
        .id_salt("testing_tree_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (group, indices) in groups {
                let group_cmd = m.testing.module_run_command(&group);
                egui::CollapsingHeader::new(
                    RichText::new(format!("{} ({})", group, indices.len()))
                        .size(11.0)
                        .strong()
                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                )
                .default_open(true)
                .show(ui, |ui| {
                    if let Some(gcmd) = &group_cmd {
                        if group != "Suite"
                            && ui
                                .small_button(m.strings.tr("▶ Run module", "▶ Modul starten"))
                                .on_hover_text(gcmd)
                                .clicked()
                        {
                            run_cmd = Some(gcmd.clone());
                        }
                    }
                    for idx in indices {
                        let item = &mut m.testing.items[idx];
                        let (icon, color) = match item.status {
                            crate::testing::TestStatus::Passed => ("✔", Color32::from_rgb(115, 201, 145)),
                            crate::testing::TestStatus::Failed => ("✖", Color32::from_rgb(244, 135, 113)),
                            crate::testing::TestStatus::Unknown => ("○", crate::ui::theme::current(ui.ctx()).text_bright),
                        };
                        let short_name = item.name.rsplit("::").next().unwrap_or(&item.name);
                        let resp = ui
                            .selectable_label(false, RichText::new(format!("{} {}", icon, short_name)).size(11.0).color(color))
                            .on_hover_text(format!("{}: {}", m.strings.tr("Command", "Befehl"), item.command));
                        if resp.clicked() {
                            run_cmd = Some(item.command.clone());
                        }
                        if let Some((f, ln)) = item.failure_location.clone() {
                            let short_f = std::path::Path::new(&f)
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or(&f);
                            if ui
                                .small_button(RichText::new(format!("↗ {}:{}", short_f, ln)).size(10.0).color(Color32::from_rgb(244, 135, 113)))
                                .on_hover_text(m.strings.tr("Jump to failed assertion", "Zur fehlgeschlagenen Assertion springen"))
                                .clicked()
                            {
                                jump_fail = Some((f, ln));
                            }
                        }
                        resp.context_menu(|ui| {
                            if ui.button(m.strings.mark_passed()).clicked() {
                                item.status = crate::testing::TestStatus::Passed;
                                ui.close_menu();
                            }
                            if ui.button(m.strings.mark_failed()).clicked() {
                                item.status = crate::testing::TestStatus::Failed;
                                ui.close_menu();
                            }
                            if ui.button(m.strings.reset()).clicked() {
                                item.status = crate::testing::TestStatus::Unknown;
                                ui.close_menu();
                            }
                        });
                    }
                });
            }
        });

    if let Some(cmd) = run_cmd {
        m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
        m.show_bottom_panel = true;
        controller::run_terminal_command(m, &cmd);
    }
    if let Some((file, ln)) = jump_fail {
        let p = std::path::PathBuf::from(&file);
        let target = if p.is_absolute() {
            p
        } else if let Some(ws) = &m.workspace_root {
            ws.join(p)
        } else {
            p
        };
        controller::open_file_at_line(m, ctx, &target, Some(ln));
    }
}
