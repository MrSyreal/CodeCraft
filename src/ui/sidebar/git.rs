use eframe::egui::{self, Color32, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;


#[allow(unused_variables)]
pub(super) fn render_git(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Quellcodeverwaltung").size(12.5).color(crate::ui::theme::current(ui.ctx()).text_bright).strong());
                        if m.git.is_repo {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                    m.git.refresh(m.workspace_root.as_deref());
                                }
                            });
                        }
                    });
                    ui.separator();

                    match m.workspace_root.clone() {
                        // Zustand 1: Kein Ordner geöffnet (wie in der Referenzansicht)
                        None => {
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        m.strings.tr("To use Git features, you can open a folder with a Git repository or clone a repository from a URL.", "Um Git-Features zu verwenden, können Sie einen Ordner mit einem Git-Repository öffnen oder ein Repository aus einer URL klonen."),
                                    )
                                    .size(12.0)
                                    .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .wrap(),
                            );
                            ui.add_space(12.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new(m.strings.tr("Open Folder", "Ordner öffnen")).color(Color32::WHITE))
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                controller::execute_command(m, Command::OpenFolder, ctx);
                            }
                            ui.add_space(6.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new(m.strings.tr("Clone Repository", "Repository klonen")).color(Color32::WHITE))
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                m.git.show_clone_dialog = true;
                            }
                        }

                        // Zustand 2: Ordner geöffnet, aber noch kein Git-Repository
                        Some(ws) if !m.git.is_repo => {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(m.strings.tr("This folder is not a Git repository yet.", "Dieser Ordner ist noch kein Git-Repository."))
                                        .size(12.0)
                                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                                )
                                .wrap(),
                            );
                            ui.add_space(10.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new("Repository initialisieren").color(Color32::WHITE))
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                )
                                .clicked()
                            {
                                m.git.init_repo(&ws);
                            }
                            ui.add_space(6.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 28.0],
                                    egui::Button::new(m.strings.tr("Clone Repository", "Repository klonen")),
                                )
                                .clicked()
                            {
                                m.git.show_clone_dialog = true;
                            }
                        }

                        // Zustand 3: Aktives Git-Repository (Staged / Unstaged / Commit / Sync)
                        Some(ws) => {
                            if !m.git.branch.is_empty() {
                                let mut switch_branch: Option<String> = None;
                                let mut create_branch: Option<String> = None;
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_id_salt("git_branch_switcher")
                                        .selected_text(
                                            RichText::new(format!("⎇ {}", m.git.branch))
                                                .size(11.5)
                                                .color(crate::ui::theme::current(ui.ctx()).accent),
                                        )
                                        .width((ui.available_width() - 36.0).max(90.0))
                                        .show_ui(ui, |ui| {
                                            for br in &m.git.branches {
                                                let active = br == &m.git.branch;
                                                if ui.selectable_label(active, br).clicked() && !active {
                                                    switch_branch = Some(br.clone());
                                                }
                                            }
                                        });
                                    ui.menu_button("+", |ui| {
                                        ui.label(RichText::new("Neuer Branch:").size(11.0));
                                        let r = ui.text_edit_singleline(&mut m.git.new_branch_name);
                                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                                        if ui.button("Erstellen").clicked() || enter {
                                            create_branch = Some(m.git.new_branch_name.clone());
                                            ui.close_menu();
                                        }
                                    })
                                    .response
                                    .on_hover_text("Neuen Branch erstellen (git checkout -b)");
                                });
                                if let Some(b) = switch_branch {
                                    m.git.checkout_branch(&ws, &b);
                                }
                                if let Some(nb) = create_branch {
                                    m.git.create_branch(&ws, &nb);
                                    m.git.new_branch_name.clear();
                                }
                            }
                            ui.add_sized(
                                [ui.available_width(), 44.0],
                                egui::TextEdit::multiline(&mut m.git.commit_msg).hint_text("Commit-Nachricht..."),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Commit").color(Color32::WHITE))
                                            .fill(crate::ui::theme::current(ui.ctx()).accent),
                                    )
                                    .clicked()
                                {
                                    m.git.commit(&ws);
                                }
                                if ui.small_button("Pull").on_hover_text(m.strings.tr("Pull changes", "Änderungen abrufen")).clicked() {
                                    m.git.pull(&ws);
                                }
                                if ui.small_button("Push").on_hover_text("Commits hochladen").clicked() {
                                    m.git.push(&ws);
                                }
                                if ui.small_button("Sync").on_hover_text("Pull & Push").clicked() {
                                    m.git.sync(&ws);
                                }
                            });
                            ui.horizontal(|ui| {
                                if ui.small_button("Stash").on_hover_text("Arbeitsverzeichnis im Stash sichern").clicked() {
                                    m.git.stash_push(&ws);
                                }
                                let pop_lbl = if m.git.stash_count > 0 {
                                    format!("Pop ({})", m.git.stash_count)
                                } else {
                                    "Pop".to_string()
                                };
                                if ui
                                    .add_enabled(m.git.stash_count > 0, egui::Button::new(pop_lbl).small())
                                    .on_hover_text("Letzten Stash wiederherstellen (git stash pop)")
                                    .clicked()
                                {
                                    m.git.stash_pop(&ws);
                                }
                            });
                            if !m.git.last_output.is_empty() {
                                ui.add(
                                    egui::Label::new(RichText::new(&m.git.last_output).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted))
                                        .wrap(),
                                );
                            }
                            ui.separator();

                            egui::ScrollArea::vertical().id_salt("git_scroll").auto_shrink([false, false]).show(ui, |ui| {
                                // Bereitgestellte Änderungen (Staged)
                                ui.label(
                                    RichText::new(format!("Bereitgestellt ({})", m.git.staged_changes.len()))
                                        .size(11.5)
                                        .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                        .strong(),
                                );
                                let staged = m.git.staged_changes.clone();
                                for ch in staged {
                                    ui.horizontal(|ui| {
                                        let st_tip = if ch.staged { "Bereitgestellt (Staged)" } else { "Nicht bereitgestellt (Unstaged)" };
                                        ui.label(RichText::new(&ch.status).color(Color32::from_rgb(115, 201, 145)).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(crate::ui::theme::current(ui.ctx()).text_bright)).truncate().sense(egui::Sense::click()))
                                            .clicked()
                                        {
                                            m.git.open_diff(&ws, &ch.path, true);
                                        }
                                        if ui.small_button("−").on_hover_text("Aus Staging entfernen").clicked() {
                                            m.git.unstage_file(&ws, &ch.path);
                                        }
                                    });
                                }

                                ui.add_space(8.0);

                                // Nicht bereitgestellte Änderungen (Changes)
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{} ({})", m.strings.tr("Changes", "Änderungen"), m.git.unstaged_changes.len()))
                                            .size(11.5)
                                            .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                            .strong(),
                                    );
                                    if !m.git.unstaged_changes.is_empty() && ui.small_button(m.strings.t("sidebar.git.stage_all")).clicked() {
                                        m.git.stage_all(&ws);
                                    }
                                });
                                let unstaged = m.git.unstaged_changes.clone();
                                for ch in unstaged {
                                    ui.horizontal(|ui| {
                                        let st_tip = if ch.staged { "Bereitgestellt (Staged)" } else { "Nicht bereitgestellt (Unstaged)" };
                                        ui.label(RichText::new(&ch.status).color(crate::ui::theme::current(ui.ctx()).accent).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(crate::ui::theme::current(ui.ctx()).text_bright)).truncate().sense(egui::Sense::click()))
                                            .clicked()
                                        {
                                            m.git.open_diff(&ws, &ch.path, false);
                                        }
                                        if ui.small_button("+").on_hover_text("Stagen").clicked() {
                                            m.git.stage_file(&ws, &ch.path);
                                        }
                                        if ui.small_button("↺").on_hover_text(m.strings.tr("Discard changes", "Änderung verwerfen")).clicked() {
                                            m.git.discard_file(&ws, &ch.path);
                                        }
                                    });
                                }
                            });
                            ui.add_space(6.0);
                            super::git_history::render_history_section(ui, m, &ws);
                            render_git_diff_window(ctx, m, &ws);
                        }
                    }
                
}

