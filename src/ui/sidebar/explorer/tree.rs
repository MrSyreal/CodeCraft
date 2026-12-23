use eframe::egui::{self, Color32, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel};


use super::*;

pub(super) fn render_dir_tree(
    ui: &mut egui::Ui,
    dir: &std::path::Path,
    ws_root: &std::path::Path,
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    to_delete: &mut Option<std::path::PathBuf>,
    depth: usize,
) {
    if depth > 6 {
        return;
    }
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<std::path::PathBuf> = read_dir
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            name != "target"
        })
        .collect();

    // Ordner zuerst, danach Dateien alphabetisch
    entries.sort_by(|a, b| {
        b.is_dir()
            .cmp(&a.is_dir())
            .then_with(|| a.file_name().cmp(&b.file_name()))
    });

    for entry in entries {
        let name = entry
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let rel = entry
            .strip_prefix(ws_root)
            .unwrap_or(&entry)
            .to_string_lossy()
            .to_string();

        if entry.is_dir() {
            let id = ui.make_persistent_id(&entry);
            let header = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, depth == 0)
                .show_header(ui, |ui| {
                    let r = ui.horizontal(|ui| {
                        let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(13.0, 12.0), egui::Sense::hover());
                        let folder_color = if name.starts_with('.') { crate::ui::theme::current(ui.ctx()).text_muted } else { Color32::from_rgb(220, 182, 122) };
                        draw_folder_icon(ui, icon_rect, folder_color);
                        ui.add(
                            egui::Label::new(RichText::new(&name).color(crate::ui::theme::current(ui.ctx()).text_bright).strong())
                                .sense(egui::Sense::click_and_drag()),
                        )
                    }).inner.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if r.dnd_hover_payload::<std::path::PathBuf>()
                        .map(|p| *p != entry && !entry.starts_with(p.as_path()))
                        .unwrap_or(false)
                    {
                        ui.painter().rect_stroke(r.rect, 2.0, Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).accent));
                    }

                    // Drag & Drop Quelle (Ordner selbst verschieben)
                    r.dnd_set_drag_payload(entry.clone());

                    // Drag & Drop Ziel (Datei oder anderen Ordner hierher verschieben)
                    if let Some(dropped) = r.dnd_release_payload::<std::path::PathBuf>() {
                        let src = (*dropped).clone();
                        if src != entry && !entry.starts_with(&src) {
                            if let Some(fname) = src.file_name() {
                                let dest = entry.join(fname);
                                if dest != src {
                                    let _ = std::fs::rename(&src, &dest);
                                }
                            }
                        }
                    }

                    r.context_menu(|ui| {
                        if ui.button(m.strings.new_file_here()).clicked() {
                            m.fs_dialog_mode = 1;
                            m.fs_dialog_input = format!("{}/", rel);
                            ui.close_menu();
                        }
                        if ui.button(m.strings.new_folder_here()).clicked() {
                            m.fs_dialog_mode = 2;
                            m.fs_dialog_input = format!("{}/", rel);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(m.strings.tr("Open in Integrated Terminal", "In integriertem Terminal öffnen")).clicked() {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            m.terminal_input = format!("cd \"{}\"", entry.to_string_lossy());
                            ui.close_menu();
                        }
                        if ui.button(m.strings.tr("Reveal in File Explorer", "Übergeordneten Ordner öffnen")).clicked() {
                            #[cfg(target_os = "linux")]
                            let _ = std::process::Command::new("xdg-open").arg(&entry).spawn();
                            #[cfg(target_os = "macos")]
                            let _ = std::process::Command::new("open").arg(&entry).spawn();
                            #[cfg(target_os = "windows")]
                            let _ = std::process::Command::new("explorer").arg(&entry).spawn();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(m.strings.tr("Copy Path", "Pfad kopieren")).clicked() {
                            ui.output_mut(|o| o.copied_text = entry.to_string_lossy().to_string());
                            ui.close_menu();
                        }
                        if ui.button(m.strings.tr("Copy Relative Path", "Relativen Pfad kopieren")).clicked() {
                            ui.output_mut(|o| o.copied_text = rel.clone());
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(m.strings.rename()).clicked() {
                            m.fs_dialog_mode = 3;
                            m.fs_dialog_target = Some(entry.clone());
                            m.fs_dialog_input = rel.clone();
                            ui.close_menu();
                        }
                        if ui.button(m.strings.move_to()).clicked() {
                            m.fs_dialog_mode = 4;
                            m.fs_dialog_target = Some(entry.clone());
                            m.fs_dialog_input = rel.clone();
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button(RichText::new(m.strings.tr("Delete Folder", "Ordner löschen")).color(Color32::from_rgb(244, 135, 113))).clicked() {
                            *to_delete = Some(entry.clone());
                            ui.close_menu();
                        }
                    });
                })
                .body(|ui| {
                    render_dir_tree(ui, &entry, ws_root, m, ctx, to_delete, depth + 1);
                });
            let _ = header;
        } else {
            let is_active = m
                .tabs
                .get(m.active_tab)
                .and_then(|t| t.path.as_ref())
                .map(|p| p == &entry)
                .unwrap_or(false)
                && !m.welcome_active;
            let file_color = if is_active { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).text_bright };
            let (badge, badge_color) = file_badge(&name);
            let resp = ui.horizontal(|ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(badge).monospace().size(10.5).color(badge_color).strong());
                ui.add(
                    egui::Label::new(RichText::new(&name).color(file_color))
                        .sense(egui::Sense::click_and_drag()),
                )
            }).inner.on_hover_cursor(egui::CursorIcon::PointingHand);

            // Drag & Drop Quelle (Datei verschieben)
            resp.dnd_set_drag_payload(entry.clone());

            if resp.clicked() {
                controller::execute_command(
                    m,
                    Command::OpenFile {
                        path: entry.to_string_lossy().to_string(),
                    },
                    ctx,
                );
                focus_active_tab_in_group(m, false);
                m.welcome_active = false;
            }
            resp.context_menu(|ui| {
                if ui.button(m.strings.open()).clicked() {
                    controller::execute_command(
                        m,
                        Command::OpenFile {
                            path: entry.to_string_lossy().to_string(),
                        },
                        ctx,
                    );
                    focus_active_tab_in_group(m, false);
                    m.welcome_active = false;
                    ui.close_menu();
                }
                if ui.button(m.strings.tr("Open to the Side", "An der Seite öffnen")).clicked() {
                    controller::execute_command(
                        m,
                        Command::OpenFile {
                            path: entry.to_string_lossy().to_string(),
                        },
                        ctx,
                    );
                    m.welcome_active = false;
                    m.split_group_right(m.active_group);
                    ui.close_menu();
                }
                if ui.button(m.strings.tr("Reveal in File Explorer", "Übergeordneten Ordner öffnen")).clicked() {
                    if let Some(parent) = entry.parent() {
                        #[cfg(target_os = "linux")]
                        let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
                        #[cfg(target_os = "macos")]
                        let _ = std::process::Command::new("open").arg(parent).spawn();
                        #[cfg(target_os = "windows")]
                        let _ = std::process::Command::new("explorer").arg(parent).spawn();
                    }
                    ui.close_menu();
                }
                if ui.button(m.strings.tr("Open in Integrated Terminal", "In integriertem Terminal öffnen")).clicked() {
                    if let Some(parent) = entry.parent() {
                        m.show_bottom_panel = true;
                        m.bottom_tab = BottomTab::Terminal;
                        m.terminal_input = format!("cd \"{}\"", parent.to_string_lossy());
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(m.strings.tr("Add File to Chat", "Datei zum Chat hinzufügen")).clicked() {
                    m.show_right_chat = true;
                    let snippet = format!("@{} ", rel);
                    if !m.chat_input.contains(&snippet) {
                        m.chat_input.push_str(&snippet);
                    }
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(m.strings.tr("Copy Path", "Pfad kopieren")).clicked() {
                    ui.output_mut(|o| o.copied_text = entry.to_string_lossy().to_string());
                    ui.close_menu();
                }
                if ui.button(m.strings.tr("Copy Relative Path", "Relativen Pfad kopieren")).clicked() {
                    ui.output_mut(|o| o.copied_text = rel.clone());
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(m.strings.rename()).clicked() {
                    m.fs_dialog_mode = 3;
                    m.fs_dialog_target = Some(entry.clone());
                    m.fs_dialog_input = rel.clone();
                    ui.close_menu();
                }
                if ui.button(m.strings.move_to()).clicked() {
                    m.fs_dialog_mode = 4;
                    m.fs_dialog_target = Some(entry.clone());
                    m.fs_dialog_input = rel.clone();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button(RichText::new(m.strings.tr("Delete", "Löschen")).color(Color32::from_rgb(244, 135, 113))).clicked() {
                    *to_delete = Some(entry.clone());
                    ui.close_menu();
                }
            });
        }
    }
}


