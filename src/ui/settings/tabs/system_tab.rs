use super::widgets::{matches_query, matches_setting, setting_card, setting_header};
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};
use eframe::egui;

pub(super) fn render_with_sub(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
    sub: &str,
) -> usize {
    let mut shown = 0;
    shown += render_features(ui, ctx, m, cat, q);
    shown += render_application(ui, ctx, m, cat, q);
    shown += render_security(ui, ctx, m, cat, q);
    shown += render_extensions(ui, ctx, m, cat, q, sub);
    if !q.is_empty() || cat == 5 {
        shown += super::render_chat_flags(ui, m, q);
    }
    shown
}

/// Features (cat 6): Inline Error Lens & Snippets.
fn render_features(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);
    // Features (cat == 6): Inline Error Lens & Snippets
    if cat == 6 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "feat_diag");
    }
    if (searching || cat == 6)
        && matches_setting(
            q,
            "features.diagnosticsAndSnippets",
            &["feature", "lsp", "error", "snippet", "diagnose"],
        )
    {
        let mut reset = false;
        let mut inline_err: bool =
            ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_inline_err"), true));
        let mut open_snippets = false;
        shown += setting_card(
            ui,
            "features.diagnosticsAndSnippets",
            m.strings
                .tr("Diagnostics & Snippets", "Diagnose & Codeausschnitte"),
            m.strings.tr(
                "Control inline error hints and edit your user snippets.",
                "Steuert Inline-Fehlerhinweise und öffnet deine Benutzer-Snippets.",
            ),
            !inline_err,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(
                    &mut inline_err,
                    m.strings.tr("Inline Error Lens", "Inline-Fehleranzeige"),
                );
                ui.add_space(6.0);
                if ui
                    .button(m.strings.tr(
                        "Open User Snippets (snippets.json)",
                        "Benutzer-Snippets öffnen (snippets.json)",
                    ))
                    .clicked()
                {
                    open_snippets = true;
                }
            },
        );
        if reset {
            inline_err = true;
        }
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_inline_err"), inline_err));
        if open_snippets {
            controller::open_or_create_user_snippets(m, ctx);
        }
    }

    shown
}

/// Application (cat 7): Settings Sync & Updates.
fn render_application(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);
    // Application (cat == 7): Settings Sync & Updates
    if cat == 7 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "app_general");
    }
    if (searching || cat == 7)
        && matches_setting(
            q,
            "application.syncAndUpdates",
            &["application", "anwendung", "sync", "update", "version"],
        )
    {
        let mut reset = false;
        let mut open_sync = false;
        let mut check_updates = false;
        #[cfg(feature = "maintainer-qa")]
        let mut open_qa = false;
        shown += setting_card(
            ui,
            "application.syncAndUpdates",
            m.strings.tr("Settings Sync & Updates", "Einstellungssynchronisierung & Updates"),
            m.strings.tr(
                "Export/import your local configuration bundle or check for new releases.",
                "Exportiert/importiert dein lokales Konfigurationspaket oder sucht nach neuen Releases.",
            ),
            false,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    if ui.button(m.strings.tr("Open Settings Sync...", "Settings Sync öffnen...")).clicked() {
                        open_sync = true;
                    }
                    if ui.button(m.strings.tr("Check for Updates...", "Nach Updates suchen...")).clicked() {
                        check_updates = true;
                    }
                });
                #[cfg(feature = "maintainer-qa")]
                {
                    ui.add_space(8.0);
                    if ui.button(m.strings.t("settings.open_qa_audit")).clicked() {
                        open_qa = true;
                    }
                }
            },
        );
        if open_sync {
            m.show_settings_sync = true;
        }
        if check_updates {
            controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/releases");
            m.status_message = m
                .strings
                .tr(
                    "Current version: CodeCraft v0.2.4",
                    "Aktuelle Version: CodeCraft v0.2.4",
                )
                .into();
        }
        #[cfg(feature = "maintainer-qa")]
        if open_qa {
            crate::model::open_self_test(m);
        }
    }

    shown
}

/// Security (cat 8): Local-first Datenschutzhinweise.
fn render_security(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);
    // Security (cat == 8): Local-first privacy info
    if cat == 8 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "sec_privacy");
    }
    if (searching || cat == 8)
        && matches_setting(
            q,
            "security.privacyInfo",
            &["security", "sicherheit", "privacy", "datenschutz", "local"],
        )
    {
        let mut reset = false;
        let mut open_privacy = false;
        shown += setting_card(
            ui,
            "security.privacyInfo",
            m.strings.tr("Privacy & Workspace Trust", "Datenschutz & Arbeitsbereich-Vertrauen"),
            m.strings.tr(
                "CodeCraft stores settings and sync bundles locally in ~/.config/codecraft/ with zero telemetry.",
                "CodeCraft speichert Einstellungen und Sync-Pakete lokal in ~/.config/codecraft/ ohne Telemetrie.",
            ),
            false,
            false,
            &mut reset,
            |ui| {
                if ui.button(m.strings.tr("Open Privacy Statement", "Datenschutzhinweis öffnen")).clicked() {
                    open_privacy = true;
                }
            },
        );
        if open_privacy {
            controller::help_open_privacy(m);
        }
    }

    shown
}

