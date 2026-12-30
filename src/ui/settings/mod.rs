#[path = "tabs/editor_tab.rs"]
mod editor_tab;
#[path = "state/flags.rs"]
mod flags;
#[path = "state/getters.rs"]
mod getters;
#[path = "chrome/info_panel.rs"]
mod info_panel;
#[path = "chrome/info_texts.rs"]
mod info_texts;
#[path = "chrome/info_texts_en.rs"]
mod info_texts_en;
#[path = "chrome/json_view.rs"]
mod json_view;
#[path = "state/live.rs"]
pub mod live;
#[path = "chrome/nav.rs"]
mod nav;
#[path = "state/prefs.rs"]
pub(crate) mod prefs;
#[path = "state/prefs_io.rs"]
mod prefs_io;
#[path = "state/prefs_io_overlay.rs"]
mod prefs_io_overlay;
#[path = "state/prefs_io_write.rs"]
mod prefs_io_write;
mod sections;
#[path = "state/storage.rs"]
mod storage;
#[path = "tabs/system_tab.rs"]
mod system_tab;
#[path = "tabs/theme_tab.rs"]
mod theme_tab;
#[path = "chrome/widgets.rs"]
mod widgets;
#[path = "tabs/workbench_tab.rs"]
mod workbench_tab;

use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

pub use getters::*;
pub use storage::load_settings_json;

