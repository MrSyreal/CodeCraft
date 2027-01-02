use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::controller;
use crate::model::CodeCraftModel;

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

#[derive(Default)]
struct ExtListActions {
    open_detail: Option<String>,
    install: Option<String>,
    uninstall: Option<String>,
}

pub(super) fn render_extensions(ui: &mut egui::Ui, _ctx: &egui::Context, m: &mut CodeCraftModel) {
    ui.set_max_width(ui.available_width());
    let panel_w = ui.available_width().max(150.0);

    render_header(ui, m);
    ui.separator();

    let (resp, mut trigger_search) = render_search_bar(ui, m, panel_w);
    render_at_autocomplete(ui, m, &resp, &mut trigger_search);

    if trigger_search {
        controller::search_openvsx(m);
    }
    if m.ext_searching {
        ui.add_space(4.0);
        ui.label(
            RichText::new(m.strings.t("sidebar.ext.searching_openvsx"))
                .size(11.0)
                .color(crate::ui::theme::current(ui.ctx()).text_muted),
        );
    }
    if let Some(err) = &m.ext_search_error {
        ui.add_space(4.0);
        ui.label(RichText::new(err).size(11.0).color(Color32::from_rgb(244, 135, 113)));
    }

    ui.separator();
    render_extension_list(ui, m, panel_w);
}

fn render_header(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.label(
            RichText::new(m.strings.t("tr.extensions_161ad9"))
                .size(11.5)
                .color(crate::ui::theme::current(ui.ctx()).text_bright)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            render_header_more_menu(ui, m);
            if crate::ui::theme::chrome_plus_button(
                ui,
                m.strings.t("tr.create_local_codecraft_plugin_44e75a"),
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
            if crate::ui::theme::chrome_icon_button(ui, "↻", false, m.strings.t("tr.refresh_63a6a8")).clicked() {
                controller::search_openvsx(m);
            }
        });
    });
}

fn render_header_more_menu(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let ext_menu_id = ui.make_persistent_id("cc_ext_more_menu");
    let more_resp = crate::ui::theme::chrome_dots_button(
        ui,
        m.strings.t("tr.more_extension_actions_1f676f"),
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
            if ui.button(m.strings.t("tr.installed_plugins_installed_03a8ae")).clicked() {
                m.ext_search_query = "@installed".to_string();
                ui.memory_mut(|mem| mem.close_popup());
            }
            if ui.button(m.strings.t("tr.browse_open_vsx_popular_e1583b")).clicked() {
                let q = m.ext_search_query.trim();
                if q.eq_ignore_ascii_case("@installed") || q.is_empty() {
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
            if ui.button(m.strings.t("tr.open_codecraft_documentation_381619")).clicked() {
                m.show_docs_menu = !m.show_docs_menu;
                ui.memory_mut(|mem| mem.close_popup());
            }
        },
    );
}

fn render_search_bar(ui: &mut egui::Ui, m: &mut CodeCraftModel, panel_w: f32) -> (egui::Response, bool) {
    let mut trigger_search = false;
    let resp = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let r = ui.add(
                egui::TextEdit::singleline(&mut m.ext_search_query)
                    .id_source("ext_search_input")
                    .hint_text(m.strings.t("tr.search_extensions_8f4bca"))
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
        })
        .inner;
    (resp, trigger_search)
}

