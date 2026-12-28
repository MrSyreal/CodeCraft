mod editor_tab;
mod flags;
mod getters;
mod json_view;
mod prefs;
mod storage;
mod system_tab;
mod theme_tab;
mod sections;
mod widgets;
mod workbench_tab;

use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;

pub use getters::*;
pub use storage::load_settings_json;

#[allow(unused_imports)]
use flags::{
    apply_ui_zoom, render_chat_flags, render_editor_flags, render_ide_editor_options,
    render_ide_terminal_options, render_workbench_flags,
};
#[allow(unused_imports)]
use widgets::{matches_query, setting_header, TEXT_MUTED};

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
    ui.painter().add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
}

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
    let mut json_buf: String = ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(json_buf_id).clone());
    let mut json_err: String = ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(json_err_id).clone());
    let mut active_sub: String = ctx.data_mut(|d| d.get_temp_mut_or_default::<String>(sub_id).clone());

    let has_ws = storage::workspace_settings_path(m).is_some();
    if scope == 1 && !has_ws {
        scope = 0;
    }
    let workspace_scope = scope == 1;

    let mut open = m.show_settings;
    egui::Window::new(format!("⚙ {}", m.strings.tr("Settings", "Einstellungen")))
        .id(egui::Id::new("codecraft_settings_window"))
        .open(&mut open)
        .default_size([960.0, 600.0])
        .resizable(true)
        .show(ctx, |ui| {
            ui.add_space(4.0);
            // Suchleiste + Filter-Chips (@modified / @id:)
            ui.horizontal(|ui| {
                let search_w = (ui.available_width() - 165.0).max(150.0);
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
                    .on_hover_text(m.strings.tr("Show modified settings only", "Nur geänderte Einstellungen anzeigen"))
                    .clicked()
                {
                    if has_mod {
                        m.settings_search = m.settings_search.replace("@modified", "").trim().to_string();
                    } else if m.settings_search.trim().is_empty() {
                        m.settings_search = "@modified".to_string();
                    } else {
                        m.settings_search = format!("@modified {}", m.settings_search.trim());
                    }
                }
                if ui
                    .selectable_label(json_mode, "{ } JSON")
                    .on_hover_text(m.strings.tr("Toggle settings.json editor", "settings.json-Editor umschalten"))
                    .clicked()
                {
                    json_mode = !json_mode;
                    if json_mode {
                        let path = if workspace_scope {
                            storage::workspace_settings_path(m).unwrap_or_else(storage::user_settings_path)
                        } else {
                            storage::user_settings_path()
                        };
                        json_buf = std::fs::read_to_string(&path)
                            .unwrap_or_else(|_| storage::build_settings_json_string(ctx, m, workspace_scope));
                        json_err.clear();
                    }
                }
            });

            ui.add_space(6.0);
            // Scope-Leiste (Benutzer / Workspace) + Speichern / Reset
            ui.horizontal(|ui| {
                if ui.selectable_label(scope == 0, m.strings.tr("User", "Benutzer")).clicked() && scope != 0 {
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
                    .on_disabled_hover_text(m.strings.tr("Open a folder to configure Workspace settings", "Ordner öffnen für Workspace-Einstellungen"))
                    .clicked()
                    && scope != 1
                {
                    scope = 1;
                    if json_mode {
                        if let Some(wp) = storage::workspace_settings_path(m) {
                            json_buf = std::fs::read_to_string(&wp)
                                .unwrap_or_else(|_| storage::build_settings_json_string(ctx, m, true));
                        }
                        json_err.clear();
                    }
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !json_mode {
                        if ui
                            .button(if workspace_scope {
                                m.strings.tr("💾 Save Workspace JSON", "💾 Workspace speichern")
                            } else {
                                m.strings.tr("💾 Save settings.json", "💾 settings.json speichern")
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
                            m.default_shell_profile = crate::platform::default_shell_profile().to_string();
                            m.ui_zoom_level = 0;
                            apply_ui_zoom(ctx, 0);
                            m.status_message = m.strings.tr("Settings reset to defaults.", "Einstellungen auf Standard zurückgesetzt.").into();
                        }
                    }
                });
            });
            ui.separator();

            if json_mode {
                json_view::render(ui, ctx, m, workspace_scope, &mut json_buf, &mut json_err);
            } else {
                // Kategoriebaum (Hauptkategorien + Unterpunkte)
                type SettingsCategory<'a> = (usize, &'a str, &'a [(&'a str, &'a str)]);
                let categories: [SettingsCategory<'_>; 12] = [
                    (0, m.strings.tr("Commonly Used", "Am häufigsten verwendet"), &[]),
                    (
                        1,
                        m.strings.tr("Text Editor", "Text-Editor"),
                        &[
                            ("ed_font", m.strings.tr("Font & Lines", "Schrift & Zeilen")),
                            ("ed_cursor", m.strings.tr("Cursor", "Cursor")),
                            ("ed_assist", m.strings.tr("Indentation & Assist", "Einrückung & Hilfen")),
                            ("ed_minimap", m.strings.tr("Minimap & View", "Minimap & Ansicht")),
                        ],
                    ),
                    (2, m.strings.tr("Themes & Colors", "Designs & Farben"), &[]),
                    (
                        3,
                        m.strings.tr("Workbench", "Workbench"),
                        &[
                            ("wb_tabs", m.strings.tr("Tabs & Grouping", "Tabs & Gruppierung")),
                            ("wb_chrome", m.strings.tr("Chrome & Bars", "Leisten & Chrome")),
                        ],
                    ),
                    (4, m.strings.tr("Window", "Fenster"), &[]),
                    (
                        10,
                        m.strings.tr("Files", "Dateien"),
                        &[
                            ("files_autosave", m.strings.tr("Auto Save", "Auto-Save")),
                            ("files_eol", m.strings.tr("Line Endings", "Zeilenenden")),
                            ("files_exclude", m.strings.tr("Exclude Patterns", "Ausschlussmuster")),
                        ],
                    ),
                    (
                        11,
                        m.strings.tr("Terminal", "Terminal"),
                        &[
                            ("term_profile", m.strings.tr("Profiles", "Profile")),
                            ("term_behavior", m.strings.tr("Scrollback & Cursor", "Scrollback & Cursor")),
                        ],
                    ),
                    (
                        5,
                        m.strings.tr("Chat & AI Agent", "Chat & KI-Agent"),
                        &[("chat_context", m.strings.tr("Context & Output", "Kontext & Ausgabe"))],
                    ),
                    (
                        6,
                        m.strings.tr("Features & LSP", "Features & LSP"),
                        &[("feat_lsp", m.strings.tr("LSP, Search & Git", "LSP, Suche & Git"))],
                    ),
                    (7, m.strings.tr("Application", "Anwendung"), &[]),
                    (8, m.strings.tr("Security", "Sicherheit"), &[]),
                    (9, m.strings.tr("Extensions", "Erweiterungen"), &[]),
                ];

                let raw_q = m.settings_search.trim().to_lowercase();
                let only_modified = raw_q.contains("@modified");
                let q = raw_q.replace("@modified", "").trim().to_string();

                egui::SidePanel::left("settings_nav_panel")
                    .default_width(205.0)
                    .width_range(160.0..=260.0)
                    .resizable(true)
                    .show_inside(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("settings_cats")
                            .show(ui, |ui| {
                                for &(cat_id, label, subs) in &categories {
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
                                                        active_sub == sub_tag,
                                                        RichText::new(sub_lbl).size(11.5),
                                                    )
                                                    .clicked()
                                                {
                                                    active_sub = sub_tag.to_string();
                                                    m.settings_search.clear();
                                                }
                                            });
                                        }
                                    }
                                }
                            });
                    });

                egui::CentralPanel::default().show_inside(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("settings_body")
                        .show(ui, |ui| {
                            let cat = m.settings_category;
                            let cat_title = categories
                                .iter()
                                .find(|(id, _, _)| *id == cat)
                                .map(|(_, l, _)| *l)
                                .unwrap_or("Settings");

                            if q.is_empty() && !only_modified {
                                ui.heading(cat_title);
                            } else if only_modified && q.is_empty() {
                                ui.heading(m.strings.tr("Modified Settings", "Geänderte Einstellungen"));
                            } else {
                                ui.heading(format!(
                                    "{} \"{}\"",
                                    m.strings.tr("Search results for", "Suchergebnisse für"),
                                    q
                                ));
                            }
                            ui.add_space(10.0);

                            let mut shown = 0usize;
                            let show_legacy = !only_modified && active_sub.is_empty() && !q.starts_with("@id:");
                            if show_legacy {
                                if !q.is_empty() || cat == 0 || cat == 1 {
                                    shown += editor_tab::render(ui, ctx, m, cat, &q);
                                }
                                if !q.is_empty() || cat == 2 {
                                    shown += theme_tab::render_custom_palette(ui, ctx, m, cat, &q);
                                }
                                if !q.is_empty() || matches!(cat, 3..=5) {
                                    shown += workbench_tab::render(ui, ctx, m, cat, &q);
                                }
                                if !q.is_empty() || matches!(cat, 6..=9) {
                                    shown += system_tab::render(ui, ctx, m, cat, &q);
                                }
                                if cat == 11 && q.is_empty() {
                                    shown += render_ide_terminal_options(ui, ctx, m, "");
                                }
                            }
                            shown += sections::render_all(ui, ctx, m, sections::SectionCtx { cat, sub: &active_sub, q: &q, only_modified, workspace_scope });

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
