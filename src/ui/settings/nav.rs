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
            m.strings.tr("Commonly Used", "Am häufigsten verwendet"),
            &[
                (
                    "common_ui",
                    m.strings.tr("Language & Theme", "Sprache & Design"),
                ),
                (
                    "common_editor",
                    m.strings.tr("Editor & Auto-Save", "Editor & Auto-Save"),
                ),
            ],
        ),
        (
            1,
            m.strings.tr("Text Editor", "Text-Editor"),
            &[
                ("ed_font", m.strings.tr("Font & Lines", "Schrift & Zeilen")),
                (
                    "ed_rendering",
                    m.strings.tr("Rendering & Wrap", "Darstellung & Umbruch"),
                ),
                ("ed_cursor", m.strings.tr("Cursor", "Cursor")),
                (
                    "ed_assist",
                    m.strings.tr("Indentation & Assist", "Einrückung & Hilfen"),
                ),
                (
                    "ed_minimap",
                    m.strings.tr("Minimap & View", "Minimap & Ansicht"),
                ),
            ],
        ),
        (
            2,
            m.strings.tr("Themes & Colors", "Designs & Farben"),
            &[
                ("theme_preset", m.strings.tr("Base Theme", "Basis-Design")),
                ("theme_accent", m.strings.tr("Accent Color", "Akzentfarbe")),
                (
                    "theme_areas",
                    m.strings.tr("Customize Areas", "Bereiche anpassen"),
                ),
                (
                    "theme_branding",
                    m.strings.tr("Logo & App Icon", "Logo & App-Icon"),
                ),
            ],
        ),
        (
            3,
            m.strings.tr("Workbench", "Workbench"),
            &[
                ("wb_profile", m.strings.tr("Profile", "Profil")),
                (
                    "wb_tabs",
                    m.strings.tr("Tabs & Grouping", "Tabs & Gruppierung"),
                ),
                (
                    "wb_chrome",
                    m.strings.tr("Chrome & Bars", "Leisten & Chrome"),
                ),
            ],
        ),
        (
            4,
            m.strings.tr("Window", "Fenster"),
            &[
                (
                    "win_panels",
                    m.strings.tr("Panel Visibility", "Panel-Sichtbarkeit"),
                ),
                (
                    "win_zoom",
                    m.strings.tr("Zoom & Startup", "Zoom & Startverhalten"),
                ),
            ],
        ),
        (
            10,
            m.strings.tr("Files", "Dateien"),
            &[
                ("files_autosave", m.strings.tr("Auto Save", "Auto-Save")),
                ("files_eol", m.strings.tr("Line Endings", "Zeilenenden")),
                (
                    "files_exclude",
                    m.strings.tr("Exclude Patterns", "Ausschlussmuster"),
                ),
                (
                    "files_encoding",
                    m.strings.tr("Hot Exit & Encoding", "Hot-Exit & Kodierung"),
                ),
                (
                    "files_preview_repomap",
                    m.strings
                        .tr("Web Preview & Repo-Map", "Web-Vorschau & Repo-Map"),
                ),
            ],
        ),
        (
            11,
            m.strings.tr("Terminal", "Terminal"),
            &[
                ("term_profile", m.strings.tr("Profiles", "Profile")),
                (
                    "term_env",
                    m.strings
                        .tr("Font, Folder & Bell", "Schrift, Ordner & Signal"),
                ),
                (
                    "term_behavior",
                    m.strings.tr("Scrollback & Cursor", "Scrollback & Cursor"),
                ),
            ],
        ),
        (
            5,
            m.strings.tr("Chat & AI Agent", "Chat & KI-Agent"),
            &[
                (
                    "chat_provider",
                    m.strings.tr("Context & Providers", "Kontext & Anbieter"),
                ),
                (
                    "chat_safety",
                    m.strings.tr("Safety & Limits", "Sicherheit & Limits"),
                ),
                (
                    "chat_context",
                    m.strings.tr("Context & Output", "Ausgabe & Kontext"),
                ),
                (
                    "chat_behavior",
                    m.strings
                        .tr("Temperature & Approvals", "Temperatur & Freigaben"),
                ),
                (
                    "chat_routing",
                    m.strings
                        .tr("Router, Pipeline & Gates", "Router, Pipeline & Gates"),
                ),
                (
                    "chat_learning",
                    m.strings.tr("Learning Mode", "Lern-Modus & Erklärungen"),
                ),
            ],
        ),
        (
            6,
            m.strings.tr("Features & LSP", "Features & LSP"),
            &[
                (
                    "feat_diag",
                    m.strings
                        .tr("Diagnostics & Snippets", "Diagnose & Snippets"),
                ),
                (
                    "feat_lsp",
                    m.strings.tr("LSP, Search & Git", "LSP, Suche & Git"),
                ),
                (
                    "feat_recovery",
                    m.strings
                        .tr("LSP Recovery & Installer", "LSP-Resilienz & Installer"),
                ),
                (
                    "feat_ssh_lsp",
                    m.strings.tr("Remote SSH LSP", "Remote-SSH-LSP"),
                ),
            ],
        ),
        (
            12,
            m.strings
                .tr("Build, Testing & Debug", "Build, Testing & Debug"),
            &[
                ("dev_build", m.strings.tr("Build & Tasks", "Build & Tasks")),
                (
                    "dev_testing",
                    m.strings.tr("Testing & DAP", "Testing & DAP"),
                ),
            ],
        ),
        (
            13,
            m.strings
                .tr("Git & Version Control", "Git & Versionskontrolle"),
            &[(
                "git_diff",
                m.strings.tr("Hunks & 3-Way Merge", "Hunks & 3-Wege-Merge"),
            )],
        ),
        (
            7,
            m.strings.tr("Application", "Anwendung"),
            &[
                (
                    "app_general",
                    m.strings.tr("Sync & Updates", "Sync & Updates"),
                ),
                (
                    "app_sync_hub",
                    m.strings.tr("Hybrid Sync Hub", "Hybrid-Sync-Hub"),
                ),
            ],
        ),
        (
            8,
            m.strings.tr("Security", "Sicherheit"),
            &[
                ("sec_privacy", m.strings.tr("Privacy", "Datenschutz")),
                (
                    "sec_trust",
                    m.strings
                        .tr("Workspace Trust & AI", "Workspace-Vertrauen & KI"),
                ),
                (
                    "sec_sandbox",
                    m.strings.tr("Sandbox & Signatures", "Sandbox & Signaturen"),
                ),
            ],
        ),
        (
            9,
            m.strings.tr("Extensions", "Erweiterungen"),
            &[
                (
                    "ext_general",
                    m.strings.tr("General & Paths", "Allgemein & Pfade"),
                ),
                ("ext_installed", m.strings.tr("Installed", "Installiert")),
                (
                    "ext_catalog",
                    m.strings.tr("Catalog / Open VSX", "Katalog / Open VSX"),
                ),
                (
                    "ext_settings",
                    m.strings
                        .tr("Auto-Update & Registry", "Auto-Update & Registry"),
                ),
            ],
        ),
        (
            14,
            m.strings.tr("Keybindings", "Tastenkürzel"),
            &[
                (
                    "keys_editor",
                    m.strings.tr("Editor & Navigation", "Editor & Navigation"),
                ),
                (
                    "keys_tools",
                    m.strings
                        .tr("Build, Symbols & Panels", "Build, Symbole & Panels"),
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
