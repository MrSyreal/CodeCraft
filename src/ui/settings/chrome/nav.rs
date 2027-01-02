use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

fn paint_settings_chevron(ui: &mut egui::Ui, open: bool, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
    let c = rect.center();
    let pts = if open {
        vec![
            egui::pos2(c.x - 3.5, c.y - 1.5),
            egui::pos2(c.x + 3.5, c.y - 1.5),
            egui::pos2(c.x, c.y + 3.0),
        ]
    } else {
        vec![
            egui::pos2(c.x - 1.5, c.y - 3.5),
            egui::pos2(c.x + 3.0, c.y),
            egui::pos2(c.x - 1.5, c.y + 3.5),
        ]
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
}

pub(super) fn render_nav_panel(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    active_sub: &mut String,
) -> String {
    let win_pal = crate::ui::theme::current(ctx);
    type SettingsCategory<'a> = (usize, &'a str, &'a [(&'a str, &'a str)]);
    let categories: &[SettingsCategory<'_>] = &[
        (
            0,
            m.strings.t("tr.commonly_used_7b5dd7"),
            &[
                (
                    "common_ui",
                    m.strings.t("tr.language_theme_da6383"),
                ),
                (
                    "common_editor",
                    m.strings.t("tr.editor_auto_save_d54960"),
                ),
            ],
        ),
        (
            1,
            m.strings.t("tr.text_editor_e0f169"),
            &[
                ("ed_font", m.strings.t("tr.font_lines_d08d74")),
                (
                    "ed_rendering",
                    m.strings.t("tr.rendering_wrap_15d4be"),
                ),
                ("ed_cursor", m.strings.t("tr.cursor_9abdae")),
                (
                    "ed_assist",
                    m.strings.t("tr.indentation_assist_7a0691"),
                ),
                (
                    "ed_minimap",
                    m.strings.t("tr.minimap_view_f5f719"),
                ),
            ],
        ),
        (
            2,
            m.strings.t("tr.themes_colors_084241"),
            &[
                ("theme_preset", m.strings.t("tr.base_theme_196c1c")),
                ("theme_accent", m.strings.t("tr.accent_color_c2dff2")),
                (
                    "theme_areas",
                    m.strings.t("tr.customize_areas_fe32b1"),
                ),
                (
                    "theme_branding",
                    m.strings.t("tr.logo_app_icon_f4fa1a"),
                ),
            ],
        ),
        (
            3,
            m.strings.t("tr.workbench_61cb53"),
            &[
                ("wb_profile", m.strings.t("tr.profile_cce99c")),
                (
                    "wb_tabs",
                    m.strings.t("tr.tabs_grouping_33b1b1"),
                ),
                (
                    "wb_chrome",
                    m.strings.t("tr.chrome_bars_efb580"),
                ),
            ],
        ),
        (
            4,
            m.strings.t("tr.window_c89686"),
            &[
                (
                    "win_panels",
                    m.strings.t("tr.panel_visibility_898ae7"),
                ),
                (
                    "win_zoom",
                    m.strings.t("tr.zoom_startup_386ec6"),
                ),
            ],
        ),
        (
            10,
            m.strings.t("tr.files_91f3a2"),
            &[
                ("files_autosave", m.strings.t("tr.auto_save_7cfaa6")),
                ("files_eol", m.strings.t("tr.line_endings_9e4fc5")),
                (
                    "files_exclude",
                    m.strings.t("tr.exclude_patterns_93eca3"),
                ),
                (
                    "files_encoding",
                    m.strings.t("tr.hot_exit_encoding_232782"),
                ),
                (
                    "files_preview_repomap",
                    m.strings
                        .t("tr.web_preview_repo_map_760573"),
                ),
            ],
        ),
        (
            11,
            m.strings.t("tr.terminal_514d8a"),
            &[
                ("term_profile", m.strings.t("tr.profiles_d0f251")),
                (
                    "term_env",
                    m.strings
                        .t("tr.font_folder_bell_8f4cb6"),
                ),
                (
                    "term_behavior",
                    m.strings.t("tr.scrollback_cursor_5434a8"),
                ),
            ],
        ),
        (
            5,
            m.strings.t("tr.chat_ai_agent_79f093"),
            &[
                (
                    "chat_provider",
                    m.strings.t("tr.context_providers_90d0fa"),
                ),
                (
                    "chat_safety",
                    m.strings.t("tr.safety_limits_d5ca23"),
                ),
                (
                    "chat_context",
                    m.strings.t("tr.context_output_6ad7a5"),
                ),
                (
                    "chat_behavior",
                    m.strings
                        .t("tr.temperature_approvals_f55ac0"),
                ),
                (
                    "chat_routing",
                    m.strings
                        .t("tr.router_pipeline_gates_fab182"),
                ),
                (
                    "chat_learning",
                    m.strings.t("tr.learning_mode_c6b4ed"),
                ),
            ],
        ),
        (
            6,
            m.strings.t("tr.features_lsp_dfd7e4"),
            &[
                (
                    "feat_diag",
                    m.strings
                        .t("tr.diagnostics_snippets_798633"),
                ),
                (
                    "feat_lsp",
                    m.strings.t("tr.lsp_search_git_05e056"),
                ),
                (
                    "feat_recovery",
                    m.strings
                        .t("tr.lsp_recovery_installer_887d9c"),
                ),
                (
                    "feat_ssh_lsp",
                    m.strings.t("tr.remote_ssh_lsp_dfdb0d"),
                ),
            ],
        ),
        (
            12,
            m.strings
                .t("tr.build_testing_debug_7fb3d3"),
            &[
                ("dev_build", m.strings.t("tr.build_tasks_9ee35c")),
                (
                    "dev_testing",
                    m.strings.t("tr.testing_dap_7f3509"),
                ),
            ],
        ),
        (
            13,
            m.strings
                .t("tr.git_version_control_632e23"),
            &[(
                "git_diff",
                m.strings.t("tr.hunks_3_way_merge_2ac193"),
            )],
        ),
        (
            7,
            m.strings.t("tr.application_e49874"),
            &[
                (
                    "app_general",
                    m.strings.t("tr.sync_updates_36f62a"),
                ),
                (
                    "app_sync_hub",
                    m.strings.t("tr.hybrid_sync_hub_781536"),
                ),
            ],
        ),
        (
            8,
            m.strings.t("tr.security_2fae32"),
            &[
                ("sec_privacy", m.strings.t("tr.privacy_c5f29b")),
                (
                    "sec_trust",
                    m.strings
                        .t("tr.workspace_trust_ai_4b4b7a"),
                ),
                (
                    "sec_sandbox",
                    m.strings.t("tr.sandbox_signatures_33301c"),
                ),
            ],
        ),
        (
            9,
            m.strings.t("tr.extensions_5e2f5f"),
            &[
                (
                    "ext_general",
                    m.strings.t("tr.general_paths_fea9a8"),
                ),
                ("ext_installed", m.strings.t("tr.installed_98dd43")),
                (
                    "ext_catalog",
                    m.strings.t("tr.catalog_open_vsx_8ff72e"),
                ),
                (
                    "ext_settings",
                    m.strings
                        .t("tr.auto_update_registry_13079f"),
                ),
            ],
        ),
        (
            14,
            m.strings.t("tr.keybindings_cbebf7"),
            &[
                (
                    "keys_editor",
                    m.strings.t("tr.editor_navigation_0e6f1f"),
                ),
                (
                    "keys_tools",
                    m.strings
                        .t("tr.build_symbols_panels_7f938e"),
                ),
            ],
        ),
    ];

    let cat_title = categories
        .iter()
        .find(|(id, _, _)| *id == m.settings_category)
        .map(|(_, l, _)| (*l).to_string())
        .unwrap_or_else(|| "Settings".to_string());

    egui::SidePanel::left("settings_nav_panel")
        .default_width(205.0)
        .width_range(160.0..=260.0)
        .resizable(true)
        .frame(
            egui::Frame::none()
                .fill(win_pal.bg_chrome)
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .stroke(egui::Stroke::new(1.0_f32, win_pal.border)),
        )
        .show_inside(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("settings_cats")
                .show(ui, |ui| {
                    for &(cat_id, label, subs) in categories {
                        let is_sel = m.settings_category == cat_id;
                        let selected = is_sel && active_sub.is_empty();
                        let mut clicked = false;
                        let row = ui.horizontal(|ui| {
                            if subs.is_empty() {
                                ui.add_space(14.0);
                            } else {
                                let col = if selected {
                                    ui.visuals().selection.stroke.color
                                } else {
                                    ui.visuals().text_color()
                                };
                                paint_settings_chevron(ui, is_sel, col);
                            }
                            if ui.selectable_label(selected, label).clicked() {
                                clicked = true;
                            }
                        });
                        if row.response.clicked() || clicked {
                            m.settings_category = cat_id;
                            active_sub.clear();
                            m.settings_search.clear();
                        }
                        if is_sel && !subs.is_empty() {
                            for &(sub_tag, sub_lbl) in subs {
                                ui.horizontal(|ui| {
                                    ui.add_space(28.0);
                                    if ui
                                        .selectable_label(
                                            active_sub.as_str() == sub_tag,
                                            RichText::new(sub_lbl).size(11.5),
                                        )
                                        .clicked()
                                    {
                                        *active_sub = sub_tag.to_string();
                                        m.settings_search.clear();
                                        ctx.data_mut(|d| {
                                            d.insert_temp(
                                                egui::Id::new("cc_settings_scroll_target"),
                                                sub_tag.to_string(),
                                            );
                                        });
                                    }
                                });
                            }
                        }
                    }
                });
        });

    cat_title
}
