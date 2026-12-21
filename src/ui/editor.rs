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
        let close_idx: Option<usize> = None;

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
            // Schlanke Tab-Leiste auch auf der Willkommensseite anzeigen
            egui::Frame::none()
                .fill(BG_CHROME)
                .stroke(Stroke::new(1.0_f32, BORDER))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        if m.show_welcome_tab {
                            let w_frame = egui::Frame::none()
                                .fill(BG_EDITOR)
                                .inner_margin(Margin::symmetric(12.0, 7.0))
                                .stroke(Stroke::new(1.0_f32, BORDER))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(m.strings.tr("Welcome", "Willkommen")).color(Color32::WHITE));
                                        ui.add_space(6.0);
                                        if ui
                                            .add(
                                                egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                    .sense(egui::Sense::click()),
                                            )
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text("Willkommen schließen")
                                            .clicked()
                                        {
                                            m.show_welcome_tab = false;
                                            m.welcome_active = false;
                                        }
                                    });
                                });
                            let wr = w_frame.response.rect;
                            ui.painter().line_segment(
                                [egui::pos2(wr.left(), wr.top()), egui::pos2(wr.right(), wr.top())],
                                egui::Stroke::new(2.0_f32, Color32::from_rgb(0, 122, 204)),
                            );
                        }
                        ui.add_space(6.0);
                        ui.menu_button(RichText::new("+").size(15.0).color(TEXT_MUTED), |ui| {
                            if ui.button("Neue unbenannte Textdatei").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                            if ui.button("Neues Markdowndokument").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                if let Some(t) = m.tabs.last_mut() {
                                    t.title = "Unbenannt.md".into();
                                }
                                m.welcome_active = false;
                                ui.close_menu();
                            }
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.0);
                            ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                                ui.checkbox(&mut m.auto_save, "Auto-Save");
                                ui.separator();
                                if ui.button(m.strings.close_saved()).clicked() {
                                    m.tabs.retain(|t| t.dirty);
                                    m.ensure_groups();
                                    ui.close_menu();
                                }
                                if ui.button(m.strings.close_all()).clicked() {
                                    m.tabs.clear();
                                    m.active_tab = 0;
                                    m.show_welcome_tab = false;
                                    m.welcome_active = false;
                                    m.ensure_groups();
                                    ui.close_menu();
                                }
                                if ui.button(m.strings.configure_editors()).clicked() {
                                    controller::open_doc_file(m, "agents.json");
                                    ui.close_menu();
                                }
                            });
                            let live_running = m.live_server.is_some();
                                                                        let live_label = if live_running {
                                                                            RichText::new("■ 8080").color(Color32::from_rgb(76, 209, 55))
                                                                        } else {
                                                                            RichText::new(m.strings.tr("▶ Live", "▶ Live")).color(TEXT_MUTED)
                                                                        };
                                                                        if ui
                                                                            .small_button(live_label)
                                                                            .on_hover_text(if live_running {
                                                                                m.strings.tr("Stop Live Server", m.strings.tr("Stop Live Server", "Live-Server stoppen"))
                                                                            } else {
                                                                                m.strings.tr("Start Live Server (PHP/Python) & open in browser", m.strings.tr("Start Live Server (PHP/Python) & open in browser", "Live-Server starten (PHP/Python) & im Browser öffnen"))
                                                                            })
                                                                            .clicked()
                                                                        {
                                                                            let cur_path = m.tabs.get(m.active_tab).and_then(|t| t.path.clone());
                                                                            controller::toggle_live_server(m, cur_path.as_deref());
                                                                        }
                                                                        if ui.small_button("||").on_hover_text("Editor rechts teilen").clicked() {
                                controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                m.welcome_active = false;
                            }
                        });
                    });
                });
            if m.show_welcome_tab {
                crate::ui::welcome::render(ui, m, ctx);
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.28);
                    ui.label(
                        RichText::new("</>")
                            .size(72.0)
                            .strong()
                            .color(Color32::from_rgb(55, 62, 74)),
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("CodeCraft")
                            .size(22.0)
                            .strong()
                            .color(Color32::from_rgb(90, 98, 112)),
                    );
                    ui.add_space(18.0);
                    ui.label(RichText::new("Neue Datei         Strg + N").monospace().size(12.5).color(TEXT_MUTED));
                    ui.label(RichText::new("Alle Befehle       Strg + Umschalt + P").monospace().size(12.5).color(TEXT_MUTED));
                    ui.label(RichText::new("Chat öffnen        Strg + Alt + I").monospace().size(12.5).color(TEXT_MUTED));
                });
            }
        } else if m.tabs.get(m.active_tab).is_some() {
            let _split_tab_titles: Vec<(usize, String)> = m
                .tabs
                .iter()
                .enumerate()
                .map(|(i, t)| (i, t.title.clone()))
                .collect();
            if let Some(req_left) = ui.ctx().data_mut(|d| d.remove_temp::<usize>(egui::Id::new("split_req_left_tab"))) {
                if req_left < m.tabs.len() {
                    m.active_tab = req_left;
                }
            }
            let active_idx = m.active_tab;
            let tab = &mut m.tabs[active_idx];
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

                // 4. Autovervollständigung mit Pfeiltasten & Tab-Übernahme
                let (ac_prefix, ac_items) = crate::autocomplete::suggest(&tab.content, &fname);
                let mut ac_accept: Option<String> = None;
                if !ac_items.is_empty() && (!is_web || m.html_preview_mode != 2) {
                    if m.ac_selected >= ac_items.len() {
                        m.ac_selected = 0;
                    }
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)) {
                        ac_accept = ac_items.get(m.ac_selected).cloned();
                    }

                    let ac_pos = ui
                        .ctx()
                        .data(|d| d.get_temp::<egui::Pos2>(egui::Id::new("ac_cursor_pos")))
                        .unwrap_or_else(|| egui::pos2(ui.available_rect_before_wrap().left() + 60.0, ui.available_rect_before_wrap().top() + 40.0));
                    egui::Area::new(egui::Id::new("ac_floating_popup"))
                        .fixed_pos(ac_pos)
                        .order(egui::Order::Foreground)
                        .interactable(false)
                        .show(ui.ctx(), |ui| {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(35, 39, 46))
                                .inner_margin(Margin::symmetric(10.0, 4.0))
                                .rounding(4.0)
                                .stroke(Stroke::new(1.0_f32, ACCENT_BLUE))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(m.strings.tr("-> Right:", "-> Rechts:")).size(11.0).color(ACCENT_BLUE));
                                        for (i, item) in ac_items.iter().enumerate() {
                                            let selected = i == m.ac_selected;
                                            let bg = if selected { BG_BUTTON_BLUE } else { Color32::from_rgb(45, 48, 55) };
                                            let fg = if selected { Color32::WHITE } else { TEXT_BRIGHT };
                                            let resp = ui.add(
                                                egui::Label::new(
                                                    RichText::new(format!(" {} ", item)).size(11.5).color(fg).background_color(bg),
                                                )
                                                .sense(egui::Sense::click()),
                                            );
                                            if resp.clicked() {
                                                ac_accept = Some(item.clone());
                                            }
                                        }
                                    });
                                });
                        });
                }
                if let Some(chosen) = ac_accept {
                    m.undo_stack.push(tab.content.clone());
                    m.redo_stack.clear();
                    let suffix = chosen.strip_prefix(&ac_prefix).unwrap_or(&chosen).to_string();
                    if !suffix.is_empty() {
                        ui.ctx().input_mut(|i| {
                            i.events.push(egui::Event::Text(suffix));
                        });
                    }
                    let editor_id = egui::Id::new("main_code_editor");
                    ui.ctx().memory_mut(|mem| mem.request_focus(editor_id));
                    ui.ctx().request_repaint();
                }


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
                                m.ensure_groups();

                                // Neu geöffnete Datei ggf. in die aktive Gruppe aufnehmen
                                if !m.tabs.is_empty() {
                                    let active_t = m.active_tab.min(m.tabs.len() - 1);
                                    let in_any = m.groups.iter().any(|g| g.tabs.contains(&active_t));
                                    if !in_any {
                                        let g = &mut m.groups[m.active_group];
                                        g.tabs.push(active_t);
                                        g.active_tab = g.tabs.len() - 1;
                                    }
                                }

                                let num_groups = m.groups.len();
                                let sep_w = 6.0_f32;
                                let total_w = ui.available_width();
                                let avail_h = ui.available_height().max(200.0);
                                let usable_w = (total_w - sep_w * (num_groups.saturating_sub(1) as f32)).max(150.0);
                                let sum_ratios: f32 = m.groups.iter().map(|g| g.width_ratio.max(0.1)).sum();

                                let mut pending_split: Option<usize> = None;
                                let mut pending_close_tab: Option<(usize, usize)> = None;
                                let mut pending_close_group: Option<usize> = None;
                                let mut pending_focus_group: Option<usize> = None;
                                let mut ratio_deltas: Vec<(usize, f32)> = Vec::new();

                                ui.horizontal_top(|ui| {
                                    for g_idx in 0..num_groups {
                                        let gw = (usable_w * (m.groups[g_idx].width_ratio.max(0.1) / sum_ratios)).max(120.0);
                                        let is_active_group = g_idx == m.active_group;

                                        ui.allocate_ui_with_layout(
                                            egui::vec2(gw, avail_h),
                                            egui::Layout::top_down(egui::Align::Min),
                                            |ui| {
                                                // --- Obere Registerleiste dieser Gruppe (im Original-CodeCraft-Stil) ---
                                                let header = egui::Frame::none()
                                                    .fill(BG_CHROME)
                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                    .show(ui, |ui| {
                                                        ui.horizontal(|ui| {
                                                            ui.spacing_mut().item_spacing.x = 0.0;
                                                            let group_tabs = m.groups[g_idx].tabs.clone();
                                                            let g_active_pos = m.groups[g_idx].active_tab;

                                                            if g_idx == 0 && m.show_welcome_tab {
                                                                let is_cur_w = m.welcome_active || m.tabs.is_empty();
                                                                let bg = if is_cur_w { BG_EDITOR } else { BG_CHROME };
                                                                let fg = if is_cur_w { Color32::WHITE } else { TEXT_MUTED };
                                                                egui::Frame::none()
                                                                    .fill(bg)
                                                                    .inner_margin(Margin::symmetric(12.0, 7.0))
                                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                                    .show(ui, |ui| {
                                                                        ui.horizontal(|ui| {
                                                                            let w_resp = ui
                                                                                .add(
                                                                                    egui::Label::new(
                                                                                        RichText::new(m.strings.tr("Welcome", "Willkommen")).color(fg),
                                                                                    )
                                                                                    .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                                            if w_resp.clicked() {
                                                                                m.welcome_active = true;
                                                                                pending_focus_group = Some(0);
                                                                            }
                                                                            ui.add_space(6.0);
                                                                            if ui
                                                                                .add(
                                                                                    egui::Label::new(RichText::new("×").size(15.5).color(TEXT_MUTED))
                                                                                        .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                                                .on_hover_text("Willkommen schließen")
                                                                                .clicked()
                                                                            {
                                                                                m.show_welcome_tab = false;
                                                                                m.welcome_active = false;
                                                                            }
                                                                        });
                                                                    });
                                                            }
                                                            for (pos, &t_idx) in group_tabs.iter().enumerate() {
                                                                let dirty_mark = if m.tabs.get(t_idx).map(|t| t.dirty).unwrap_or(false) { " *" } else { "" };
                                                                let title = m.tabs.get(t_idx).map(|t| format!("{}{}", t.title, dirty_mark)).unwrap_or_else(|| "Tab".into());
                                                                let is_cur = pos == g_active_pos && !(g_idx == 0 && m.welcome_active);
                                                                let bg = if is_cur { BG_EDITOR } else { BG_CHROME };
                                                                let fg = if is_cur { Color32::WHITE } else { TEXT_MUTED };

                                                                egui::Frame::none()
                                                                    .fill(bg)
                                                                    .inner_margin(Margin::symmetric(12.0, 7.0))
                                                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                                                    .show(ui, |ui| {
                                                                        ui.horizontal(|ui| {
                                                                            let tab_resp = ui
                                                                                .add(
                                                                                    egui::Label::new(RichText::new(title).color(fg))
                                                                                        .sense(egui::Sense::click()),
                                                                                )
                                                                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                                                                            if tab_resp.clicked() {
                                                                                m.groups[g_idx].active_tab = pos;
                                                                                pending_focus_group = Some(g_idx);
                                                                                m.active_tab = t_idx;
                                                                                m.welcome_active = false;
                                                                            }
                                                                            let is_web_tab = m.tabs.get(t_idx)
                                                                                .and_then(|t| t.path.as_ref())
                                                                                .and_then(|p| p.extension())
                                                                                .and_then(|e| e.to_str())
                                                                                .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                                .unwrap_or(false);
                                                                            tab_resp.context_menu(|ui| {
                                                                                if ui.button("Schließen (Strg+W)").clicked() {
                                                                                    pending_close_tab = Some((g_idx, pos));
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Andere schließen").clicked() {
                                                                                    m.groups[g_idx].tabs = vec![t_idx];
                                                                                    m.groups[g_idx].active_tab = 0;
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Rechts schließen").clicked() {
                                                                                    m.groups[g_idx].tabs.truncate(pos + 1);
                                                                                    if m.groups[g_idx].active_tab > pos {
                                                                                        m.groups[g_idx].active_tab = pos;
                                                                                    }
                                                                                    ui.close_menu();
                                                                                }
                                                                                ui.separator();
                                                                                if ui.button("Gespeicherte schließen (Strg+K U)").clicked() {
                                                                                    m.tabs.retain(|t| t.dirty);
                                                                                    m.ensure_groups();
                                                                                    ui.close_menu();
                                                                                }
                                                                                if ui.button("Alle schließen (Strg+K W)").clicked() {
                                                                                    m.tabs.clear();
                                                                                    m.active_tab = 0;
                                                                                    m.groups = vec![crate::model::EditorGroup { tabs: vec![], active_tab: 0, width_ratio: 1.0 }];
                                                                                    m.active_group = 0;
                                                                                    ui.close_menu();
                                                                                }
                                                                                if let Some(path) = m.tabs.get(t_idx).and_then(|t| t.path.clone()) {
                                                                                    ui.separator();
                                                                                    if ui.button("Pfad kopieren").clicked() {
                                                                                        ui.output_mut(|o| o.copied_text = path.display().to_string());
                                                                                        ui.close_menu();
                                                                                    }
                                                                                    if is_web_tab {
                                                                                        ui.separator();
                                                                                        if ui.button("🌐 Im Browser öffnen").clicked() {
                                                                                            controller::open_in_system_browser(&path);
                                                                                            ui.close_menu();
                                                                                        }
                                                                                    }
                                                                                }
                                                                                if let Some(path) = m.tabs.get(t_idx).and_then(|t| t.path.clone()) {
                                                                                    if ui.button(m.strings.tr("Open Parent Folder", "Übergeordneten Ordner öffnen")).clicked() {
                                                                                        if let Some(parent) = path.parent() {
                                                                                            controller::open_in_system_browser(parent);
                                                                                        }
                                                                                        ui.close_menu();
                                                                                    }
                                                                                    if ui.button(m.strings.tr("Add File to Chat", "Datei zum Chat hinzufügen")).clicked() {
                                                                                        m.show_right_chat = true;
                                                                                        if !m.chat_input.is_empty() {
                                                                                            m.chat_input.push(' ');
                                                                                        }
                                                                                        m.chat_input.push_str(&format!("@{}", path.display()));
                                                                                        ui.close_menu();
                                                                                    }
                                                                                }
                                                                                ui.separator();
                                                                                if ui.button("Rechts teilen").clicked() {
                                                                                    pending_split = Some(g_idx);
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
                                                                                .on_hover_text("Register schließen")
                                                                                .clicked()
                                                                            {
                                                                                pending_close_tab = Some((g_idx, pos));
                                                                            }
                                                                        });
                                                                    });
                                                            }

                                                            ui.add_space(6.0);
                                                            ui.menu_button(RichText::new("+").size(15.0).color(TEXT_MUTED), |ui| {
                                                                if ui.button("Neue unbenannte Textdatei").clicked() {
                                                                    controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                                                    ui.close_menu();
                                                                }
                                                                if ui.button("Neues Markdowndokument").clicked() {
                                                                    controller::execute_command(m, Command::NewTab, ctx); m.ensure_groups();
                                                                    if let Some(t) = m.tabs.last_mut() {
                                                                        t.title = "Unbenannt.md".into();
                                                                    }
                                                                    ui.close_menu();
                                                                }
                                                                if ui.button("Neuer integrierter Browser").clicked() {
                                                                    let _ = std::process::Command::new("xdg-open").arg("http://localhost:8000").spawn();
                                                                    ui.close_menu();
                                                                }
                                                            });
                                                            // Rechts: Split-Button (||) + Drei-Punkte-Menü (...)
                                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                ui.add_space(6.0);
                                                                ui.menu_button(RichText::new("…").size(16.0).color(TEXT_MUTED), |ui| {
                                                                    if ui.button("Rechts teilen").clicked() {
                                                                        pending_split = Some(g_idx);
                                                                        ui.close_menu();
                                                                    }
                                                                    ui.separator();
                                                                    ui.checkbox(&mut m.auto_save, "Auto-Save");
                                                                    if let Some(&t_idx_m) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                                        let is_web = m.tabs.get(t_idx_m)
                                                                            .and_then(|t| t.path.as_ref())
                                                                            .and_then(|p| p.extension())
                                                                            .and_then(|e| e.to_str())
                                                                            .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                            .unwrap_or(false);
                                                                        if is_web {
                                                                            ui.separator();
                                                                            if ui.button("Ansicht: Code").clicked() {
                                                                                m.html_preview_mode = 0;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Ansicht: Split").clicked() {
                                                                                m.html_preview_mode = 1;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Ansicht: Vorschau").clicked() {
                                                                                m.html_preview_mode = 2;
                                                                                ui.close_menu();
                                                                            }
                                                                            if ui.button("Im Browser öffnen").clicked() {
                                                                                if let Some(path) = m.tabs.get(t_idx_m).and_then(|t| t.path.clone()) {
                                                                                    controller::open_in_system_browser(&path);
                                                                                }
                                                                                ui.close_menu();
                                                                            }
                                                                        }
                                                                    }
                                                                    ui.separator();
                                                                    if ui.button(m.strings.close_saved()).clicked() {
                                                                        m.tabs.retain(|t| t.dirty);
                                                                        m.ensure_groups();
                                                                        ui.close_menu();
                                                                    }
                                                                    if ui.button(m.strings.close_all()).clicked() {
                                                                        m.tabs.clear();
                                                                        m.active_tab = 0;
                                                                        m.show_welcome_tab = false;
                                                                        m.welcome_active = false;
                                                                        m.ensure_groups();
                                                                        ui.close_menu();
                                                                    }
                                                                    if ui.button(m.strings.configure_editors()).clicked() {
                                                                        controller::open_doc_file(m, "agents.json");
                                                                        ui.close_menu();
                                                                    }
                                                                    if num_groups > 1 {
                                                                        ui.separator();
                                                                        if ui.button("Gruppe schließen").clicked() {
                                                                            pending_close_group = Some(g_idx);
                                                                            ui.close_menu();
                                                                        }
                                                                    }
                                                                });
                                                                if ui.small_button("||").on_hover_text("Editor rechts teilen").clicked() {
                                                                    pending_split = Some(g_idx);
                                                                }
                                                                if let Some(&t_idx_w) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                                    let is_web_w = m.tabs.get(t_idx_w)
                                                                        .and_then(|t| t.path.as_ref())
                                                                        .and_then(|p| p.extension())
                                                                        .and_then(|e| e.to_str())
                                                                        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "php" | "svg"))
                                                                        .unwrap_or(false);
                                                                    if is_web_w && ui.small_button("🌐").on_hover_text("Im Browser öffnen").clicked() {
                                                                        if let Some(path) = m.tabs.get(t_idx_w).and_then(|t| t.path.clone()) {
                                                                            controller::open_in_system_browser(&path);
                                                                        }
                                                                    }
                                                                }
                                                            });
                                                        });
                                                    });

                                                if is_active_group {
                                                    let r = header.response.rect;
                                                    ui.painter().line_segment(
                                                        [egui::pos2(r.left(), r.top()), egui::pos2(r.right(), r.top())],
                                                        Stroke::new(2.0_f32, ACCENT_BLUE),
                                                    );
                                                }
                                                if header.response.clicked() {
                                                    pending_focus_group = Some(g_idx);
                                                }

                                                // --- Schmale Breadcrumb-Zeile (wie in VS Code) ---
                                                if let Some(&b_idx) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                    if let Some(b_path) = m.tabs.get(b_idx).and_then(|t| t.path.as_ref()) {
                                                        let rel = m.workspace_root.as_ref()
                                                            .and_then(|root| b_path.strip_prefix(root).ok())
                                                            .unwrap_or(b_path);
                                                        let crumbs = rel.to_string_lossy().replace('/', "  ›  ");
                                                        egui::Frame::none()
                                                            .fill(BG_EDITOR)
                                                            .inner_margin(Margin::symmetric(12.0, 2.5))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(crumbs).size(11.0).color(TEXT_MUTED));
                                                            });
                                                    }
                                                }
                                                // --- Editor-Inhalt dieser Gruppe (Gutter + TextEdit) ---
                                                if m.groups[g_idx].tabs.is_empty() && !(g_idx == 0 && m.show_welcome_tab) {
                                                    ui.vertical_centered(|ui| {
                                                        ui.add_space(avail_h * 0.28);
                                                        ui.label(
                                                            RichText::new("</>")
                                                                .size(72.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(55, 62, 74)),
                                                        );
                                                        ui.add_space(8.0);
                                                        ui.label(
                                                            RichText::new("CodeCraft")
                                                                .size(22.0)
                                                                .strong()
                                                                .color(Color32::from_rgb(90, 98, 112)),
                                                        );
                                                        ui.add_space(18.0);
                                                        ui.label(RichText::new("Neue Datei         Strg + N").monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new("Alle Befehle       Strg + Umschalt + P").monospace().size(12.5).color(TEXT_MUTED));
                                                        ui.label(RichText::new("Chat öffnen        Strg + Alt + I").monospace().size(12.5).color(TEXT_MUTED));
                                                    });
                                                }
                                                if let Some(&t_idx) = m.groups[g_idx].tabs.get(m.groups[g_idx].active_tab) {
                                                    if let Some(tab) = m.tabs.get_mut(t_idx) {
                                                        let g_fname = tab
                                                            .path
                                                            .as_ref()
                                                            .and_then(|p| p.file_name())
                                                            .map(|n| n.to_string_lossy().to_string())
                                                            .unwrap_or_else(|| tab.title.clone());
                                                        let g_word_wrap = m.word_wrap;
                                                        let mut g_layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
                                                            let mut job = crate::highlight::highlight_to_layout_job(string, &g_fname, 13.5);
                                                            job.wrap.max_width = if g_word_wrap { wrap_width } else { f32::INFINITY };
                                                            ui.fonts(|f| f.layout_job(job))
                                                        };

                                                        egui::ScrollArea::both()
                                                            .id_salt(("group_scroll", g_idx))
                                                            .auto_shrink([false, false])
                                                            .show(ui, |ui| {
                                                                ui.horizontal_top(|ui| {
                                                                    let line_count = tab.content.lines().count().max(1);
                                                                    let git_diffs = tab.path.as_ref().map(|p| crate::git::diff_lines(p)).unwrap_or_default();
                                                                    if let (Some(tp), Some(ws)) = (tab.path.as_ref(), m.workspace_root.as_ref()) {
                                                                        m.lsp.start_for_file(tp, ws);
                                                                    }
                                                                    m.lsp.poll();
                                                                    let lsp_diag_lines: std::collections::HashMap<usize, String> = m.lsp.diagnostics
                                                                        .iter()
                                                                        .filter_map(|d| {
                                                                            let rest = d.strip_prefix("Zeile ").or_else(|| d.strip_prefix("Line "))?;
                                                                            let (num_s, msg) = rest.split_once(':')?;
                                                                            Some((num_s.trim().parse::<usize>().ok()?, msg.trim().to_string()))
                                                                        })
                                                                        .collect();
                                                                    ui.vertical(|ui| {
                                                                        ui.spacing_mut().item_spacing.y = 0.0;
                                                                        let font = egui::FontId::monospace(13.5);
                                                                        let row_h = ui.fonts(|f| f.row_height(&font));
                                                                        for n in 1..=line_count {
                                                                            let (rect, gutter_resp) = ui.allocate_exact_size(
                                                                                egui::vec2(58.0, row_h),
                                                                                egui::Sense::click(),
                                                                            );
                                                                            if let Some(tp) = tab.path.as_ref() {
                                                                                let has_bp = m.debug.has_breakpoint(tp, n);
                                                                                if gutter_resp.clicked() {
                                                                                    m.debug.toggle_breakpoint(tp, n);
                                                                                }
                                                                                if has_bp {
                                                                                    ui.painter().circle_filled(
                                                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                                                        4.5,
                                                                                        Color32::from_rgb(229, 20, 0),
                                                                                    );
                                                                                } else if gutter_resp.hovered() {
                                                                                    ui.painter().circle_filled(
                                                                                        egui::pos2(rect.left() + 8.0, rect.center().y),
                                                                                        4.0,
                                                                                        Color32::from_rgba_unmultiplied(229, 20, 0, 90),
                                                                                    );
                                                                                }
                                                                            }
                                                                            if let Some(diag_msg) = lsp_diag_lines.get(&n) {
                                                                                let err_bar = egui::Rect::from_min_max(
                                                                                    egui::pos2(rect.left() + 15.0, rect.top() + 2.0),
                                                                                    egui::pos2(rect.left() + 17.5, rect.bottom() - 2.0),
                                                                                );
                                                                                ui.painter().rect_filled(err_bar, 0.0, Color32::from_rgb(248, 81, 73));
                                                                                gutter_resp.on_hover_text(diag_msg);
                                                                            }
                                                                            if let Some(kind) = git_diffs.get(&n) {
                                                                                let bar_color = match kind {
                                                                                    '+' => Color32::from_rgb(46, 160, 67),
                                                                                    '-' => Color32::from_rgb(248, 81, 73),
                                                                                    _ => Color32::from_rgb(0, 122, 204),
                                                                                };
                                                                                let bar = egui::Rect::from_min_max(
                                                                                    egui::pos2(rect.right() - 3.5, rect.top() + 1.0),
                                                                                    egui::pos2(rect.right() - 0.5, rect.bottom() - 1.0),
                                                                                );
                                                                                ui.painter().rect_filled(bar, 0.0, bar_color);
                                                                            }
                                                                            ui.painter().text(
                                                                                egui::pos2(rect.right() - 8.0, rect.center().y),
                                                                                egui::Align2::RIGHT_CENTER,
                                                                                format!("{}", n),
                                                                                font.clone(),
                                                                                Color32::from_rgb(110, 118, 129),
                                                                            );
                                                                        }
                                                                    });
                                                                    ui.add_space(4.0);
                                                                    let te_output = egui::TextEdit::multiline(&mut tab.content)
                                                                        .id(egui::Id::new(("group_editor", g_idx, t_idx)))
                                                                        .desired_width((gw - 58.0).max(120.0))
                                                                        .min_size(egui::vec2((gw - 58.0).max(120.0), avail_h))
                                                                        .font(egui::FontId::monospace(13.5))
                                                                        .frame(false)
                                                                        .code_editor()
                                                                        .layouter(&mut g_layouter)
                                                                        .show(ui);
                                                                    if let Some(cr) = te_output.cursor_range {
                                                                        let (ln, col) = crate::completions::cursor_line_col(&tab.content, cr.primary.ccursor.index);
                                                                        m.editor_cursor_line = ln;
                                                                        m.editor_cursor_col = col;
                                                                    }
                                                                    let ac_lang = crate::completions::detect_language(
                                                                        m.status_language_override.as_deref(),
                                                                        tab.path.as_deref(),
                                                                        &tab.title,
                                                                    );
                                                                    let lsp_items = if m.status_autocomplete && te_output.response.has_focus() {
                                                                        m.lsp.sync_and_complete(
                                                                            ui.ctx(),
                                                                            &ac_lang,
                                                                            m.workspace_root.as_deref(),
                                                                            tab.path.as_deref(),
                                                                            &tab.content,
                                                                            m.editor_cursor_line,
                                                                            m.editor_cursor_col,
                                                                            true,
                                                                        )
                                                                    } else {
                                                                        Vec::new()
                                                                    };
                                                                    if crate::completions::render_autocomplete(
                                                                        ui.ctx(),
                                                                        &te_output,
                                                                        &mut tab.content,
                                                                        &ac_lang,
                                                                        m.status_autocomplete,
                                                                        &mut m.autocomplete_selected,
                                                                        &mut m.autocomplete_dismissed_prefix,
                                                                        &lsp_items,
                                                                    ) {
                                                                                                                                                tab.dirty = true;
                                                                    }
                                                                    if crate::editor_actions::handle_editor_enhancements(
                                                                        ui.ctx(),
                                                                        &te_output,
                                                                        &mut tab.content,
                                                                        &ac_lang,
                                                                    ) {
                                                                        
                                                                        tab.dirty = true;
                                                                    }
                                                                    let inline_diags = m.lsp.diagnostics_for_file(tab.path.as_deref());
                                                                    crate::editor_actions::render_inline_error_lens(ui, &te_output, &inline_diags);
                                                                    if te_output.response.has_focus() {
                                                                        if ui.ctx().input(|i| i.modifiers.alt && i.key_pressed(egui::Key::K)) {
                                                                            m.lsp.request_hover(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        } else if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                                                                            m.lsp.clear_hover(&ac_lang);
                                                                        }
                                                                        if ui.ctx().input(|i| i.key_pressed(egui::Key::F12)) {
                                                                            m.lsp.request_definition(
                                                                                ui.ctx(),
                                                                                &ac_lang,
                                                                                m.workspace_root.as_deref(),
                                                                                tab.path.as_deref(),
                                                                                m.editor_cursor_line,
                                                                                m.editor_cursor_col,
                                                                            );
                                                                        }
                                                                        let htxt = m.lsp.current_hover(&ac_lang);
                                                                        crate::editor_actions::render_hover_popup(ui.ctx(), &te_output, htxt.as_deref());
                                                                    }
                                                                    if let Some((def_path, def_ln, def_col)) = m.lsp.take_definition(&ac_lang) {
                                                                        m.pending_jump = Some((def_path, def_ln, def_col));
                                                                    }
                                                                    if let Some((ref jp, jln, jcol)) = m.pending_jump.clone() {
                                                                        if tab.path.as_ref() == Some(jp) {
                                                                            let cidx = crate::workspace_tools::line_col_to_char_idx(&tab.content, jln, jcol);
                                                                            let mut st = te_output.state.clone();
                                                                            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(cidx))));
                                                                            st.store(ui.ctx(), te_output.response.id);
                                                                            ui.ctx().memory_mut(|mem| mem.request_focus(te_output.response.id));
                                                                            m.editor_cursor_line = jln;
                                                                            m.editor_cursor_col = jcol;
                                                                            m.pending_jump = None;
                                                                        }
                                                                    }
                                                                    let resp = te_output.response;
                                                                    if resp.has_focus() || resp.clicked() {
                                                                        pending_focus_group = Some(g_idx);
                                                                        m.active_tab = t_idx;
                                                                    }
                                                                    if resp.changed() {
                                                                        tab.sync_rope();
                                                                        if let Some(st) = egui::text_edit::TextEditState::load(
                                                                            ui.ctx(),
                                                                            egui::Id::new(("group_editor", g_idx, t_idx)),
                                                                        ) {
                                                                            if let Some(r) = st.cursor.char_range() {
                                                                                m.last_edit_location = Some((t_idx, r.primary.index));
                                                                            }
                                                                        }
                                                                    }
                                                                });
                                                            });
                                                    }
                                                }
                                            },
                                        );

                                        // Ziehbare Trennlinie zwischen Gruppe g_idx und g_idx + 1
                                        if g_idx + 1 < num_groups {
                                            let (sep_rect, sep_resp) = ui.allocate_exact_size(
                                                egui::vec2(sep_w, avail_h),
                                                egui::Sense::drag(),
                                            );
                                            let sep_color = if sep_resp.hovered() || sep_resp.dragged() {
                                                ACCENT_BLUE
                                            } else {
                                                Color32::from_rgb(60, 64, 72)
                                            };
                                            ui.painter().rect_filled(
                                                egui::Rect::from_center_size(sep_rect.center(), egui::vec2(2.0, avail_h)),
                                                0.0,
                                                sep_color,
                                            );
                                            if sep_resp.hovered() || sep_resp.dragged() {
                                                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                                            }
                                            if sep_resp.dragged() {
                                                ratio_deltas.push((g_idx, sep_resp.drag_delta().x));
                                            }
                                        }
                                    }
                                });

                                if let Some(g_idx) = pending_focus_group {
                                    m.active_group = g_idx;
                                }
                                for (g_idx, dx) in ratio_deltas {
                                    let dr = (dx / usable_w) * sum_ratios;
                                    if g_idx + 1 < m.groups.len() {
                                        let a = (m.groups[g_idx].width_ratio + dr).max(0.15);
                                        let b = (m.groups[g_idx + 1].width_ratio - dr).max(0.15);
                                        m.groups[g_idx].width_ratio = a;
                                        m.groups[g_idx + 1].width_ratio = b;
                                    }
                                }
                                if let Some(g_idx) = pending_split {
                                    m.split_group_right(g_idx);
                                }
                                if let Some((g_idx, pos)) = pending_close_tab {
                                    m.close_tab_in_group(g_idx, pos);
                                }
                                if let Some(g_idx) = pending_close_group {
                                    if m.groups.len() > 1 {
                                        m.groups.remove(g_idx);
                                        m.ensure_groups();
                                    }
                                }
                            }
                            1 => {
                                let tab = &mut m.tabs[active_idx];
                                ui.columns(2, |cols| {
                                    egui::ScrollArea::both().id_salt("split_code").show(&mut cols[0], |ui| {
                                        let avail_sz = ui.available_size();
                                        let te_output = egui::TextEdit::multiline(&mut tab.content)
                                            .desired_width(avail_sz.x)
                                            .min_size(avail_sz)
                                            .font(egui::FontId::monospace(13.5))
                                            .frame(false)
                                            .code_editor()
                                            .layouter(&mut layouter)
                                            .show(ui);
                                        if let Some(cr) = te_output.cursor_range {
                                            let (ln, col) = crate::completions::cursor_line_col(&tab.content, cr.primary.ccursor.index);
                                            m.editor_cursor_line = ln;
                                            m.editor_cursor_col = col;
                                        }
                                        let ac_lang = crate::completions::detect_language(
                                            m.status_language_override.as_deref(),
                                            tab.path.as_deref(),
                                            &tab.title,
                                        );
                                        let lsp_items = if m.status_autocomplete && te_output.response.has_focus() {
                                            m.lsp.sync_and_complete(
                                                ui.ctx(),
                                                &ac_lang,
                                                m.workspace_root.as_deref(),
                                                tab.path.as_deref(),
                                                &tab.content,
                                                m.editor_cursor_line,
                                                m.editor_cursor_col,
                                                true,
                                            )
                                        } else {
                                            Vec::new()
                                        };
                                        if crate::completions::render_autocomplete(
                                            ui.ctx(),
                                            &te_output,
                                            &mut tab.content,
                                            &ac_lang,
                                            m.status_autocomplete,
                                            &mut m.autocomplete_selected,
                                            &mut m.autocomplete_dismissed_prefix,
                                            &lsp_items,
                                        ) {
                                                                                        tab.dirty = true;
                                        }
                                        if crate::editor_actions::handle_editor_enhancements(
                                            ui.ctx(),
                                            &te_output,
                                            &mut tab.content,
                                            &ac_lang,
                                        ) {
                                            
                                            tab.dirty = true;
                                        }
                                        let inline_diags = m.lsp.diagnostics_for_file(tab.path.as_deref());
                                        crate::editor_actions::render_inline_error_lens(ui, &te_output, &inline_diags);
                                        let r = te_output.response;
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
                                    let tab = &m.tabs[active_idx];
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
