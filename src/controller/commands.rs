use crate::commands::Command;
use crate::editor::EditorTab;
use crate::model::{CodeCraftModel, SidebarMode};
use eframe::egui;
use std::path::PathBuf;
use walkdir::WalkDir;


pub fn ensure_textures(m: &mut CodeCraftModel, ctx: &egui::Context) {
    if m.textures_loaded {
        return;
    }
    m.textures_loaded = true;

    if let Ok(img) = image::load_from_memory(include_bytes!("../../assets/icon.png")) {
        let resized = img.resize(128, 128, image::imageops::FilterType::Triangle);
        let rgba = resized.to_rgba8();
        let (w, h) = (rgba.width() as usize, rgba.height() as usize);
        m.icon_raw_rgba = Some((w, h, rgba.into_raw()));
        crate::controller::rebuild_icon_texture(m, ctx);
    }

    if let Ok(bytes) = std::fs::read("assets/logo.png") {
        if let Ok(img) = image::load_from_memory(&bytes) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let raw_rgba: Vec<u8> = color_image
                .pixels
                .iter()
                .flat_map(|px| px.to_srgba_unmultiplied())
                .collect();
            m.logo_raw_rgba = Some((color_image.size[0], color_image.size[1], raw_rgba));
            crate::controller::rebuild_logo_textures(m, ctx);
            if false {
            let mut light_img = color_image.clone();
            for px in &mut light_img.pixels {
                if px.a() == 0 {
                    continue;
                }
                let (r, g, b, a) = (px.r(), px.g(), px.b(), px.a());
                let max_c = r.max(g).max(b);
                let min_c = r.min(g).min(b);
                // Neutrale helle Pixel ("Code", Untertitel) abdunkeln; farbiges Blau ("Craft") behalten
                if max_c.saturating_sub(min_c) < 45 && max_c > 110 {
                    let inv = 255u8.saturating_sub(max_c).saturating_add(18).min(235);
                    *px = egui::Color32::from_rgba_unmultiplied(inv, inv, inv, a);
                }
            }
            m.logo_tex = Some(ctx.load_texture("codecraft_logo", color_image, egui::TextureOptions::LINEAR));
            m.logo_tex_light = Some(ctx.load_texture("codecraft_logo_light", light_img, egui::TextureOptions::LINEAR));
            }
        }
    }
}

pub fn execute_command(m: &mut CodeCraftModel, cmd: Command, ctx: &egui::Context) {
    match cmd {
        Command::OpenFolder => {
            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                m.explorer_files = WalkDir::new(&folder)
                    .max_depth(3)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_type().is_file())
                    .map(|e| e.into_path())
                    .take(500)
                    .collect();
                m.status_message = format!("Ordner: {}", folder.display());
                m.workspace_root = Some(folder);
                m.show_left_sidebar = true;
                m.sidebar_mode = SidebarMode::Explorer;
            }
        }
        Command::OpenFile { path } => {
            let pb = PathBuf::from(&path);
            if let Some(ws) = m.workspace_root.as_deref() {
                m.lsp.start_for_file(&pb, ws);
            }
            if let Some(idx) = m.tabs.iter().position(|t| t.path.as_ref() == Some(&pb)) {
                m.active_tab = idx;
                m.welcome_active = false;
            } else if let Ok(tab) = EditorTab::from_file(pb) {
                m.tabs.push(tab);
                m.active_tab = m.tabs.len() - 1;
                m.welcome_active = false;
                m.status_message = m.tabs[m.active_tab].title.clone();
            }
        }
        Command::NewTab => {
            m.untitled_counter += 1;
            m.tabs.push(EditorTab::new_untitled(m.untitled_counter));
            m.active_tab = m.tabs.len() - 1;
            m.welcome_active = false;
        }
        Command::SaveActiveTab => {
            let mut format_req: Option<(String, std::path::PathBuf, String)> = None;
            let mut saved_ok = false;
            if let Some(tab) = m.tabs.get_mut(m.active_tab) {
                if tab.path.is_none() {
                    if let Some(dest) = rfd::FileDialog::new().save_file() {
                        tab.title = dest
                            .file_name()
                            .map(|n| n.to_string_lossy().to_string())
                            .unwrap_or_else(|| "saved".into());
                        tab.path = Some(dest);
                    }
                }
                if tab.save().is_ok() {
                    saved_ok = true;
                    m.status_message = format!("Gespeichert: {}", tab.title);
                    let fmt_on_save = ctx.data(|d| {
                        d.get_temp::<bool>(egui::Id::new("cc_format_on_save"))
                            .unwrap_or(false)
                    });
                    if fmt_on_save {
                        if let Some(p) = tab.path.clone() {
                            let lang = crate::completions::detect_language(
                                Some(&tab.title),
                                Some(&p),
                                &tab.content,
                            );
                            format_req = Some((lang, p, tab.content.clone()));
                        }
                    }
                }
            }
            if saved_ok && m.testing.run_on_save {
                if m.testing.items.is_empty() {
                    let ws = m.workspace_root.clone();
                    m.testing.discover(ws.as_deref());
                }
                if let Some(cmd) = m.testing.run_all_command() {
                    m.terminal_lines.push(format!("[Test-on-Save] {}", cmd));
                    m.show_bottom_panel = true;
                    crate::controller::run_terminal_command(m, &cmd);
                }
            }
            if let Some((lang, path, content)) = format_req {
                m.lsp.request_formatting(
                    ctx,
                    &lang,
                    m.workspace_root.as_deref(),
                    Some(&path),
                    &content,
                );
            }
            crate::ui::bottom_panel::on_file_saved(m);
        }
        Command::CloseActiveTab => {
            if !m.tabs.is_empty() {
                m.tabs.remove(m.active_tab);
                if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                    m.active_tab = m.tabs.len() - 1;
                    m.welcome_active = false;
                }
            }
        }
        Command::ToggleSidebar => m.show_left_sidebar = !m.show_left_sidebar,
        Command::ToggleCommandPalette => {
            m.show_palette = !m.show_palette;
            m.palette_query.clear();
        }
        Command::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
}

