use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BG_EDITOR: Color32 = Color32::from_rgb(31, 31, 31);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

fn is_image_file(name: &str) -> bool {
    let low = name.to_lowercase();
    low.ends_with(".png")
        || low.ends_with(".jpg")
        || low.ends_with(".jpeg")
        || low.ends_with(".webp")
        || low.ends_with(".gif")
        || low.ends_with(".bmp")
}

fn load_image_texture(ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
    let img = image::open(path).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(path.to_string_lossy(), color_image, egui::TextureOptions::LINEAR))
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    egui::CentralPanel::default().frame(egui::Frame::none().fill(BG_EDITOR)).show(ctx, |ui| {
        let mut close_idx: Option<usize> = None;

        // Tab-Leiste oben im Hauptfenster
        egui::Frame::none()
            .fill(BG_CHROME)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let mut close_others: Option<usize> = None;
                    let mut close_right: Option<usize> = None;
                    let mut close_saved = false;
                    let mut close_all = false;

                    if m.show_welcome_tab {
                        let bg = if m.welcome_active || m.tabs.is_empty() { BG_EDITOR } else { BG_CHROME };
                        let frame_resp = egui::Frame::none()
                            .fill(bg)
                            .inner_margin(Margin::symmetric(12.0, 7.0))
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let lbl = ui
                                        .add(
                                            egui::Label::new(
                                                RichText::new(m.strings.tr("Welcome", "Willkommen")).color(
                                                    if m.welcome_active || m.tabs.is_empty() {
                                                        Color32::WHITE
                                                    } else {
                                                        TEXT_MUTED
                                                    },
                                                ),
                                            )
                                            .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if lbl.clicked() {
                                        m.welcome_active = true;
                                    }
                                    lbl.context_menu(|ui| {
                                        if ui.button(m.strings.close_tab()).clicked() {
                                            m.show_welcome_tab = false;
                                            m.welcome_active = false;
                                            ui.close_menu();
                                        }
                                        ui.separator();
                                        if ui.button(m.strings.close_saved()).clicked() {
                                            close_saved = true;
                                            ui.close_menu();
                                        }
                                        if ui.button(m.strings.close_all()).clicked() {
                                            close_all = true;
                                            ui.close_menu();
                                        }
                                    });
                                    ui.add_space(6.0);
                                    if ui
                                        .add(
                                            egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                .sense(egui::Sense::click()),
                                        )
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .clicked()
                                    {
                                        m.show_welcome_tab = false;
                                        m.welcome_active = false;
                                    }
                                });
                            });
                        let _ = frame_resp;
                    }
                    {
                        for i in 0..m.tabs.len() {
                            let is_active = i == m.active_tab && !m.welcome_active;
                            let bg = if is_active { BG_EDITOR } else { BG_CHROME };
                            let dirty_mark = if m.tabs[i].dirty { " *" } else { "" };
                            let title = format!("{}{}", m.tabs[i].title, dirty_mark);
                            egui::Frame::none()
                                .fill(bg)
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let lbl = ui
                                            .add(
                                                egui::Label::new(
                                                    RichText::new(title).color(if is_active { Color32::WHITE } else { TEXT_MUTED }),
                                                )
                                                .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if lbl.clicked() {
                                            m.active_tab = i;
                                            m.welcome_active = false;
                                        }
                                        lbl.context_menu(|ui| {
                                            if ui.button(m.strings.close_tab()).clicked() {
                                                close_idx = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button(m.strings.close_others()).clicked() {
                                                close_others = Some(i);
                                                ui.close_menu();
                                            }
                                            if ui.button(m.strings.close_right()).clicked() {
                                                close_right = Some(i);
                                                ui.close_menu();
                                            }
                                            ui.separator();
                                            if ui.button(m.strings.close_saved()).clicked() {
                                                close_saved = true;
                                                ui.close_menu();
                                            }
                                            if ui.button(m.strings.close_all()).clicked() {
                                                close_all = true;
                                                ui.close_menu();
                                            }
                                        });
                                        ui.add_space(6.0);
                                        if ui
                                            .add(
                                                egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                    .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .clicked()
                                        {
                                            close_idx = Some(i);
                                        }
                                    });
                                });
                        }
                    }
                    ui.add_space(6.0);
                    if ui
                        .small_button("+")
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Neue Datei (Strg+N)")
                        .clicked()
                    {
                        controller::execute_command(m, Command::NewTab, ctx);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                            if ui.button(m.strings.show_open_editors()).clicked() {
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(m.strings.close_all()).clicked() {
                                close_all = true;
                                ui.close_menu();
                            }
                            if ui.button(m.strings.close_saved()).clicked() {
                                close_saved = true;
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(m.strings.enable_preview_editors()).clicked() {
                                ui.close_menu();
                            }
                            if ui.button(m.strings.lock_group()).clicked() {
                                ui.close_menu();
                            }
                            if ui.button(m.strings.configure_editors()).clicked() {
                                controller::open_doc_file(m, "agents.json");
                                ui.close_menu();
                            }
                        });
                    });

                    if let Some(keep) = close_others {
                        let tab = m.tabs.swap_remove(keep);
                        m.tabs = vec![tab];
                        m.active_tab = 0;
                        m.welcome_active = false;
                    } else if let Some(keep) = close_right {
                        m.tabs.truncate(keep + 1);
                        if m.active_tab > keep {
                            m.active_tab = keep;
                        }
                    } else if close_saved {
                        m.tabs.retain(|t| t.dirty);
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                    } else if close_all {
                        m.tabs.clear();
                        m.active_tab = 0;
                        m.show_welcome_tab = true;
                        m.welcome_active = true;
                    }
                });
            });

        if let Some(i) = close_idx {
            let is_unsaved = m.tabs.get(i).map(|tab| {
                if let Some(p) = tab.path.as_deref() {
                    std::fs::read_to_string(p)
                        .map(|disk| disk != tab.content)
                        .unwrap_or(!tab.content.is_empty())
                } else {
                    !tab.content.is_empty()
                }
            }).unwrap_or(false);

            if is_unsaved {
                m.pending_close_tab = Some(i);
            } else {
                m.tabs.remove(i);
                if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                    m.active_tab = m.tabs.len() - 1;
                }
            }
        }

    // Inhalt unterhalb der Tab-Leiste
        if m.tabs.is_empty() || (m.show_welcome_tab && m.welcome_active) {
            crate::ui::welcome::render(ui, m, ctx);
        } else if m.tabs.get(m.active_tab).is_some() {
            let split_tab_titles: Vec<(usize, String)> = m
                .tabs
                .iter()
                .enumerate()
                .map(|(i, t)| (i, t.title.clone()))
                .collect();
            let active_idx = m.active_tab;
            let split_idx_opt = m.split_tab.filter(|&i| i != active_idx && i < m.tabs.len());
            let (tab, mut split_tab_opt) = if let Some(s_idx) = split_idx_opt {
                if active_idx < s_idx {
                    let (left, right) = m.tabs.split_at_mut(s_idx);
                    (&mut left[active_idx], Some(&mut right[0]))
                } else {
                    let (left, right) = m.tabs.split_at_mut(active_idx);
                    (&mut right[0], Some(&mut left[s_idx]))
                }
            } else {
                (&mut m.tabs[active_idx], None)
            };
            let fname = tab
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| tab.title.clone());

            // 1. BILD-VORSCHAU im Editor für .png, .jpg, .webp, .gif, .bmp
            if is_image_file(&fname) {
                if let Some(img_path) = tab.path.clone() {
                    if !m.image_tex_cache.contains_key(&img_path) {
                        if let Some(tex) = load_image_texture(ctx, &img_path) {
                            m.image_tex_cache.insert(img_path.clone(), tex);
                        }
                    }
                    egui::Frame::none()
                        .fill(BG_EDITOR)
                        .inner_margin(Margin::same(24.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::both().show(ui, |ui| {
                                ui.label(RichText::new(format!("Bild-Vorschau: {}", fname)).color(ACCENT_BLUE).strong());
                                ui.add_space(10.0);
                                if let Some(tex) = m.image_tex_cache.get(&img_path) {
                                    let size = tex.size_vec2();
                                    let max_w = (ui.available_width() - 24.0).max(200.0);
                                    let scale = if size.x > max_w { max_w / size.x } else { 1.0 };
                                    ui.image((tex.id(), size * scale));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("{} × {} px", size.x as u32, size.y as u32)).size(11.0).color(TEXT_MUTED));

        


                                } else {
                                    ui.label(RichText::new("Bild konnte nicht geladen werden.").color(Color32::from_rgb(244, 135, 113)));
                                }
                            });
                        });
                }
            } else {
                // 2. Suchen & Ersetzen-Leiste (Strg+F / Strg+H)
                if m.show_find_bar {
                    egui::Frame::none()
                        .fill(BG_CHROME)
                        .inner_margin(Margin::symmetric(10.0, 4.0))
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(m.strings.tr("Find:", "Suchen:")).size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.find_query));
                                ui.label(RichText::new("Ersetzen:").size(11.5).color(TEXT_BRIGHT));
                                ui.add_sized([150.0, 20.0], egui::TextEdit::singleline(&mut m.replace_query));
                                if ui.small_button("Alle ersetzen").clicked() && !m.find_query.is_empty() {
                                    m.undo_stack.push(tab.content.clone());
                                    m.redo_stack.clear();
                                    let count = tab.content.matches(&m.find_query).count();
                                    tab.content = tab.content.replace(&m.find_query, &m.replace_query);
                                    tab.sync_rope();
                                    m.status_message = format!("{} Treffer ersetzt.", count);
                                }
                                if !m.find_query.is_empty() {
                                    let hits = tab.content.matches(&m.find_query).count();
                                    ui.label(RichText::new(format!("({} Treffer)", hits)).size(11.0).color(ACCENT_BLUE));
                                }
                                if ui.small_button("×").clicked() {
                                    m.show_find_bar = false;
                                }
                            });
                        });
                }

                // 3. Web-Dateien Kontext-Leiste (Code | Split | Vorschau | Browser)
                let is_web = fname.to_lowercase().ends_with(".html") || fname.to_lowercase().ends_with(".htm");
                if is_web {
                    egui::Frame::none()
                        .fill(BG_CHROME)
                        .inner_margin(Margin::symmetric(12.0, 4.0))
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.selectable_value(&mut m.html_preview_mode, 0, "Code");
                                ui.selectable_value(&mut m.html_preview_mode, 1, "Split");
                                ui.selectable_value(&mut m.html_preview_mode, 2, "Vorschau");
                                ui.separator();
                                if ui.small_button(m.strings.tr("Open in Browser", "Im Browser öffnen")).clicked() {
                                    if let Some(p) = &tab.path {
                                        controller::open_in_system_browser(p);
                                    }
                                }
                            });
                        });
                }

                // 4. Autovervollständigung mit Pfeiltasten & Tab-Übernahme
                let (ac_prefix, ac_items) = crate::autocomplete::suggest(&tab.content, &fname);
                let mut ac_accept: Option<String> = None;
                if !ac_items.is_empty() && (!is_web || m.html_preview_mode != 2) {
                    if m.ac_selected >= ac_items.len() {
                        m.ac_selected = 0;
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                        m.ac_selected = (m.ac_selected + 1) % ac_items.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                        m.ac_selected = (m.ac_selected + ac_items.len() - 1) % ac_items.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Tab)) {
                        ac_accept = ac_items.get(m.ac_selected).cloned();
                    }

                    egui::Frame::none()
                        .fill(Color32::from_rgb(35, 39, 46))
                        .inner_margin(Margin::symmetric(10.0, 3.0))
                        .stroke(Stroke::new(1.0_f32, ACCENT_BLUE))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                ui.label(RichText::new("Tab / ↑↓:").size(11.0).color(ACCENT_BLUE));
                                for (i, item) in ac_items.iter().enumerate() {
                                    let selected = i == m.ac_selected;
                                    let btn = egui::Button::new(
                                        RichText::new(item).size(11.5).color(if selected { Color32::WHITE } else { TEXT_BRIGHT }),
                                    )
                                    .fill(if selected { BG_BUTTON_BLUE } else { Color32::from_rgb(45, 48, 55) });
                                    if ui.add(btn).clicked() {
                                        ac_accept = Some(item.clone());
                                    }
                                }
                            });
                        });
                }
                if let Some(chosen) = ac_accept {
                    m.undo_stack.push(tab.content.clone());
                    m.redo_stack.clear();
                    if tab.content.ends_with(&ac_prefix) {
                        let new_len = tab.content.len() - ac_prefix.len();
                        tab.content.truncate(new_len);
                    }
                    tab.content.push_str(&chosen);
                    tab.sync_rope();
                }

                // 4b. Split-Editor-Steuerung (2 Dateien nebeneinander)
                ui.horizontal(|ui| {
                    let split_active = m.split_tab.is_some();
                    if ui
                        .small_button(if split_active { m.strings.tr("✕ Close Split", "✕ Split schließen") } else { m.strings.tr("◫ Split Editor", "◫ Split-Editor") })
                        .on_hover_text(m.strings.tr("Show a second file side by side", "Zweite Datei rechts daneben anzeigen"))
                        .clicked()
                    {
                        if split_active {
                            m.split_tab = None;
                        } else if split_tab_titles.len() > 1 {
                            m.split_tab = Some((m.active_tab + 1) % split_tab_titles.len());
                        } else {
                            m.split_tab = Some(m.active_tab);
                        }
                    }
                    ui.separator();
                    ui.checkbox(&mut m.auto_save, RichText::new("Auto-Save").size(11.0).color(TEXT_MUTED))
                        .on_hover_text(m.strings.tr("Automatically save changes to disk", "Änderungen automatisch in die Datei schreiben"));
                    if let Some(s_idx) = m.split_tab {
                        if split_tab_titles.len() > 1 {
                            let cur_title = split_tab_titles
                                .iter()
                                .find(|(i, _)| *i == s_idx)
                                .map(|(_, title)| title.clone())
                                .unwrap_or_else(|| "Tab".into());
                            egui::ComboBox::from_id_salt("split_tab_combo")
                                .selected_text(format!("Rechts: {}", cur_title))
                                .show_ui(ui, |ui| {
                                    for (i, title) in &split_tab_titles {
                                        ui.selectable_value(&mut m.split_tab, Some(*i), title);
                                    }
                                });
                        }
                    }
                });

                // 5. Editor mit ZEILENNUMMERN-SPALTE + Syntax-Highlighting
                let mode = if is_web { m.html_preview_mode } else { 0 };
                egui::Frame::none()
                    .fill(BG_EDITOR)
                    .inner_margin(Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                            let mut job = crate::highlight::highlight_to_layout_job(string, &fname, 13.5);
                            job.wrap.max_width = wrap_width;
                            ui.fonts(|f| f.layout_job(job))
                        };

                        match mode {
                            0 => {
                                egui::ScrollArea::both().show(ui, |ui| {
                                    ui.horizontal_top(|ui| {
                                        // Interaktive Gutter-Spalte: Breakpoints + Git-Diff-Balken + Zeilennummern
                                        let line_count = tab.content.lines().count().max(1);
                                        let file_path_opt = tab.path.clone();
                                        let git_diff_map = file_path_opt
                                            .as_deref()
                                            .map(crate::git::diff_lines)
                                            .unwrap_or_default();

                                        ui.vertical(|ui| {
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            let font = egui::FontId::monospace(13.5);
                                            let row_h = ui.fonts(|f| f.row_height(&font));
                                            for n in 1..=line_count {
                                                let has_bp = file_path_opt
                                                    .as_deref()
                                                    .map(|p| m.debug.has_breakpoint(p, n))
                                                    .unwrap_or(false);
                                                let is_cur = file_path_opt
                                                    .as_ref()
                                                    .and_then(|p| m.debug.current_line.as_ref().map(|(cp, cl)| cp == p && *cl == n))
                                                    .unwrap_or(false);

                                                let (rect, resp) = ui.allocate_exact_size(
                                                    egui::vec2(52.0, row_h),
                                                    egui::Sense::click(),
                                                );
                                                if resp.hovered() {
                                                    ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(42, 46, 54));
                                                }
                                                if is_cur {
                                                    ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(55, 148, 255, 45));
                                                }
                                                let diag_prefix = format!("Zeile {}:", n);
                                                let diag_msg = m.lsp.diagnostics.iter().find(|d| d.starts_with(&diag_prefix));
                                                // Breakpoint-Punkt oder LSP-Diagnostic-Marker
                                                if has_bp {
                                                    ui.painter().circle_filled(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        4.5,
                                                        Color32::from_rgb(229, 83, 75),
                                                    );
                                                } else if diag_msg.is_some() {
                                                    ui.painter().text(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        egui::Align2::CENTER_CENTER,
                                                        "⚠",
                                                        egui::FontId::monospace(10.0),
                                                        Color32::from_rgb(229, 192, 123),
                                                    );
                                                } else if is_cur {
                                                    ui.painter().text(
                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                        egui::Align2::CENTER_CENTER,
                                                        "▶",
                                                        egui::FontId::monospace(10.0),
                                                        ACCENT_BLUE,
                                                    );
                                                }
                                                // Zeilennummer
                                                ui.painter().text(
                                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                                    egui::Align2::RIGHT_CENTER,
                                                    format!("{}", n),
                                                    font.clone(),
                                                    if is_cur { TEXT_BRIGHT } else { TEXT_MUTED },
                                                );
                                                // Exakter Git-Diff-Balken am rechten Rand (A=Grün, M=Blau, D=Rot)
                                                if let Some(kind) = git_diff_map.get(&n) {
                                                    let diff_color = match kind {
                                                        'A' => Color32::from_rgb(115, 201, 145),
                                                        'D' => Color32::from_rgb(229, 83, 75),
                                                        _ => ACCENT_BLUE,
                                                    };
                                                    let bar = egui::Rect::from_min_max(
                                                        egui::pos2(rect.right() - 3.0, rect.top() + 1.0),
                                                        egui::pos2(rect.right() - 1.0, rect.bottom() - 1.0),
                                                    );
                                                    ui.painter().rect_filled(bar, 0.0, diff_color);
                                                }
                                                if let Some(msg) = diag_msg {
                                                    resp.on_hover_text(msg);
                                                } else if resp.clicked() {
                                                    if let Some(p) = file_path_opt.as_deref() {
                                                        m.debug.toggle_breakpoint(p, n);
                                                    }
                                                }
                                            }
                                        });
                                        ui.add_space(6.0);
                                        let before = tab.content.clone();
                                        let r = ui.add_sized(
                                            ui.available_size(),
                                            egui::TextEdit::multiline(&mut tab.content)
                                                .font(egui::FontId::monospace(13.5))
                                                .frame(false)
                                                .code_editor()
                                                .lock_focus(true)
                                                .layouter(&mut layouter),
                                        );
                                        if r.changed() {
                                            m.undo_stack.push(before);
                                            if m.undo_stack.len() > 100 {
                                                m.undo_stack.remove(0);
                                            }
                                            m.redo_stack.clear();
                                            tab.sync_rope();
                                            if m.auto_save {
                                                if let Some(p) = tab.path.as_deref() {
                                                    let _ = std::fs::write(p, &tab.content);
                                                }
                                            }
                                        }
                                    });
                                });
                                // Rechte Split-Editor-Spalte, falls aktiviert
                                if let Some(split_tab_data) = split_tab_opt.as_deref_mut() {
                                            ui.separator();
                                            let s_fname = split_tab_data
                                                .path
                                                .as_ref()
                                                .and_then(|p| p.file_name())
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_else(|| split_tab_data.title.clone());
                                            let mut s_layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                                let mut job = crate::highlight::highlight_to_layout_job(string, &s_fname, 13.5);
                                                job.wrap.max_width = wrap_width;
                                                ui.fonts(|f| f.layout_job(job))
                                            };
                                            egui::ScrollArea::both()
                                                .id_salt("split_editor_scroll")
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(format!("◫ {}", s_fname))
                                                            .size(11.0)
                                                            .color(ACCENT_BLUE),
                                                    );
                                                    let sr = ui.add_sized(
                                                        ui.available_size(),
                                                        egui::TextEdit::multiline(&mut split_tab_data.content)
                                                            .font(egui::FontId::monospace(13.5))
                                                            .frame(false)
                                                            .code_editor()
                                                            .layouter(&mut s_layouter),
                                                    );
                                                    if sr.changed() {
                                                        split_tab_data.sync_rope();
                                                    }
                                                });
                                }
                            }
                            1 => {
                                ui.columns(2, |cols| {
                                    egui::ScrollArea::both().id_salt("split_code").show(&mut cols[0], |ui| {
                                        let r = ui.add_sized(
                                            ui.available_size(),
                                            egui::TextEdit::multiline(&mut tab.content)
                                                .font(egui::FontId::monospace(13.5))
                                                .frame(false)
                                                .code_editor()
                                                .layouter(&mut layouter),
                                        );
                                        if r.changed() {
                                            tab.sync_rope();
                                        }
                                    });
                                    egui::ScrollArea::vertical().id_salt("split_prev").show(&mut cols[1], |ui| {
                                        ui.label(RichText::new("Live-Vorschau (Text-Extrakt)").color(ACCENT_BLUE).strong());
                                        ui.separator();
                                        let mut in_tag = false;
                                        let mut plain = String::new();
                                        for ch in tab.content.chars() {
                                            match ch {
                                                '<' => in_tag = true,
                                                '>' => { in_tag = false; plain.push(' '); }
                                                _ if !in_tag => plain.push(ch),
                                                _ => {}
                                            }
                                        }
                                        ui.label(RichText::new(plain.trim()).size(18.0).color(Color32::WHITE));
                                    });
                                });
                            }
                            _ => {
                                egui::ScrollArea::vertical().id_salt("full_prev").show(ui, |ui| {
                                    ui.label(RichText::new(m.strings.tr("Preview (use 'Open in Browser' for CSS/JS)", "Vorschau (für CSS/JS 'Im Browser öffnen' nutzen)")).color(TEXT_MUTED).size(11.5));
                                    ui.separator();
                                    let mut in_tag = false;
                                    let mut plain = String::new();
                                    for ch in tab.content.chars() {
                                        match ch {
                                            '<' => in_tag = true,
                                            '>' => { in_tag = false; plain.push(' '); }
                                            _ if !in_tag => plain.push(ch),
                                            _ => {}
                                        }
                                    }
                                    ui.label(RichText::new(plain.trim()).size(22.0).color(Color32::WHITE));
                                });
                            }
                        }
                    });
            }
        }

    });

}
