use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::controller;
use crate::model::CodeCraftModel;


#[allow(unused_variables)]
pub(super) fn render_extensions(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
                    ui.set_max_width(ui.available_width());
                    let panel_w = ui.available_width().max(150.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        ui.label(
                            RichText::new(m.strings.tr("EXTENSIONS", "ERWEITERUNGEN"))
                                .size(11.5)
                                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                                .strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            let ext_menu_id = ui.make_persistent_id("cc_ext_more_menu");
                            let more_resp = crate::ui::theme::chrome_dots_button(
                                ui,
                                m.strings.tr("More Extension Actions", "Weitere Erweiterungs-Aktionen"),
                            );
                            if more_resp.clicked() {
                                ui.memory_mut(|mem| mem.toggle_popup(ext_menu_id));
                            }
                            egui::popup_below_widget(
                                ui,
                                ext_menu_id,
                                &more_resp,
                                egui::PopupCloseBehavior::CloseOnClickOutside,
                                |ui| {
                                    crate::ui::theme::chrome_popup_style(ui);
                                    ui.set_min_width(210.0);
                                    if ui.button(m.strings.tr("Installed Plugins (@installed)", "Installierte Plugins (@installed)")).clicked() {
                                        m.ext_search_query = "@installed".to_string();
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    if ui.button(m.strings.tr("Browse Open VSX (@popular)", "Open VSX durchsuchen (@popular)")).clicked() {
                                        if m.ext_search_query.trim().eq_ignore_ascii_case("@installed")
                                            || m.ext_search_query.trim().is_empty()
                                        {
                                            m.ext_search_query = "@popular".to_string();
                                        }
                                        controller::search_openvsx(m);
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    if ui.button(m.strings.t("sidebar.ext.install_vsix")).clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter("Extension Package", &["vsix"])
                                            .pick_file()
                                        {
                                            controller::install_vsix_from_path(m, &path);
                                        }
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    ui.separator();
                                    if ui.button(m.strings.tr("Open CodeCraft Documentation", "CodeCraft-Dokumentation öffnen")).clicked() {
                                        m.show_docs_menu = !m.show_docs_menu;
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                },
                            );
                            if crate::ui::theme::chrome_plus_button(
                                ui,
                                m.strings.tr("Create local CodeCraft plugin", "Neues lokales CodeCraft-Plugin anlegen"),
                            )
                            .clicked()
                            {
                                let local_count = m.extensions.iter().filter(|e| e.id.starts_with("local.")).count() + 1;
                                m.new_ext_id = format!("codecraft-plugin-{}", local_count);
                                m.new_ext_name = format!("CodeCraft Plugin {}", local_count);
                                m.new_ext_kind = "snippet".to_string();
                                m.new_ext_desc = "Lokales CodeCraft-Plugin".to_string();
                                m.show_new_ext_dialog = true;
                            }
                            if crate::ui::theme::chrome_icon_button(
                                ui,
                                "↻",
                                false,
                                m.strings.tr("Refresh", "Aktualisieren"),
                            )
                            .clicked()
                            {
                                controller::search_openvsx(m);
                            }
                        });
                    });
                    ui.separator();

                    // Suchleiste für Open VSX mit @-Autovervollständigung (wie gewohnt)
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
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut m.ext_search_query)
                                .id_source("ext_search_input")
                                .hint_text(m.strings.tr("Search extensions (@...)", "Erweiterungen (@...)"))
                                .desired_width((panel_w - 98.0).max(40.0)),
                        );
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let btn = ui
                            .add_enabled(!m.ext_searching, egui::Button::new(m.strings.t("common.search")))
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
                                                .color(if is_sel { Color32::WHITE } else { crate::ui::theme::current(ui.ctx()).text_bright }),
                                        )
                                        .fill(bg)
                                        .frame(false)
                                        .min_size(egui::vec2(0.0, 20.0));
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
                        ui.label(RichText::new(m.strings.t("sidebar.ext.searching_openvsx")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                                let pal = crate::ui::theme::current(ui.ctx());
                                let border_col = if ext.installed {
                                    pal.accent.linear_multiply(0.65)
                                } else {
                                    pal.border
                                };

                                egui::Frame::none()
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(egui::Stroke::new(1.0_f32, border_col))
                                    .rounding(egui::Rounding::same(5.0))
                                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                                    .show(ui, |ui| {
                                        let lbl = if ext.installed {
                                            m.strings.tr("Uninstall", "Deinstallieren")
                                        } else {
                                            m.strings.tr("Install", "Installieren")
                                        };
                                        let btn_fill = if ext.installed {
                                            Color32::from_rgb(55, 55, 58)
                                        } else {
                                            pal.accent
                                        };

                                        let btn_reserve = if ext.installed { 104.0_f32 } else { 88.0_f32 };
                                        let title_max_w = (panel_w - btn_reserve - 32.0).max(30.0);
                                        ui.horizontal(|ui| {
                                            ui.scope(|ui| {
                                                ui.set_max_width(title_max_w);
                                                let title_resp = ui.add(
                                                    egui::Label::new(
                                                        RichText::new(&ext.name)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(pal.text_bright),
                                                    )
                                                    .truncate()
                                                    .sense(egui::Sense::click()),
                                                );
                                                if title_resp.hovered() {
                                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                }
                                                if title_resp.clicked() {
                                                    m.active_ext_detail = Some(ext.name.clone());
                                                }
                                            });

                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                RichText::new(lbl)
                                                                    .size(10.5)
                                                                    .color(Color32::WHITE),
                                                            )
                                                            .fill(btn_fill)
                                                            .rounding(egui::Rounding::same(3.0)),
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
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(meta)
                                                    .size(10.0)
                                                    .color(pal.accent),
                                            )
                                            .truncate(),
                                        );
                                        if !ext.description.is_empty() {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&ext.description)
                                                        .size(11.0)
                                                        .color(pal.text_muted),
                                                )
                                                .wrap(),
                                            );
                                        }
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
                                    RichText::new(m.strings.t("sidebar.ext.none_found"))
                                        .size(11.0)
                                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                );
                            }
                            let key = m.ext_search_query.trim().to_lowercase();
                            let has_more = !matches!(
                                key.as_str(),
                                "@installed" | "@enabled" | "@disabled" | "@builtin" | "@outdated"
                            ) && ui.ctx().data(|d| {
                                d.get_temp::<bool>(egui::Id::new(("cc_ext_has_more", key.clone())))
                                    .unwrap_or(true)
                            });
                            if has_more && !m.extensions.is_empty() {
                                ui.add_space(6.0);
                                let btn_lbl = if m.ext_searching {
                                    m.strings.tr("Loading more...", "Lade weitere...")
                                } else {
                                    m.strings.tr("Load more", "Mehr laden")
                                };
                                if ui
                                    .add_enabled(!m.ext_searching, egui::Button::new(btn_lbl))
                                    .clicked()
                                {
                                    controller::load_more_openvsx(m, ui.ctx());
                                }
                            }
                        });
                
}
