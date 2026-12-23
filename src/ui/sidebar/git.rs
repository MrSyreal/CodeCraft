use eframe::egui::{self, Color32, RichText};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};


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
                                ui.label(RichText::new(format!("⎇ {}", m.git.branch)).size(11.5).color(crate::ui::theme::current(ui.ctx()).accent));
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
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.active_pty_mut().send_line(&format!("git diff --cached -- \"{}\"", ch.path));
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
                                    if !m.git.unstaged_changes.is_empty() && ui.small_button("+ Alle").clicked() {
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
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.active_pty_mut().send_line(&format!("git diff -- \"{}\"", ch.path));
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
                        }
                    }
                
}