pub fn open_single_file(m: &mut CodeCraftModel, ctx: &egui::Context) {
    if let Some(file) = rfd::FileDialog::new().pick_file() {
        execute_command(
            m,
            Command::OpenFile {
                path: file.to_string_lossy().to_string(),
            },
            ctx,
        );
    }
}

pub fn handle_shortcuts(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let (palette, save, new_tab, open_file, toggle_sb, toggle_term, toggle_chat, close_tab, wrap) =
        ctx.input(|i| {
            (
                i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::P),
                i.modifiers.ctrl && i.key_pressed(egui::Key::S),
                i.modifiers.ctrl && i.key_pressed(egui::Key::N),
                i.modifiers.ctrl && i.key_pressed(egui::Key::O),
                i.modifiers.ctrl && i.key_pressed(egui::Key::B),
                i.modifiers.ctrl && i.key_pressed(egui::Key::J),
                i.modifiers.ctrl && i.modifiers.alt && i.key_pressed(egui::Key::I),
                i.modifiers.ctrl && i.key_pressed(egui::Key::W),
                i.modifiers.alt && i.key_pressed(egui::Key::Z),
            )
        });
    if palette {
        execute_command(m, Command::ToggleCommandPalette, ctx);
    }
    if save {
        execute_command(m, Command::SaveActiveTab, ctx);
    }
    if new_tab {
        execute_command(m, Command::NewTab, ctx);
    }
    if open_file {
        open_single_file(m, ctx);
    }
    if toggle_sb {
        execute_command(m, Command::ToggleSidebar, ctx);
    }
    if toggle_term {
        m.show_bottom_panel = !m.show_bottom_panel;
    }
    if toggle_chat {
        m.show_right_chat = !m.show_right_chat;
    }
    if close_tab {
        execute_command(m, Command::CloseActiveTab, ctx);
    }
    if wrap {
        m.word_wrap = !m.word_wrap;
    }
    let editor_focused = super::editor_ops::active_editor_id(m)
        .is_some_and(|(_, id)| ctx.memory(|mem| mem.has_focus(id)));
    if editor_focused {
        let (occ_next, occ_prev, occ_all) = ctx.input(|i| {
            let base = i.modifiers.ctrl && !i.modifiers.alt;
            (
                base && !i.modifiers.shift && i.key_pressed(egui::Key::D),
                base && i.modifiers.shift && i.key_pressed(egui::Key::D),
                base && i.modifiers.shift && i.key_pressed(egui::Key::L),
            )
        });
        if occ_next {
            super::selection_jump_occurrence(m, ctx, true);
        } else if occ_prev {
            super::selection_jump_occurrence(m, ctx, false);
        } else if occ_all {
            super::selection_prepare_replace_all(m, ctx);
        }
    }
}