fn render_at_autocomplete(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    resp: &egui::Response,
    trigger_search: &mut bool,
) {
    let q_trim = m.ext_search_query.trim().to_string();
    if !q_trim.starts_with('@') {
        return;
    }
    let q_lc = q_trim.to_lowercase();
    let matches: Vec<&str> = EXT_AT_FILTERS
        .iter()
        .copied()
        .filter(|f| f.to_lowercase().starts_with(&q_lc))
        .collect();
    let exact_match = matches.len() == 1 && matches[0].eq_ignore_ascii_case(&q_trim);
    if matches.is_empty() || exact_match {
        return;
    }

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
    let mut chosen: Option<&str> = if accept_key { Some(matches[sel]) } else { None };

    egui::Frame::none()
        .fill(Color32::from_rgb(37, 37, 38))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
        .inner_margin(Margin::same(2.0))
        .show(ui, |ui| {
            let bright = crate::ui::theme::current(ui.ctx()).text_bright;
            for (idx, tag) in matches.iter().enumerate() {
                let is_sel = idx == sel;
                let bg = if is_sel { Color32::from_rgb(4, 57, 94) } else { Color32::TRANSPARENT };
                let item = egui::Button::new(
                    RichText::new(*tag)
                        .size(12.0)
                        .color(if is_sel { Color32::WHITE } else { bright }),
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
        if !matches!(tag, "@installed" | "@enabled" | "@disabled" | "@builtin" | "@outdated") {
            *trigger_search = true;
        }
    }
}

fn render_extension_list(ui: &mut egui::Ui, m: &mut CodeCraftModel, panel_w: f32) {
    let filter_lc = m.ext_search_query.trim().to_lowercase();
    let only_installed = matches!(filter_lc.as_str(), "@installed" | "@enabled");
    let only_disabled = filter_lc == "@disabled";
    let only_builtin = filter_lc == "@builtin";
    let use_text_filter = !filter_lc.starts_with('@') && !filter_lc.is_empty();

    egui::ScrollArea::vertical()
        .id_salt("extensions_sidebar_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut shown = 0usize;
            let mut actions = ExtListActions::default();

            for idx in 0..m.extensions.len() {
                let ext = &m.extensions[idx];
                if (only_installed && !ext.installed)
                    || (only_disabled && ext.installed)
                    || (only_builtin && !ext.id.starts_with("local."))
                {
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
                render_extension_card(ui, m, idx, panel_w, &mut actions);
                ui.add_space(4.0);
            }

            if let Some(name) = actions.open_detail {
                m.active_ext_detail = Some(name);
            }
            if let Some(id) = actions.install {
                controller::install_openvsx_extension(m, &id);
            }
            if let Some(id) = actions.uninstall {
                controller::uninstall_extension(m, &id);
            }

            if shown == 0 && !m.ext_searching {
                ui.label(
                    RichText::new(m.strings.t("sidebar.ext.none_found"))
                        .size(11.0)
                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                );
            }
            render_load_more(ui, m);
        });
}

fn render_extension_card(
    ui: &mut egui::Ui,
    m: &CodeCraftModel,
    idx: usize,
    panel_w: f32,
    actions: &mut ExtListActions,
) {
    let ext = &m.extensions[idx];
    let pal = crate::ui::theme::current(ui.ctx());
    let border_col = if ext.installed { pal.accent.linear_multiply(0.65) } else { pal.border };

    egui::Frame::none()
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, border_col))
        .rounding(egui::Rounding::same(5.0))
        .inner_margin(Margin::symmetric(8.0, 6.0))
        .show(ui, |ui| {
            let lbl = if ext.installed {
                m.strings.t("tr.uninstall_a27dfe")
            } else {
                m.strings.t("tr.install_349838")
            };
            let btn_fill = if ext.installed { Color32::from_rgb(55, 55, 58) } else { pal.accent };
            let btn_reserve = if ext.installed { 104.0_f32 } else { 88.0_f32 };
            let title_max_w = (panel_w - btn_reserve - 32.0).max(30.0);

            ui.horizontal(|ui| {
                ui.scope(|ui| {
                    ui.set_max_width(title_max_w);
                    let title_resp = ui.add(
                        egui::Label::new(
                            RichText::new(&ext.name).size(12.0).strong().color(pal.text_bright),
                        )
                        .truncate()
                        .sense(egui::Sense::click()),
                    );
                    if title_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if title_resp.clicked() {
                        actions.open_detail = Some(ext.name.clone());
                    }
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let btn = egui::Button::new(RichText::new(lbl).size(10.5).color(Color32::WHITE))
                        .fill(btn_fill)
                        .rounding(egui::Rounding::same(3.0));
                    if ui.add(btn).clicked() {
                        if ext.installed {
                            actions.uninstall = Some(ext.id.clone());
                        } else {
                            actions.install = Some(ext.id.clone());
                        }
                    }
                });
            });

            let meta = if ext.downloads > 0 {
                format!("{} · {} Downloads", ext.id, ext.downloads)
            } else {
                ext.id.clone()
            };
            ui.add(egui::Label::new(RichText::new(meta).size(10.0).color(pal.accent)).truncate());
            if !ext.description.is_empty() {
                ui.add(
                    egui::Label::new(RichText::new(&ext.description).size(11.0).color(pal.text_muted))
                        .wrap(),
                );
            }
        });
}

fn render_load_more(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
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
            m.strings.t("tr.loading_more_e12083")
        } else {
            m.strings.t("tr.load_more_f6b5f3")
        };
        if ui.add_enabled(!m.ext_searching, egui::Button::new(btn_lbl)).clicked() {
            controller::load_more_openvsx(m, ui.ctx());
        }
    }
}