/// Extensions (cat 9): OpenVSX-Suche und Installation.
fn render_extensions(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
    sub: &str,
) -> usize {
    let mut shown = 0;
    // Extensions (cat == 9): alle Abschnitte sichtbar, Unterpunkte springen per scroll_to_me()
    if (!q.is_empty() || cat == 9)
        && !super::widgets::is_only_modified(ctx)
        && matches_query(
            q,
            &[
                "extension",
                "erweiterung",
                "plugin",
                "openvsx",
                "autoupdate",
                "update",
            ],
        )
    {
        let pal = crate::ui::theme::current(ui.ctx());
        let scroll_target_id = egui::Id::new("cc_ext_settings_scroll_target");
        let last_sub_id = egui::Id::new("cc_ext_settings_last_sub");
        let prev_sub: String = ctx.data(|d| d.get_temp(last_sub_id).unwrap_or_default());
        if !sub.is_empty() && sub != prev_sub {
            ctx.data_mut(|d| {
                d.insert_temp(last_sub_id, sub.to_string());
                d.insert_temp(scroll_target_id, sub.to_string());
            });
        } else if sub.is_empty() && !prev_sub.is_empty() {
            ctx.data_mut(|d| d.remove::<String>(last_sub_id));
        }
        let pending_scroll: Option<String> = ctx.data(|d| d.get_temp(scroll_target_id));

        let maybe_scroll_anchor = |ui: &mut egui::Ui, anchor: &str| {
            if pending_scroll.as_deref() == Some(anchor) {
                let r = ui
                    .allocate_exact_size(egui::vec2(1.0, 1.0), egui::Sense::hover())
                    .1;
                r.scroll_to_me(Some(egui::Align::TOP));
                ctx.data_mut(|d| d.remove::<String>(scroll_target_id));
            }
        };

        // 1. Allgemein & Pfade
        maybe_scroll_anchor(ui, "ext_general");
        let mut reset_ext = false;
        let mut open_sidebar = false;
        let mut reload_local = false;
        shown += setting_card(
            ui,
            "extensions.general",
            m.strings.tr("Extensions (Open VSX & Local)", "Erweiterungen (Open VSX & Lokal)"),
            m.strings.tr(
                "Browse Open VSX extensions or reload local themes and snippets from ~/.codecraft/extensions/.",
                "Durchsuche Open-VSX-Erweiterungen oder lade lokale Themes & Snippets aus ~/.codecraft/extensions/ neu.",
            ),
            false,
            false,
            &mut reset_ext,
            |ui| {
                ui.horizontal(|ui| {
                    if ui.button(m.strings.tr("Open Extensions Sidebar", "Erweiterungen-Sidebar öffnen")).clicked() {
                        open_sidebar = true;
                    }
                    if ui.button(m.strings.tr("Reload Local Themes & Snippets", "Lokale Themes & Snippets neu laden")).clicked() {
                        reload_local = true;
                    }
                });
            },
        );
        if open_sidebar {
            m.show_left_sidebar = true;
            m.sidebar_mode = SidebarMode::Extensions;
            if !m.ext_initial_loaded {
                m.ext_initial_loaded = true;
                controller::search_openvsx(m);
            }
        }
        if reload_local {
            controller::load_local_themes_and_snippets(m);
            m.status_message = m
                .strings
                .tr(
                    "Local extensions reloaded.",
                    "Lokale Erweiterungen neu geladen.",
                )
                .into();
        }
        ui.add_space(6.0);

        let mut action_install: Option<String> = None;
        let mut action_uninstall: Option<String> = None;

        // 2. Installiert
        let installed_idx: Vec<usize> = m
            .extensions
            .iter()
            .enumerate()
            .filter_map(|(i, e)| e.installed.then_some(i))
            .collect();
        shown += 1;
        maybe_scroll_anchor(ui, "ext_installed");
        setting_header(
            ui,
            m.strings
                .tr("Installed Extensions", "Installierte Erweiterungen"),
            m.strings.tr(
                "Manage extensions currently installed locally or via Open VSX.",
                "Verwalte lokal oder über Open VSX installierte Erweiterungen.",
            ),
        );
        if installed_idx.is_empty() {
            ui.label(
                egui::RichText::new(m.strings.tr(
                    "No installed extensions loaded yet.",
                    "Noch keine installierten Erweiterungen geladen.",
                ))
                .size(11.5)
                .color(pal.text_muted),
            );
        } else {
            for idx in installed_idx {
                let ext = &m.extensions[idx];
                let border_col = pal.accent.linear_multiply(0.65);
                egui::Frame::none()
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::new(1.0_f32, border_col))
                    .rounding(egui::Rounding::same(5.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&ext.name)
                                        .strong()
                                        .size(12.5)
                                        .color(pal.text_bright),
                                );
                                ui.label(egui::RichText::new(&ext.id).size(10.5).color(pal.accent));
                                if !ext.description.is_empty() {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&ext.description)
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(
                                                    m.strings.tr("Uninstall", "Deinstallieren"),
                                                )
                                                .size(10.5)
                                                .color(egui::Color32::WHITE),
                                            )
                                            .fill(egui::Color32::from_rgb(55, 55, 58))
                                            .rounding(egui::Rounding::same(3.0)),
                                        )
                                        .clicked()
                                    {
                                        action_uninstall = Some(ext.id.clone());
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(6.0);
            }
        }
        ui.add_space(14.0);

        // 3. Katalog / Open VSX
        shown += 1;
        maybe_scroll_anchor(ui, "ext_catalog");
        setting_header(
            ui,
            m.strings.tr("Catalog / Open VSX", "Katalog / Open VSX"),
            m.strings.tr(
                "Extensions loaded in the sidebar catalog (shared list, no duplicate state).",
                "In der Sidebar geladene Katalog-Erweiterungen (gemeinsame Liste ohne doppelten State).",
            ),
        );
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut m.ext_search_query).hint_text(
                    m.strings
                        .tr("Filter extensions...", "Erweiterungen filtern..."),
                ),
            );
            if ui
                .button(m.strings.tr("Search Open VSX", "Open VSX suchen"))
                .clicked()
            {
                controller::search_openvsx(m);
            }
        });
        ui.add_space(6.0);
        let q_ext = m.ext_search_query.trim().to_lowercase();
        let filtered_idx: Vec<usize> = m
            .extensions
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let match_q = q_ext.is_empty()
                    || q_ext.starts_with('@')
                    || e.name.to_lowercase().contains(&q_ext)
                    || e.id.to_lowercase().contains(&q_ext)
                    || e.description.to_lowercase().contains(&q_ext);
                match_q.then_some(i)
            })
            .collect();
        if filtered_idx.is_empty() {
            ui.label(
                egui::RichText::new(m.strings.t("sidebar.ext.none_found"))
                    .size(11.5)
                    .color(pal.text_muted),
            );
        } else {
            for idx in filtered_idx {
                let ext = &m.extensions[idx];
                let border_col = if ext.installed {
                    pal.accent.linear_multiply(0.65)
                } else {
                    pal.border
                };
                egui::Frame::none()
                    .fill(egui::Color32::TRANSPARENT)
                    .stroke(egui::Stroke::new(1.0_f32, border_col))
                    .rounding(egui::Rounding::same(5.0))
                    .inner_margin(egui::Margin::symmetric(10.0, 7.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&ext.name)
                                        .strong()
                                        .size(12.5)
                                        .color(pal.text_bright),
                                );
                                ui.label(egui::RichText::new(&ext.id).size(10.5).color(pal.accent));
                                if !ext.description.is_empty() {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&ext.description)
                                                .size(11.0)
                                                .color(pal.text_muted),
                                        )
                                        .wrap(),
                                    );
                                }
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let lbl = if ext.installed {
                                        m.strings.tr("Uninstall", "Deinstallieren")
                                    } else {
                                        m.strings.tr("Install", "Installieren")
                                    };
                                    let fill = if ext.installed {
                                        egui::Color32::from_rgb(55, 55, 58)
                                    } else {
                                        pal.accent
                                    };
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(lbl)
                                                    .size(10.5)
                                                    .color(egui::Color32::WHITE),
                                            )
                                            .fill(fill)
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
                    });
                ui.add_space(6.0);
            }
            if ui
                .add_enabled(
                    !m.ext_searching,
                    egui::Button::new(m.strings.tr("Load more", "Mehr laden")),
                )
                .clicked()
            {
                controller::load_more_openvsx(m, ctx);
            }
        }
        ui.add_space(12.0);

        if let Some(id) = action_install {
            controller::install_openvsx_extension(m, &id);
        }
        if let Some(id) = action_uninstall {
            controller::uninstall_extension(m, &id);
        }
    }

    shown
}
