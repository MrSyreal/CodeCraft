use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;
use super::super::prefs::IdePrefs;
use super::super::widgets::{matches_setting, setting_card};

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    p: &mut IdePrefs,
    def: &IdePrefs,
    cat: usize,
    sub: &str,
    q: &str,
    only_modified: bool,
    workspace_scope: bool,
) -> usize {
    let _ = (ctx, workspace_scope);
    let mut shown = 0usize;
    let searching = !q.is_empty() || only_modified;
    let in_sub = |tag: &str| -> bool { searching || sub.is_empty() || sub == tag };
    let _ = &in_sub;

    // --------------------------------------------------------------
    // CHAT & AI AGENT (cat 5 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 5 {
        if in_sub("chat_context") && matches_setting(q, "chat.agent.context", &["chat.agent", "ki", "ai", "kontext", "context", "stream", "tool", "diagnose", "terminal"]) {
            let mut reset = false;
            let modified = p.ai_include_diagnostics != def.ai_include_diagnostics
                || p.ai_include_terminal != def.ai_include_terminal
                || p.ai_compact_tools != def.ai_compact_tools
                || p.ai_stream_responses != def.ai_stream_responses
                || p.ai_max_context_lines != def.ai_max_context_lines;
            shown += setting_card(
                ui,
                "chat.agent.context",
                m.strings.tr("AI Agent: Context & Response UX", "KI-Agent: Kontext-Tiefe & Ausgabe"),
                m.strings.tr("Choose which IDE context is shared with the agent and how responses render.", "Legt fest, welcher IDE-Kontext automatisch übergeben wird und wie Antworten erscheinen."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut p.ai_include_diagnostics, m.strings.tr("Include LSP Diagnostics", "LSP-Diagnosen anhängen"));
                        ui.checkbox(&mut p.ai_include_terminal, m.strings.tr("Include Last Terminal Output", "Letzten Terminal-Output anhängen"));
                        ui.checkbox(&mut p.ai_compact_tools, m.strings.tr("Collapsible Tool Blocks", "Einklappbare Tool-Blöcke"));
                        ui.checkbox(&mut p.ai_stream_responses, m.strings.tr("Stream Responses", "Antworten streamen"));
                    });
                    ui.add_space(4.0);
                    ui.add(
                        egui::Slider::new(&mut p.ai_max_context_lines, 50..=2000)
                            .text(m.strings.tr("Max Context Lines", "Max. Kontext-Zeilen")),
                    );
                },
            );
            if reset {
                p.ai_include_diagnostics = def.ai_include_diagnostics;
                p.ai_include_terminal = def.ai_include_terminal;
                p.ai_compact_tools = def.ai_compact_tools;
                p.ai_stream_responses = def.ai_stream_responses;
                p.ai_max_context_lines = def.ai_max_context_lines;
            }
        }
    }

    // --------------------------------------------------------------
    // FEATURES, LSP, SEARCH, GIT (cat 6 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 6 {
        if in_sub("feat_lsp") && matches_setting(q, "features.lspSearchGit", &["lsp", "hover", "autocomplete", "delay", "search", "regex", "git", "suche"]) {
            let mut reset = false;
            let modified = p.lsp_hover_popups != def.lsp_hover_popups
                || p.lsp_autocomplete_delay_ms != def.lsp_autocomplete_delay_ms
                || p.search_case_sensitive != def.search_case_sensitive
                || p.search_regex_default != def.search_regex_default
                || p.git_auto_refresh != def.git_auto_refresh;
            shown += setting_card(
                ui,
                "features.lspSearchGit",
                m.strings.tr("LSP, Search & Git Defaults", "LSP-, Such- & Git-Standardwerte"),
                m.strings.tr("Configure hover tooltips, completion debounce, workspace search defaults, and Git auto-refresh.", "Steuert Hover-Popups, Autocomplete-Verzögerung, Such-Defaults und automatischen Git-Status."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut p.lsp_hover_popups, m.strings.tr("LSP Hover Popups", "LSP-Hover-Popups"));
                        ui.checkbox(&mut p.search_case_sensitive, m.strings.tr("Search: Case Sensitive", "Suche: Groß-/Kleinschreibung"));
                        ui.checkbox(&mut p.search_regex_default, m.strings.tr("Search: Regex Default", "Suche: Regex standardmäßig"));
                        ui.checkbox(&mut p.git_auto_refresh, m.strings.tr("Git: Auto Refresh", "Git: Auto-Aktualisierung"));
                    });
                    ui.add_space(4.0);
                    ui.add(
                        egui::Slider::new(&mut p.lsp_autocomplete_delay_ms, 0..=500)
                            .suffix(" ms")
                            .text(m.strings.tr("Autocomplete Delay", "Autocomplete-Verzögerung")),
                    );
                },
            );
            if reset {
                p.lsp_hover_popups = def.lsp_hover_popups;
                p.lsp_autocomplete_delay_ms = def.lsp_autocomplete_delay_ms;
                p.search_case_sensitive = def.search_case_sensitive;
                p.search_regex_default = def.search_regex_default;
                p.git_auto_refresh = def.git_auto_refresh;
            }
        }
    }

    // --------------------------------------------------------------
    // SECURITY & EXTENSIONS (cat 8, cat 9 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 8 {
        if matches_setting(q, "security.workspace.trust", &["security.workspace.trust", "trust", "offline", "local", "sicherheit", "datenschutz"]) {
            let mut reset = false;
            let modified = p.security_workspace_trust != def.security_workspace_trust
                || p.security_local_only_ai != def.security_local_only_ai;
            shown += setting_card(
                ui,
                "security.workspace.trust",
                m.strings.tr("Security: Workspace Trust & Offline AI", "Sicherheit: Workspace-Vertrauen & Offline-KI"),
                m.strings.tr("Protect untrusted folders and optionally restrict AI calls to local models (Ollama) only.", "Schützt fremde Ordner vor Auto-Tasks und beschränkt KI optional auf rein lokale Modelle (Ollama)."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    if workspace_scope {
                        ui.label(RichText::new(m.strings.tr(
                            "Application security settings can only be changed in User scope.",
                            "Sicherheitseinstellungen können nur in den Benutzereinstellungen geändert werden.",
                        )).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                    }
                    ui.add_enabled_ui(!workspace_scope, |ui| {
                        ui.checkbox(&mut p.security_workspace_trust, m.strings.tr("Enable Workspace Trust", "Workspace-Vertrauen aktivieren"));
                        ui.checkbox(&mut p.security_local_only_ai, m.strings.tr("Local-Only AI Mode (block cloud APIs)", "Nur-Lokale-KI-Modus (Cloud-APIs sperren)"));
                    });
                },
            );
            if reset {
                p.security_workspace_trust = def.security_workspace_trust;
                p.security_local_only_ai = def.security_local_only_ai;
            }
        }
    }

    if searching || cat == 9 {
        if matches_setting(q, "extensions.autoUpdate", &["extensions.autoupdate", "extension", "erweiterung", "update"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "extensions.autoUpdate",
                m.strings.tr("Extensions: Auto Update", "Erweiterungen: Automatisch aktualisieren"),
                m.strings.tr("Automatically check Open VSX for updates to installed extensions.", "Prüft Open VSX automatisch auf Updates für installierte Erweiterungen."),
                p.ext_auto_update != def.ext_auto_update,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add_enabled_ui(!workspace_scope, |ui| {
                        ui.checkbox(&mut p.ext_auto_update, m.strings.tr("Auto-check extension updates", "Erweiterungs-Updates automatisch prüfen"));
                    });
                },
            );
            if reset { p.ext_auto_update = def.ext_auto_update; }
        }
    }

    shown
}
