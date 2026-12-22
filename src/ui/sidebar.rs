use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

fn file_badge(name: &str) -> (&'static str, Color32) {
    let lower = name.to_lowercase();
    if lower == ".gitignore" || lower == ".gitattributes" || lower == ".git" {
        return ("GI", Color32::from_rgb(240, 80, 50));
    }
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => ("RS", Color32::from_rgb(222, 165, 132)),
        "py" => ("PY", Color32::from_rgb(75, 139, 190)),
        "html" | "htm" => ("<>", Color32::from_rgb(227, 79, 38)),
        "css" | "scss" | "sass" => ("# ", Color32::from_rgb(66, 165, 245)),
        "js" | "mjs" | "cjs" => ("JS", Color32::from_rgb(247, 223, 30)),
        "ts" | "tsx" => ("TS", Color32::from_rgb(49, 120, 198)),
        "json" => ("{}", Color32::from_rgb(235, 195, 90)),
        "toml" | "yaml" | "yml" | "ini" => ("CF", Color32::from_rgb(203, 166, 247)),
        "md" | "txt" | "rst" => ("MD", Color32::from_rgb(166, 173, 200)),
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "ico" => ("IM", Color32::from_rgb(198, 120, 221)),
        "sh" | "bash" | "zsh" => ("$_", Color32::from_rgb(115, 201, 145)),
        "sql" | "db" => ("DB", Color32::from_rgb(229, 192, 123)),
        "c" | "h" => ("C ", Color32::from_rgb(100, 149, 237)),
        "cpp" | "cc" | "hpp" => ("C+", Color32::from_rgb(100, 149, 237)),
        "lock" => ("LK", Color32::from_rgb(140, 140, 140)),
        _ => ("· ", Color32::from_rgb(140, 140, 140)),
    }
}

fn draw_folder_icon(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let tab = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + 1.0),
        egui::pos2(rect.left() + 5.5, rect.top() + 4.0),
    );
    let body = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + 3.0),
        egui::pos2(rect.right(), rect.bottom() - 1.0),
    );
    ui.painter().rect_filled(tab, 1.0, color);
    ui.painter().rect_filled(body, 1.5, color);
}