fn render_git_diff_window(ctx: &egui::Context, m: &mut CodeCraftModel, ws: &std::path::Path) {
    let Some(diff_view) = m.git.active_diff.clone() else {
        return;
    };
    let mut open = true;
    let mut apply_req: Option<(usize, bool)> = None;
    let mut refresh_req = false;

    let badge = if diff_view.staged { "Staged" } else { "Unstaged" };
    egui::Window::new(format!("Git Diff — {} [{}]", diff_view.file_path, badge))
        .collapsible(false)
        .default_size([820.0, 520.0])
        .open(&mut open)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mode_lbl = if m.git.unified_diff_mode {
                    m.strings.t("sidebar.git.view_unified")
                } else {
                    m.strings.t("sidebar.git.view_side_by_side")
                };
                if ui.small_button(mode_lbl).clicked() {
                    m.git.unified_diff_mode = !m.git.unified_diff_mode;
                }
                if ui.small_button("↻ Aktualisieren").clicked() {
                    refresh_req = true;
                }
                ui.label(
                    RichText::new(format!("{} Hunk(s)", diff_view.hunks.len()))
                        .size(11.0)
                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                );
            });
            ui.separator();

            if diff_view.hunks.is_empty() {
                ui.label(m.strings.t("sidebar.git.no_text_changes"));
            } else {
                egui::ScrollArea::both()
                    .id_salt("git_diff_window_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for (h_idx, hunk) in diff_view.hunks.iter().enumerate() {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&hunk.header)
                                        .monospace()
                                        .size(11.0)
                                        .color(Color32::from_rgb(125, 180, 240)),
                                );
                                let btn_lbl = if diff_view.staged {
                                    "− Hunk entstagen"
                                } else {
                                    "+ Hunk stagen"
                                };
                                if ui.small_button(btn_lbl).clicked() {
                                    apply_req = Some((h_idx, diff_view.staged));
                                }
                            });

                            if m.git.unified_diff_mode {
                                for line in &hunk.lines {
                                    let (bg, fg) = if line.starts_with('+') {
                                        (Color32::from_rgba_unmultiplied(46, 125, 92, 65), Color32::from_rgb(165, 235, 180))
                                    } else if line.starts_with('-') {
                                        (Color32::from_rgba_unmultiplied(165, 55, 55, 65), Color32::from_rgb(245, 165, 165))
                                    } else {
                                        (Color32::TRANSPARENT, crate::ui::theme::current(ui.ctx()).text_bright)
                                    };
                                    egui::Frame::none().fill(bg).show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.label(RichText::new(line).monospace().size(11.5).color(fg));
                                    });
                                }
                            } else {
                                let rows = crate::git::build_side_by_side_rows(hunk);
                                let col_w = ((ui.available_width() - 16.0) * 0.5).max(160.0);
                                for (left, right) in rows {
                                    ui.horizontal(|ui| {
                                        let (l_bg, l_fg) = match left.as_deref() {
                                            Some(s) if s.starts_with('-') => (
                                                Color32::from_rgba_unmultiplied(165, 55, 55, 65),
                                                Color32::from_rgb(245, 165, 165),
                                            ),
                                            _ => (Color32::TRANSPARENT, crate::ui::theme::current(ui.ctx()).text_bright),
                                        };
                                        egui::Frame::none().fill(l_bg).show(ui, |ui| {
                                            ui.set_width(col_w);
                                            ui.label(
                                                RichText::new(left.as_deref().unwrap_or(""))
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(l_fg),
                                            );
                                        });
                                        let (r_bg, r_fg) = match right.as_deref() {
                                            Some(s) if s.starts_with('+') => (
                                                Color32::from_rgba_unmultiplied(46, 125, 92, 65),
                                                Color32::from_rgb(165, 235, 180),
                                            ),
                                            _ => (Color32::TRANSPARENT, crate::ui::theme::current(ui.ctx()).text_bright),
                                        };
                                        egui::Frame::none().fill(r_bg).show(ui, |ui| {
                                            ui.set_width(col_w);
                                            ui.label(
                                                RichText::new(right.as_deref().unwrap_or(""))
                                                    .monospace()
                                                    .size(11.5)
                                                    .color(r_fg),
                                            );
                                        });
                                    });
                                }
                            }
                            ui.add_space(6.0);
                            ui.separator();
                        }
                    });
            }
        });

    if !open {
        m.git.active_diff = None;
    } else if let Some((h_idx, unstage)) = apply_req {
        m.git.apply_hunk(ws, h_idx, unstage);
    } else if refresh_req {
        m.git.open_diff(ws, &diff_view.file_path, diff_view.staged);
    }
}