#[allow(unused_imports)]
use flags::{
    apply_ui_zoom, render_chat_flags, render_editor_flags, render_ide_editor_options,
    render_ide_terminal_options, render_workbench_flags,
};
#[allow(unused_imports)]
use widgets::{matches_query, setting_header, TEXT_MUTED};

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.show_settings {
        return;
    }

    let scope_id = egui::Id::new("cc_settings_scope");
    let json_mode_id = egui::Id::new("cc_settings_json_mode");
    let json_buf_id = egui::Id::new("cc_settings_json_buf");
    let json_err_id = egui::Id::new("cc_settings_json_err");
    let sub_id = egui::Id::new("cc_settings_sub_tag");

    let mut scope: u8 = ctx.data_mut(|d| *d.get_temp_mut_or(scope_id, 0u8));
    let mut json_mode: bool = ctx.data_mut(|d| *d.get_temp_mut_or(json_mode_id, false));
    let mut json_buf: String =
        ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(json_buf_id).clone());
    let mut json_err: String =
        ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(json_err_id).clone());
    let mut active_sub: String =
        ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(sub_id).clone());

    let has_ws = storage::workspace_settings_path(m).is_some();
    if scope == 1 && !has_ws {
        scope = 0;
    }
    let workspace_scope = scope == 1;

    let mut open = m.show_settings;
    let win_pal = crate::ui::theme::current(ctx);
    egui::Window::new(format!("⚙ {}", m.strings.tr("Settings", "Einstellungen")))
        .id(egui::Id::new("codecraft_settings_window"))
        .open(&mut open)
        .default_size([960.0, 600.0])
        .frame(
            egui::Frame::window(&ctx.style())
                .fill(win_pal.bg_editor)
                .stroke(egui::Stroke::new(1.0_f32, win_pal.border)),
        )
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            // Suchleiste + Filter-Chips (@modified / @id:)
            ui.horizontal(|ui| {
                let search_w = (ui.available_width() - 235.0).max(150.0);
                ui.add_sized(
                    [search_w, 24.0],
                    egui::TextEdit::singleline(&mut m.settings_search).hint_text(m.strings.tr(
                        "Search settings (e.g. editor, @modified, @id:files.)...",
                        "Einstellungen suchen (z. B. editor, @modified, @id:files.)...",
                    )),
                );
                let has_mod = m.settings_search.to_lowercase().contains("@modified");
                if ui
                    .selectable_label(has_mod, "@modified")
                    .on_hover_text(m.strings.tr(
                        "Show modified settings only",
                        "Nur geänderte Einstellungen anzeigen",
                    ))
                    .clicked()
                {
                    if has_mod {
                        m.settings_search = m
                            .settings_search
                            .replace("@modified", "")
                            .trim()
                            .to_string();
                    } else if m.settings_search.trim().is_empty() {
                        m.settings_search = "@modified".to_string();
                    } else {
                        m.settings_search = format!("@modified {}", m.settings_search.trim());
                    }
                }
                if ui
                    .selectable_label(json_mode, "{ } JSON")
                    .on_hover_text(m.strings.tr(
                        "Toggle settings.json editor",
                        "settings.json-Editor umschalten",
                    ))
                    .clicked()
                {
                    json_mode = !json_mode;
                    if json_mode {
                        let path = if workspace_scope {
                            storage::workspace_settings_path(m)
                                .unwrap_or_else(storage::user_settings_path)
                        } else {
                            storage::user_settings_path()
                        };
                        json_buf = std::fs::read_to_string(&path).unwrap_or_else(|_| {
                            storage::build_settings_json_string(ctx, m, workspace_scope)
                        });
                        json_err.clear();
                    }
                }
                let info_toggle_id = egui::Id::new("cc_settings_show_info");
                let mut show_info: bool = ctx.data(|d| d.get_temp(info_toggle_id).unwrap_or(true));
                if ui
                    .selectable_label(show_info, "ⓘ Info")
                    .on_hover_text(m.strings.tr(
                        "Toggle setting details panel",
                        "Info-Seitenfenster ein-/ausblenden",
                    ))
                    .clicked()
                {
                    show_info = !show_info;
                    ctx.data_mut(|d| d.insert_temp(info_toggle_id, show_info));
                }
            });

            ui.add_space(6.0);
            // Scope-Leiste (Benutzer / Workspace) + Speichern / Reset
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(scope == 0, m.strings.tr("User", "Benutzer"))
                    .clicked()
                    && scope != 0
                {
                    scope = 0;
                    if json_mode {
                        json_buf = std::fs::read_to_string(storage::user_settings_path())
                            .unwrap_or_else(|_| storage::build_settings_json_string(ctx, m, false));
                        json_err.clear();
                    }
                }
                let ws_resp = ui.add_enabled(
                    has_ws,
                    egui::SelectableLabel::new(scope == 1, m.strings.tr("Workspace", "Workspace")),
                );
                if ws_resp
                    .on_disabled_hover_text(m.strings.tr(
                        "Open a folder to configure Workspace settings",
                        "Ordner öffnen für Workspace-Einstellungen",
                    ))
                    .clicked()
                    && scope != 1
                {
                    scope = 1;
                    if json_mode {
                        if let Some(wp) = storage::workspace_settings_path(m) {
                            json_buf = std::fs::read_to_string(&wp).unwrap_or_else(|_| {
                                storage::build_settings_json_string(ctx, m, true)
                            });
                        }
                        json_err.clear();
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !json_mode {
                        if ui
                            .button(if workspace_scope {
                                m.strings
                                    .tr("💾 Save Workspace JSON", "💾 Workspace speichern")
                            } else {
                                m.strings
                                    .tr("💾 Save settings.json", "💾 settings.json speichern")
                            })
                            .clicked()
                        {
                            storage::save_settings_for_scope(ctx, m, workspace_scope);
                        }
                        if ui
                            .button(m.strings.tr("Reset Defaults", "Standard"))
                            .on_hover_text(m.strings.tr(
                                "Reset extended editor settings to default values",
                                "Erweiterte Editor-Einstellungen auf Standardwerte zurücksetzen",
                            ))
                            .clicked()
                        {
                            prefs::IdePrefs::default().set(ctx, m);
                            m.default_shell_profile =
                                crate::platform::default_shell_profile().to_string();
                            m.ui_zoom_level = 0;
                            apply_ui_zoom(ctx, 0);
                            m.status_message = m
                                .strings
                                .tr(
                                    "Settings reset to defaults.",
                                    "Einstellungen auf Standard zurückgesetzt.",
                                )
                                .into();
                        }
                    }
                });
            });
            ui.separator();

            if json_mode {
                json_view::render(ui, ctx, m, workspace_scope, &mut json_buf, &mut json_err);
            } else {
                let raw_q = m.settings_search.trim().to_lowercase();
                let only_modified = raw_q.contains("@modified");
                let q = raw_q.replace("@modified", "").trim().to_string();
                let cat_title = nav::render_nav_panel(ui, ctx, m, &mut active_sub);

                let show_info: bool = ctx.data(|d| {
                    d.get_temp(egui::Id::new("cc_settings_show_info"))
                        .unwrap_or(true)
                });
                if show_info {
                    let cat_title_info = cat_title.as_str();
                    egui::SidePanel::right("settings_info_panel")
                        .default_width(250.0)
                        .width_range(200.0..=340.0)
                        .resizable(true)
                        .frame(
                            egui::Frame::none()
                                .fill(win_pal.bg_chrome)
                                .inner_margin(egui::Margin::symmetric(10.0, 10.0))
                                .stroke(egui::Stroke::new(1.0_f32, win_pal.border)),
                        )
                        .show_inside(ui, |ui| {
                            info_panel::render_info_panel(ui, ctx, m, cat_title_info, &active_sub);
                        });
                }

                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::none()
                            .fill(win_pal.bg_editor)
                            .inner_margin(egui::Margin {
                                left: 14.0,
                                right: 2.0,
                                top: 10.0,
                                bottom: 10.0,
                            }),
                    )
                    .show_inside(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("settings_body")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let cat = m.settings_category;

                                if q.is_empty() && !only_modified {
                                    ui.heading(&cat_title);
                                } else if only_modified && q.is_empty() {
                                    ui.heading(
                                        m.strings
                                            .tr("Modified Settings", "Geänderte Einstellungen"),
                                    );
                                } else {
                                    ui.heading(format!(
                                        "{} \"{}\"",
                                        m.strings.tr("Search results for", "Suchergebnisse für"),
                                        q
                                    ));
                                }
                                ui.add_space(10.0);

                                ctx.data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::new("cc_settings_only_modified"),
                                        only_modified,
                                    )
                                });
                                let searching = !q.is_empty() || only_modified;
                                let mut shown = 0usize;
                                if searching || cat == 0 || cat == 1 {
                                    shown += editor_tab::render(ui, ctx, m, cat, &q);
                                }
                                if searching || cat == 2 {
                                    shown += theme_tab::render_custom_palette(ui, ctx, m, cat, &q);
                                }
                                if searching || matches!(cat, 3..=5) {
                                    shown += workbench_tab::render(ui, ctx, m, cat, &q);
                                }
                                if searching || matches!(cat, 6..=9) {
                                    shown += system_tab::render_with_sub(
                                        ui,
                                        ctx,
                                        m,
                                        cat,
                                        &q,
                                        &active_sub,
                                    );
                                }
                                shown += sections::render_all(
                                    ui,
                                    ctx,
                                    m,
                                    sections::SectionCtx {
                                        cat,
                                        sub: &active_sub,
                                        q: &q,
                                        only_modified,
                                        workspace_scope,
                                    },
                                );

                                if shown == 0 {
                                    ui.label(
                                        RichText::new(if only_modified {
                                            m.strings.tr(
                                                "No modified settings yet.",
                                                "Noch keine geänderten Einstellungen vorhanden.",
                                            )
                                        } else {
                                            m.strings.tr(
                                                "No matching settings found.",
                                                "Keine passenden Einstellungen gefunden.",
                                            )
                                        })
                                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                    );
                                }
                            });
                    });
            }
        });

    ctx.data_mut(|d| {
        d.insert_temp(scope_id, scope);
        d.insert_temp(json_mode_id, json_mode);
        d.insert_temp(json_buf_id, json_buf);
        d.insert_temp(json_err_id, json_err);
        d.insert_temp(sub_id, active_sub);
    });
    m.show_settings = open;
}