fn render_dir_tree(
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
                        let folder_color = if name.starts_with('.') { TEXT_MUTED } else { Color32::from_rgb(220, 182, 122) };
                        draw_folder_icon(ui, icon_rect, folder_color);
                        ui.add(
                            egui::Label::new(RichText::new(&name).color(TEXT_BRIGHT).strong())
                                .sense(egui::Sense::click_and_drag()),
                        )
                    }).inner.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if r.dnd_hover_payload::<std::path::PathBuf>()
                        .map(|p| *p != entry && !entry.starts_with(p.as_path()))
                        .unwrap_or(false)
                    {
                        ui.painter().rect_stroke(r.rect, 2.0, Stroke::new(1.0_f32, ACCENT_BLUE));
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
            let file_color = if is_active { ACCENT_BLUE } else { TEXT_BRIGHT };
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

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_left_sidebar {
        let screen_w = ctx.screen_rect().width();
        let compact = screen_w > 0.0 && screen_w <= 960.0;
        let (min_w, def_w, max_w) = if compact {
            (140.0_f32, 180.0_f32, 200.0_f32)
        } else {
            let max_normal = if screen_w.is_finite() && screen_w > 0.0 {
                (screen_w * 0.40).max(250.0)
            } else {
                500.0
            };
            (150.0_f32, 250.0_f32, max_normal)
        };
        egui::SidePanel::left("left_sidebar")
            .default_width(def_w)
            .min_width(min_w)
            .max_width(max_w)
            .resizable(true)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| match m.sidebar_mode {
                SidebarMode::Explorer => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Explorer").size(12.5).color(TEXT_BRIGHT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if m.workspace_root.is_some() {
                                if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                    m.git.refresh(m.workspace_root.as_deref());
                                }
                            }
                        });
                    });
                    ui.separator();

                    egui::ScrollArea::vertical()
                        .id_salt("explorer_full_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            // ── Sektion 1: Geöffneter Ordner / Kein Ordner ──
                            let folder_title = match &m.workspace_root {
                                None => m.strings.tr("No Folder Opened.", "Es Ist Kein Ordner Geöffnet.").to_string(),
                                Some(ws) => ws
                                    .file_name()
                                    .map(|n| n.to_string_lossy().to_uppercase())
                                    .unwrap_or_else(|| "ORDNER".into()),
                            };
                            egui::CollapsingHeader::new(RichText::new(folder_title).size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    match m.workspace_root.clone() {
                                        None => {
                                            ui.add_space(4.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(m.strings.tr("You have not opened a folder yet.", "Sie haben noch keinen Ordner geöffnet."))
                                                        .size(11.5)
                                                        .color(TEXT_BRIGHT),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(8.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new(m.strings.tr("Open Folder", "Ordner öffnen")).color(Color32::WHITE))
                                                        .fill(BG_BUTTON_BLUE),
                                                )
                                                .clicked()
                                            {
                                                controller::execute_command(m, Command::OpenFolder, ctx);
                                            }
                                            ui.add_space(8.0);
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(m.strings.tr("You can clone a repository locally.", "Sie können ein Repository lokal klonen."))
                                                        .size(11.5)
                                                        .color(TEXT_MUTED),
                                                )
                                                .wrap(),
                                            );
                                            ui.add_space(6.0);
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), 28.0],
                                                    egui::Button::new(RichText::new(m.strings.tr("Clone Repository", "Repository klonen")).color(Color32::WHITE))
                                                        .fill(BG_BUTTON_BLUE),
                                                )
                                                .clicked()
                                            {
                                                m.git.show_clone_dialog = true;
                                            }
                                        }
                                        Some(ws) => {
                                            if let Ok(read_dir) = std::fs::read_dir(&ws) {
                                                let _ = read_dir;
                                                let ws_root = ws.clone();
                                                let mut to_delete: Option<std::path::PathBuf> = None;
                                                render_dir_tree(ui, &ws_root, &ws_root, m, ctx, &mut to_delete, 0);
                                                if let Some(target) = to_delete {
                                                    controller::delete_path(m, &target);
                                                }
                                            }
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 2: Gliederung (Outline der aktiven Datei) ──
                            egui::CollapsingHeader::new(RichText::new(m.strings.tr("Outline", "Gliederung")).size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_text = m
                                        .tabs
                                        .get(m.active_tab)
                                        .map(|t| t.content.clone())
                                        .unwrap_or_default();
                                    let mut symbols = Vec::new();
                                    for (idx, line) in active_text.lines().enumerate() {
                                        let tr = line.trim();
                                        let is_sym = tr.starts_with("fn ")
                                            || tr.starts_with("pub fn ")
                                            || tr.starts_with("struct ")
                                            || tr.starts_with("pub struct ")
                                            || tr.starts_with("enum ")
                                            || tr.starts_with("pub enum ")
                                            || tr.starts_with("impl ")
                                            || tr.starts_with("def ")
                                            || tr.starts_with("class ")
                                            || tr.starts_with("# ");
                                        if is_sym {
                                            symbols.push((idx + 1, tr.chars().take(48).collect::<String>()));
                                        }
                                    }
                                    if symbols.is_empty() {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(m.strings.tr("The active editor cannot provide outline information.", "Der aktive Editor kann keine Gliederungsinformationen angeben."))
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            )
                                            .wrap(),
                                        );
                                    } else {
                                        for (line_no, sym) in symbols {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!("{:>3}: {}", line_no, sym))
                                                        .size(11.0)
                                                        .color(TEXT_BRIGHT),
                                                )
                                                .truncate(),
                                            );
                                        }
                                    }
                                });

                            ui.add_space(6.0);
                            ui.separator();

                            // ── Sektion 3: Zeitachse (Git-Verlauf der aktiven Datei) ──
                            egui::CollapsingHeader::new(RichText::new(m.strings.tr("Timeline", "Zeitachse")).size(11.5).strong().color(TEXT_BRIGHT))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let active_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
                                    if let (Some(_ws), Some(file)) = (m.workspace_root.as_deref(), active_path) {
                                        if ui.small_button(m.strings.tr("↻ Load History (Terminal)", "↻ Verlauf laden (Terminal)")).clicked() {
                                            m.show_bottom_panel = true;
                                            m.bottom_tab = BottomTab::Terminal;
                                            m.active_pty_mut().send_line(&format!("git log -n 10 --oneline -- \"{}\"", file.display()));
                                        }
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(m.strings.tr("The active editor cannot provide timeline information.", "Der aktive Editor kann keine Zeitachseninformationen bereitstellen."))
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                            )
                                            .wrap(),
                                        );
                                    }
                                });
                        });
                }
                SidebarMode::Search => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(m.strings.tr("Search", "Suchen")).size(12.5).color(TEXT_BRIGHT).strong());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("✕").on_hover_text(m.strings.tr("Clear search", "Suche leeren")).clicked() {
                                m.search.clear();
                            }
                            if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                m.search.run_workspace(m.workspace_root.as_deref());
                            }
                        });
                    });
                    ui.separator();

                    // Suchen-Zeile mit Aa / ab / .*
                    ui.horizontal(|ui| {
                        let toggle = if m.search.show_replace { "⌄" } else { "›" };
                        if ui.small_button(toggle).on_hover_text("Ersetzen ein-/ausklappen").clicked() {
                            m.search.show_replace = !m.search.show_replace;
                        }
                        let resp = ui.add_sized(
                            [(ui.available_width() - 92.0).max(80.0), 22.0],
                            egui::TextEdit::singleline(&mut m.search.query).hint_text(m.strings.tr("Search", "Suchen")),
                        );
                        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.match_case, "Aa").on_hover_text(m.strings.tr("Match Case", "Groß-/Kleinschreibung beachten")).clicked() {
                            m.search.match_case = !m.search.match_case;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.whole_word, "ab").on_hover_text("Ganzes Wort").clicked() {
                            m.search.whole_word = !m.search.whole_word;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                        if ui.selectable_label(m.search.use_regex, ".*").on_hover_text(m.strings.tr("Use Regular Expression", "Regulärer Ausdruck")).clicked() {
                            m.search.use_regex = !m.search.use_regex;
                            m.search.run_workspace(m.workspace_root.as_deref());
                        }
                    });

                    // Ersetzen-Zeile
                    if m.search.show_replace {
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            ui.add_sized(
                                [(ui.available_width() - 36.0).max(80.0), 22.0],
                                egui::TextEdit::singleline(&mut m.search.replace).hint_text("Ersetzen"),
                            );
                            if ui.small_button("AB").on_hover_text("Alle ersetzen").clicked() {
                                m.search.replace_all_workspace(m.workspace_root.as_deref());
                            }
                        });
                    }

                    // ••• Details für Ein-/Ausschließen
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("•••").on_hover_text("Dateifilter ein-/ausklappen").clicked() {
                                m.search.show_details = !m.search.show_details;
                            }
                        });
                    });
                    if m.search.show_details {
                        ui.label(RichText::new(m.strings.tr("Files to include:", "Dateien einschließen:")).size(11.0).color(TEXT_MUTED));
                        ui.add_sized(
                            [ui.available_width(), 20.0],
                            egui::TextEdit::singleline(&mut m.search.include_glob).hint_text("z. B. *.rs, *.toml"),
                        );
                        ui.label(RichText::new(m.strings.tr("Files to exclude:", "Dateien ausschließen:")).size(11.0).color(TEXT_MUTED));
                        ui.add_sized(
                            [ui.available_width(), 20.0],
                            egui::TextEdit::singleline(&mut m.search.exclude_glob).hint_text("target, node_modules, .git"),
                        );
                    }

                    ui.add_space(4.0);

                    // Hinweis, wenn kein Ordner geöffnet ist (wie im VS-Code-Screenshot)
                    if m.workspace_root.is_none() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(
                                    m.strings.tr("You have not opened or specified a folder. Only open files are currently searched.", "Sie haben keinen Ordner geöffnet oder angegeben. Derzeit werden nur geöffnete Dateien durchsucht."),
                                )
                                .size(11.5)
                                .color(TEXT_MUTED),
                            )
                            .wrap(),
                        );
                        if ui.link(m.strings.tr("Open Folder", "Ordner öffnen")).clicked() {
                            controller::execute_command(m, Command::OpenFolder, ctx);
                        }
                    }

                    if !m.search.last_status.is_empty() {
                        ui.label(RichText::new(&m.search.last_status).size(11.0).color(ACCENT_BLUE));
                    }

                    ui.separator();

                    // Trefferliste
                    egui::ScrollArea::vertical()
                        .id_salt("search_results_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let hits = m.search.hits.clone();
                            for hit in hits {
                                let label = format!("{}:{}  {}", hit.display_path, hit.line_no, hit.line_text);
                                if ui
                                    .add(
                                        egui::Label::new(RichText::new(label).size(11.0).color(TEXT_BRIGHT))
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                    )
                                    .clicked()
                                {
                                    controller::execute_command(m, Command::OpenFile { path: hit.path.to_string_lossy().to_string() }, ctx);
                                }
                            }
                        });
                }
                SidebarMode::Git => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Quellcodeverwaltung").size(12.5).color(TEXT_BRIGHT).strong());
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
                        // Zustand 1: Kein Ordner geöffnet (wie im VS-Code-Screenshot)
                        None => {
                            ui.add_space(6.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(
                                        m.strings.tr("To use Git features, you can open a folder with a Git repository or clone a repository from a URL.", "Um Git-Features zu verwenden, können Sie einen Ordner mit einem Git-Repository öffnen oder ein Repository aus einer URL klonen."),
                                    )
                                    .size(12.0)
                                    .color(TEXT_BRIGHT),
                                )
                                .wrap(),
                            );
                            ui.add_space(12.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new(m.strings.tr("Open Folder", "Ordner öffnen")).color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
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
                                        .fill(BG_BUTTON_BLUE),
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
                                        .color(TEXT_BRIGHT),
                                )
                                .wrap(),
                            );
                            ui.add_space(10.0);
                            if ui
                                .add_sized(
                                    [ui.available_width(), 30.0],
                                    egui::Button::new(RichText::new("Repository initialisieren").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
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
                                ui.label(RichText::new(format!("⎇ {}", m.git.branch)).size(11.5).color(ACCENT_BLUE));
                            }
                            ui.add_sized(
                                [ui.available_width(), 44.0],
                                egui::TextEdit::multiline(&mut m.git.commit_msg).hint_text("Commit-Nachricht..."),
                            );
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Commit").color(Color32::WHITE))
                                            .fill(BG_BUTTON_BLUE),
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
                                    egui::Label::new(RichText::new(&m.git.last_output).size(11.0).color(TEXT_MUTED))
                                        .wrap(),
                                );
                            }
                            ui.separator();

                            egui::ScrollArea::vertical().id_salt("git_scroll").auto_shrink([false, false]).show(ui, |ui| {
                                // Bereitgestellte Änderungen (Staged)
                                ui.label(
                                    RichText::new(format!("Bereitgestellt ({})", m.git.staged_changes.len()))
                                        .size(11.5)
                                        .color(TEXT_BRIGHT)
                                        .strong(),
                                );
                                let staged = m.git.staged_changes.clone();
                                for ch in staged {
                                    ui.horizontal(|ui| {
                                        let st_tip = if ch.staged { "Bereitgestellt (Staged)" } else { "Nicht bereitgestellt (Unstaged)" };
                                        ui.label(RichText::new(&ch.status).color(Color32::from_rgb(115, 201, 145)).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(TEXT_BRIGHT)).truncate().sense(egui::Sense::click()))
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
                                            .color(TEXT_BRIGHT)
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
                                        ui.label(RichText::new(&ch.status).color(ACCENT_BLUE).strong()).on_hover_text(st_tip);
                                        if ui
                                            .add(egui::Label::new(RichText::new(&ch.path).color(TEXT_BRIGHT)).truncate().sense(egui::Sense::click()))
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
                SidebarMode::Debug => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(m.strings.tr("Run and Debug", "Ausführen Und Debuggen"))
                                .size(12.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.small_button("•••").on_hover_text("Weitere Aktionen");
                        });
                    });
                    ui.separator();

                    let active_file = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());

                    if active_file.is_none() && !m.debug.active {
                        // Start-Ansicht exakt wie im VS-Code-Screenshot
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if ui.link(m.strings.tr("Open a file", "Öffnen Sie eine Datei")).clicked() {
                                controller::execute_command(m, Command::OpenFile { path: String::new() }, ctx);
                            }
                            ui.label(
                                RichText::new(m.strings.tr(" to debug or run.", ", die gedebuggt oder ausgeführt werden kann."))
                                    .size(12.0)
                                    .color(TEXT_BRIGHT),
                            );
                        });
                        ui.add_space(12.0);
                        if ui
                            .add_sized(
                                [ui.available_width(), 30.0],
                                egui::Button::new(
                                    RichText::new(m.strings.tr("Run and Debug", "Ausführen und debuggen")).color(Color32::WHITE),
                                )
                                .fill(BG_BUTTON_BLUE),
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
                                    .color(TEXT_MUTED),
                            );
                            if ui.link(m.strings.tr("a folder", "einen Ordner")).clicked() {
                                controller::execute_command(m, Command::OpenFolder, ctx);
                            }
                            ui.label(
                                RichText::new(", und erstellen Sie eine launch.json-Datei.")
                                    .size(11.5)
                                    .color(TEXT_MUTED),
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
                                    .color(ACCENT_BLUE),
                            );
                        }
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("▶ Start (F5)").color(Color32::WHITE))
                                        .fill(BG_BUTTON_BLUE),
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
                                    RichText::new("Variablen").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.variables.is_empty() {
                                        ui.label(
                                            RichText::new("Keine lokalen Variablen aktiv.")
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        for (k, v) in &m.debug.variables {
                                            ui.label(
                                                RichText::new(format!("{} = {}", k, v))
                                                    .size(11.0)
                                                    .color(TEXT_BRIGHT),
                                            );
                                        }
                                    }
                                });
                                ui.add_space(6.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Watch").size(11.5).strong().color(TEXT_BRIGHT),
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
                                                .color(TEXT_MUTED),
                                        );
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Aufrufliste").size(11.5).strong().color(TEXT_BRIGHT),
                                )
                                .default_open(true)
                                .show(ui, |ui| {
                                    if m.debug.call_stack.is_empty() {
                                        ui.label(
                                            RichText::new("Kein aktiver Callstack.")
                                                .size(11.0)
                                                .color(TEXT_MUTED),
                                        );
                                    } else {
                                        for frame in &m.debug.call_stack {
                                            ui.label(
                                                RichText::new(frame).size(11.0).color(TEXT_BRIGHT),
                                            );
                                        }
                                    }
                                });

                                ui.add_space(4.0);
                                egui::CollapsingHeader::new(
                                    RichText::new("Haltepunkte").size(11.5).strong().color(TEXT_BRIGHT),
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
                                                .color(ACCENT_BLUE),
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
                                                .color(TEXT_MUTED),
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
                SidebarMode::Extensions => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ERWEITERUNGEN")
                                .size(11.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↻").on_hover_text("Aktualisieren").clicked() {
                                controller::search_openvsx(m);
                            }
                            if ui.small_button("Plugins").on_hover_text("Eigene installierte Plugins anzeigen").clicked() {
                                m.ext_search_query = "@installed".to_string();
                            }
                            if ui.small_button("+ Neu").on_hover_text("Neues lokales CodeCraft-Plugin anlegen").clicked() {
                                let local_count = m.extensions.iter().filter(|e| e.id.starts_with("local.")).count() + 1;
                                m.new_ext_id = format!("codecraft-plugin-{}", local_count);
                                m.new_ext_name = format!("CodeCraft Plugin {}", local_count);
                                m.new_ext_kind = "snippet".to_string();
                                m.new_ext_desc = "Lokales CodeCraft-Plugin".to_string();
                                m.show_new_ext_dialog = true;
                            }
                            if ui.small_button("?").on_hover_text(m.strings.tr("Open CodeCraft Documentation", "CodeCraft-Dokumentation öffnen")).clicked() {
                                m.show_docs_menu = !m.show_docs_menu;
                            }
                            if ui.small_button(".vsix").on_hover_text("Lokale .vsix-Datei installieren").clicked() {
                                if let Some(path) = rfd::FileDialog::new()
                                    .add_filter("VS Code Extension", &["vsix"])
                                    .pick_file()
                                {
                                    controller::install_vsix_from_path(m, &path);
                                }
                            }
                            if ui.small_button("Open VSX").on_hover_text("Open VSX Registry durchsuchen").clicked() {
                                if m.ext_search_query.trim().eq_ignore_ascii_case("@installed")
                                    || m.ext_search_query.trim().is_empty()
                                {
                                    m.ext_search_query = "@popular".to_string();
                                }
                                controller::search_openvsx(m);
                            }
                        });
                    });
                    ui.separator();

                    // Suchleiste für Open VSX mit @-Autovervollständigung (wie VS Code)
                    const EXT_AT_FILTERS: &[&str] = &[
                        "@agentPlugins",
                        "@builtin",
                        "@deprecated",
                        "@disabled",
                        "@enabled",
                        "@featured",
                        "@installed",
                        "@mcp",
                        "@outdated",
                        "@popular",
                        "@recentlyPublished",
                        "@recentlyUpdated",
                    ];

                    let mut trigger_search = false;
                    let resp = ui.horizontal(|ui| {
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut m.ext_search_query)
                                .id_source("ext_search_input")
                                .hint_text(m.strings.tr("Search extensions (@ for filters...)", "Erweiterungen durchsuchen (@ für Filter..."))
                                .desired_width((ui.available_width() - 62.0).max(80.0)),
                        );
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let btn = ui
                            .add_enabled(!m.ext_searching, egui::Button::new("Suche"))
                            .clicked();
                        if enter || btn {
                            trigger_search = true;
                        }
                        r
                    }).inner;

                    // @-Autocomplete-Dropdown direkt unter der Suchleiste
                    let q_trim = m.ext_search_query.trim().to_string();
                    if q_trim.starts_with('@') {
                        let q_lc = q_trim.to_lowercase();
                        let matches: Vec<&str> = EXT_AT_FILTERS
                            .iter()
                            .copied()
                            .filter(|f| f.to_lowercase().starts_with(&q_lc))
                            .collect();

                        let exact_match = matches.len() == 1 && matches[0].eq_ignore_ascii_case(&q_trim);
                        if !matches.is_empty() && !exact_match {
                            let ac_id = ui.id().with("ext_at_ac_idx");
                            let mut sel: usize = ui.data_mut(|d| d.get_temp(ac_id).unwrap_or(0));
                            if sel >= matches.len() {
                                sel = 0;
                            }

                            if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                                sel = (sel + 1) % matches.len();
                            }
                            if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                                sel = if sel == 0 { matches.len() - 1 } else { sel - 1 };
                            }
                            let accept_key = ui.input(|i| i.key_pressed(egui::Key::Tab))
                                || (resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));

                            let mut chosen: Option<&str> = None;
                            if accept_key {
                                chosen = Some(matches[sel]);
                            }

                            egui::Frame::none()
                                .fill(Color32::from_rgb(37, 37, 38))
                                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
                                .inner_margin(Margin::same(2.0))
                                .show(ui, |ui| {
                                    ui.set_min_width(ui.available_width());
                                    for (idx, tag) in matches.iter().enumerate() {
                                        let is_sel = idx == sel;
                                        let bg = if is_sel {
                                            Color32::from_rgb(4, 57, 94)
                                        } else {
                                            Color32::TRANSPARENT
                                        };
                                        let item = egui::Button::new(
                                            RichText::new(*tag)
                                                .size(12.0)
                                                .color(if is_sel { Color32::WHITE } else { TEXT_BRIGHT }),
                                        )
                                        .fill(bg)
                                        .frame(false)
                                        .min_size(egui::vec2(ui.available_width(), 20.0));
                                        let ir = ui.add(item);
                                        if ir.hovered() {
                                            sel = idx;
                                        }
                                        if ir.clicked() {
                                            chosen = Some(*tag);
                                        }
                                    }
                                });

                            ui.data_mut(|d| d.insert_temp(ac_id, sel));

                            if let Some(tag) = chosen {
                                m.ext_search_query = tag.to_string();
                                if !matches!(
                                    tag,
                                    "@installed" | "@enabled" | "@disabled" | "@builtin" | "@outdated"
                                ) {
                                    trigger_search = true;
                                }
                            }
                        }
                    }

                    if trigger_search {
                        controller::search_openvsx(m);
                    }

                    if m.ext_searching {
                        ui.add_space(4.0);
                        ui.label(RichText::new("Suche in Open VSX...").size(11.0).color(TEXT_MUTED));
                    }
                    if let Some(err) = &m.ext_search_error {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(err)
                                .size(11.0)
                                .color(Color32::from_rgb(244, 135, 113)),
                        );
                    }

                    ui.separator();

                    let filter_lc = m.ext_search_query.trim().to_lowercase();
                    let only_installed = matches!(filter_lc.as_str(), "@installed" | "@enabled");
                    let only_disabled = filter_lc == "@disabled";
                    let only_builtin = filter_lc == "@builtin";
                    let use_text_filter =
                        !filter_lc.starts_with('@') && !filter_lc.is_empty();

                    egui::ScrollArea::vertical()
                        .id_salt("extensions_sidebar_scroll")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let mut shown = 0usize;
                            let mut action_install: Option<String> = None;
                            let mut action_uninstall: Option<String> = None;
                            for ext in &m.extensions {
                                if only_installed && !ext.installed {
                                    continue;
                                }
                                if only_disabled && ext.installed {
                                    continue;
                                }
                                if only_builtin && !ext.id.starts_with("local.") {
                                    continue;
                                }
                                if use_text_filter
                                    && !ext.name.to_lowercase().contains(&filter_lc)
                                    && !ext.description.to_lowercase().contains(&filter_lc)
                                    && !ext.id.to_lowercase().contains(&filter_lc)
                                {
                                    continue;
                                }
                                shown += 1;
                                ui.group(|ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.horizontal(|ui| {
                                        if ui
                                            .link(
                                                RichText::new(&ext.name)
                                                    .size(12.0)
                                                    .strong()
                                                    .color(TEXT_BRIGHT),
                                            )
                                            .clicked()
                                        {
                                            m.active_ext_detail = Some(ext.name.clone());
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let lbl = if ext.installed { "Deinstallieren" } else { "Installieren" };
                                                let fill = if ext.installed {
                                                    Color32::from_rgb(60, 60, 60)
                                                } else {
                                                    BG_BUTTON_BLUE
                                                };
                                                if ui
                                                    .add(
                                                        egui::Button::new(
                                                            RichText::new(lbl)
                                                                .size(10.5)
                                                                .color(Color32::WHITE),
                                                        )
                                                        .fill(fill),
                                                    )
                                                    .clicked()
                                                {
                                                    if ext.installed {
                                                        action_uninstall = Some(ext.id.clone());
                                                    } else {
                                                        action_install = Some(ext.id.clone());
                                                    }
                                                }
                                            },
                                        );
                                    });
                                    let meta = if ext.downloads > 0 {
                                        format!("{} · {} Downloads", ext.id, ext.downloads)
                                    } else {
                                        ext.id.clone()
                                    };
                                    ui.label(
                                        RichText::new(meta)
                                            .size(10.0)
                                            .color(ACCENT_BLUE),
                                    );
                                    ui.label(
                                        RichText::new(&ext.description)
                                            .size(11.0)
                                            .color(TEXT_MUTED),
                                    );
                                });
                                ui.add_space(4.0);
                            }

                            if let Some(id) = action_install {
                                controller::install_openvsx_extension(m, &id);
                            }
                            if let Some(id) = action_uninstall {
                                controller::uninstall_extension(m, &id);
                            }

                            if shown == 0 && !m.ext_searching {
                                ui.label(
                                    RichText::new("Keine Erweiterungen gefunden.")
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            }
                        });
                }
                SidebarMode::Testing => {
                    ui.set_max_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Testen")
                                .size(12.5)
                                .color(TEXT_BRIGHT)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("↻").on_hover_text("Tests im Workspace neu erkennen").clicked() {
                                let ws = m.workspace_root.clone();
                                m.testing.discover(ws.as_deref());
                            }
                            if ui.small_button(m.strings.tr("▶ All", "▶ Alle")).on_hover_text(m.strings.tr("Run all detected tests in terminal", "Alle erkannten Tests im Terminal ausführen")).clicked() {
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

                    // Aktionen wie in VS Code
                    if ui.selectable_label(false, "▶ Run Local Tests").clicked() {
                        let ws = m.workspace_root.clone();
                        m.testing.discover(ws.as_deref());
                        if let Some(cmd) = m.testing.run_all_command() {
                            m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                            m.show_bottom_panel = true;
                            controller::run_terminal_command(m, &cmd);
                        }
                    }
                    if ui.selectable_label(false, "📊 Analyze Test Results").clicked() {
                        m.show_bottom_panel = true;
                        let summary = if m.testing.last_summary.is_empty() {
                            "Noch keine Tests erkannt. Klicke auf ↻.".to_string()
                        } else {
                            m.testing.last_summary.clone()
                        };
                        m.terminal_lines.push(format!("[Test-Analyse] {}", summary));
                    }

                    ui.add_space(4.0);
                    egui::CollapsingHeader::new(
                        RichText::new("View Evaluation Results").size(11.5).color(TEXT_BRIGHT),
                    )
                    .default_open(true)
                    .show(ui, |ui| {
                        egui::CollapsingHeader::new(
                            RichText::new("View Local Evaluation Results").size(11.5).color(TEXT_BRIGHT),
                        )
                        .default_open(true)
                        .show(ui, |ui| {
                            if m.testing.items.is_empty() {
                                ui.label(
                                    RichText::new(m.strings.tr("No tests loaded. Click ↻ or open a project.", "Keine Tests geladen. Klicke auf ↻ oder öffne ein Projekt."))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            } else {
                                if !m.testing.last_summary.is_empty() {
                                    ui.label(
                                        RichText::new(&m.testing.last_summary)
                                            .size(10.5)
                                            .color(ACCENT_BLUE),
                                    );
                                    ui.add_space(2.0);
                                }
                                let mut run_cmd: Option<String> = None;
                                for item in &mut m.testing.items {
                                    let (icon, color) = match item.status {
                                        crate::testing::TestStatus::Passed => ("✔", Color32::from_rgb(115, 201, 145)),
                                        crate::testing::TestStatus::Failed => ("✖", Color32::from_rgb(244, 135, 113)),
                                        crate::testing::TestStatus::Unknown => ("○", TEXT_BRIGHT),
                                    };
                                    let label = format!("{} {}", icon, item.name);
                                    let resp = ui
                                        .selectable_label(false, RichText::new(label).size(11.0).color(color))
                                        .on_hover_text(format!("Befehl: {} (Rechtsklick: Status)", item.command));
                                    if resp.clicked() {
                                        run_cmd = Some(item.command.clone());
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
                                if let Some(cmd) = run_cmd {
                                    m.terminal_lines.push(format!("[Test-Runner] Starte: {}", cmd));
                                    m.show_bottom_panel = true;
                                    controller::run_terminal_command(m, &cmd);
                                }
                            }
                        });

                        egui::CollapsingHeader::new(
                            RichText::new("View Remote / Ollama Evals").size(11.5).color(TEXT_MUTED),
                        )
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("⚠ Keine Remote-Foundry konfiguriert (lokales Ollama aktiv).")
                                    .size(10.5)
                                    .color(TEXT_MUTED),
                            );
                        });
                    });
                }
                SidebarMode::Extension(_) => {}
            });
    }


    // Explorer-Dialog (Neue Datei, Neuer Ordner, Umbenennen, Verschieben)
    if m.fs_dialog_mode != 0 {
        let title = match m.fs_dialog_mode {
            1 => "Neue Datei erstellen",
            2 => "Neuen Ordner erstellen",
            3 => "Umbenennen",
            _ => "Verschieben nach...",
        };
        let mut close = false;
        let mut confirm = false;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .show(ctx, |ui| {
                ui.label(m.strings.relative_path_hint());
                let r = ui.text_edit_singleline(&mut m.fs_dialog_input);
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
                ui.horizontal(|ui| {
                    if ui.button(m.strings.cancel()).clicked() {
                        close = true;
                    }
                    if ui.add(egui::Button::new(RichText::new("OK").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        confirm = true;
                    }
                });
            });
        if confirm && !m.fs_dialog_input.trim().is_empty() {
            let input = m.fs_dialog_input.clone();
            match m.fs_dialog_mode {
                1 => controller::create_file_in_ws(m, &input),
                2 => controller::create_folder_in_ws(m, &input),
                3 | 4 => {
                    if let Some(target) = m.fs_dialog_target.clone() {
                        controller::rename_or_move_path(m, &target, &input);
                    }
                }
                _ => {}
            }
            close = true;
        }
        if close {
            m.fs_dialog_mode = 0;
            m.fs_dialog_input.clear();
            m.fs_dialog_target = None;
        }
    }

}

fn focus_active_tab_in_group(m: &mut CodeCraftModel, to_side: bool) {
    m.ensure_groups();
    let tab_idx = m.active_tab;
    if to_side {
        if m.groups.len() == 1 {
            m.split_group_right(0);
            m.active_group = 1;
        } else if m.active_group + 1 < m.groups.len() {
            m.active_group += 1;
        }
    }
    let g_idx = m.active_group.min(m.groups.len().saturating_sub(1));
    let g = &mut m.groups[g_idx];
    if let Some(pos) = g.tabs.iter().position(|&t| t == tab_idx) {
        g.active_tab = pos;
    } else {
        g.tabs.push(tab_idx);
        g.active_tab = g.tabs.len() - 1;
    }
}
