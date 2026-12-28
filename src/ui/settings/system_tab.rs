use eframe::egui;
use crate::controller;
use crate::model::{CodeCraftModel, SidebarMode};
use super::{matches_query, setting_header};

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;

    // Features (cat == 6): Inline Error Lens & Snippets
    if (!q.is_empty() || cat == 6) && matches_query(q, &["feature", "lsp", "error", "snippet", "diagnose"]) {
        shown += 1;
        let mut inline_err: bool = ctx.data_mut(|d| *d.get_temp_mut_or(egui::Id::new("cc_inline_err"), true));
        setting_header(
            ui,
            m.strings.tr("Diagnostics & Snippets", "Diagnose & Codeausschnitte"),
            m.strings.tr(
                "Control inline error hints and edit your user snippets.",
                "Steuert Inline-Fehlerhinweise und öffnet deine Benutzer-Snippets.",
            ),
        );
        ui.checkbox(&mut inline_err, m.strings.tr("Inline Error Lens", "Inline-Fehleranzeige"));
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_inline_err"), inline_err));
        ui.add_space(6.0);
        if ui.button(m.strings.tr("Open User Snippets (snippets.json)", "Benutzer-Snippets öffnen (snippets.json)")).clicked() {
            controller::open_or_create_user_snippets(m, ctx);
        }
        ui.add_space(14.0);
    }

    // Application (cat == 7): Settings Sync & Updates
    if (!q.is_empty() || cat == 7) && matches_query(q, &["application", "anwendung", "sync", "update", "version"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Settings Sync & Updates", "Einstellungssynchronisierung & Updates"),
            m.strings.tr(
                "Export/import your local configuration bundle or check for new releases.",
                "Exportiert/importiert dein lokales Konfigurationspaket oder sucht nach neuen Releases.",
            ),
        );
        ui.horizontal(|ui| {
            if ui.button(m.strings.tr("Open Settings Sync...", "Settings Sync öffnen...")).clicked() {
                m.show_settings_sync = true;
            }
            if ui.button(m.strings.tr("Check for Updates...", "Nach Updates suchen...")).clicked() {
                controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/releases");
                m.status_message = m.strings.tr("Current version: CodeCraft v0.1.0", "Aktuelle Version: CodeCraft v0.1.0").into();
            }
        });
        #[cfg(feature = "maintainer-qa")]
        {
            ui.add_space(8.0);
            if ui.button(m.strings.t("settings.open_qa_audit")).clicked() {
                crate::model::open_self_test(m);
            }
        }
        ui.add_space(14.0);
    }

    // Security (cat == 8): Local-first privacy info
    if (!q.is_empty() || cat == 8) && matches_query(q, &["security", "sicherheit", "privacy", "datenschutz", "local"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Privacy & Workspace Trust", "Datenschutz & Arbeitsbereich-Vertrauen"),
            m.strings.tr(
                "CodeCraft stores settings and sync bundles locally in ~/.config/codecraft/ with zero telemetry.",
                "CodeCraft speichert Einstellungen und Sync-Pakete lokal in ~/.config/codecraft/ ohne Telemetrie.",
            ),
        );
        if ui.button(m.strings.tr("Open Privacy Statement", "Datenschutzhinweis öffnen")).clicked() {
            controller::help_open_privacy(m);
        }
        ui.add_space(14.0);
    }

    // Extensions (cat == 9): Open VSX Marketplace & Local Plugins
    if (!q.is_empty() || cat == 9) && matches_query(q, &["extension", "erweiterung", "plugin", "openvsx"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Extensions (Open VSX & Local)", "Erweiterungen (Open VSX & Lokal)"),
            m.strings.tr(
                "Browse Open VSX extensions or reload local themes and snippets from ~/.codecraft/extensions/.",
                "Durchsuche Open-VSX-Erweiterungen oder lade lokale Themes & Snippets aus ~/.codecraft/extensions/ neu.",
            ),
        );
        ui.horizontal(|ui| {
            if ui.button(m.strings.tr("Open Extensions Sidebar", "Erweiterungen-Sidebar öffnen")).clicked() {
                m.show_left_sidebar = true;
                m.sidebar_mode = SidebarMode::Extensions;
                if !m.ext_initial_loaded {
                    m.ext_initial_loaded = true;
                    controller::search_openvsx(m);
                }
            }
            if ui.button(m.strings.tr("Reload Local Themes & Snippets", "Lokale Themes & Snippets neu laden")).clicked() {
                controller::load_local_themes_and_snippets(m);
                m.status_message = m.strings.tr("Local extensions reloaded.", "Lokale Erweiterungen neu geladen.").into();
            }
        });
        ui.add_space(14.0);
    }

    shown += super::render_chat_flags(ui, m, q);

    shown
}
