use super::super::prefs::IdePrefs;
use super::super::widgets::{matches_setting, setting_card};
use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    p: &mut IdePrefs,
    def: &IdePrefs,
    sc: super::SectionCtx<'_>,
) -> usize {
    let super::SectionCtx {
        cat,
        sub,
        q,
        only_modified,
        workspace_scope,
    } = sc;
    let _ = (sub, workspace_scope);
    let mut shown = 0usize;
    let searching = !q.is_empty() || only_modified;
    let in_sub = |_tag: &str| -> bool { true };
    let _ = &in_sub;

    // --------------------------------------------------------------
    // CHAT & AI AGENT (cat 5 oder Suche)
    // --------------------------------------------------------------
    if cat == 5 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "chat_context");
    }
    if (searching || cat == 5)
        && in_sub("chat_context")
        && matches_setting(
            q,
            "chat.agent.context",
            &[
                "chat.agent",
                "ki",
                "ai",
                "kontext",
                "context",
                "stream",
                "tool",
                "diagnose",
                "terminal",
            ],
        )
    {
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

    // --------------------------------------------------------------
    // FEATURES, LSP, SEARCH, GIT (cat 6 oder Suche)
    // --------------------------------------------------------------
    if cat == 6 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "feat_lsp");
    }
    if (searching || cat == 6)
        && in_sub("feat_lsp")
        && matches_setting(
            q,
            "features.lspSearchGit",
            &[
                "lsp",
                "hover",
                "autocomplete",
                "delay",
                "search",
                "regex",
                "git",
                "suche",
            ],
        )
    {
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

    // --------------------------------------------------------------
    // SECURITY & EXTENSIONS (cat 8, cat 9 oder Suche)
    // --------------------------------------------------------------
    if cat == 8 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "sec_trust");
    }
    if (searching || cat == 8)
        && matches_setting(
            q,
            "security.workspace.trust",
            &[
                "security.workspace.trust",
                "trust",
                "offline",
                "local",
                "sicherheit",
                "datenschutz",
            ],
        )
    {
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

    if cat == 9 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ext_settings");
    }
    if (searching || cat == 9)
        && matches_setting(
            q,
            "extensions.autoUpdate",
            &[
                "extensions.autoupdate",
                "extension",
                "erweiterung",
                "update",
            ],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "extensions.autoUpdate",
            m.strings.tr(
                "Extensions: Auto Update",
                "Erweiterungen: Automatisch aktualisieren",
            ),
            m.strings.tr(
                "Automatically check Open VSX for updates to installed extensions.",
                "Prüft Open VSX automatisch auf Updates für installierte Erweiterungen.",
            ),
            p.ext_auto_update != def.ext_auto_update,
            only_modified,
            &mut reset,
            |ui| {
                ui.add_enabled_ui(!workspace_scope, |ui| {
                    ui.checkbox(
                        &mut p.ext_auto_update,
                        m.strings.tr(
                            "Auto-check extension updates",
                            "Erweiterungs-Updates automatisch prüfen",
                        ),
                    );
                });
            },
        );
        if reset {
            p.ext_auto_update = def.ext_auto_update;
        }
    }

    if cat == 5 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "chat_behavior");
    }
    if (searching || cat == 5)
        && in_sub("chat_context")
        && matches_setting(
            q,
            "chat.agent.behavior",
            &[
                "temperature",
                "temperatur",
                "approval",
                "policy",
                "autopilot",
                "system",
                "prompt",
            ],
        )
    {
        let mut reset = false;
        let modified = (p.ai_temperature - def.ai_temperature).abs() > 0.01
            || p.ai_approval_policy != def.ai_approval_policy
            || p.ai_system_hint != def.ai_system_hint;
        shown += setting_card(
            ui,
            "chat.agent.behavior",
            m.strings.tr("Chat & Agent: Temperature, Approvals & System Hint", "Chat & Agent: Temperatur, Freigaben & System-Hinweis"),
            m.strings.tr("Model temperature, tool confirmation level, and optional custom system instruction.", "Modell-Temperatur, Bestätigungsstufe für Agent-Tools und optionaler eigener System-Hinweis."),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.strings.tr("Temperature:", "Temperatur:"));
                    ui.add(egui::Slider::new(&mut p.ai_temperature, 0.0..=1.2).fixed_decimals(2));
                    ui.separator();
                    ui.selectable_value(&mut p.ai_approval_policy, 0, m.strings.tr("Always ask", "Immer fragen"));
                    ui.selectable_value(&mut p.ai_approval_policy, 1, m.strings.tr("Smart (Write/Shell)", "Smart (Write/Shell)"));
                    ui.selectable_value(&mut p.ai_approval_policy, 2, "Auto-Pilot");
                });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut p.ai_system_hint)
                        .desired_width(420.0)
                        .hint_text(m.strings.tr("Optional system hint for all agent turns...", "Optionaler System-Hinweis für alle Agent-Antworten...")),
                );
            },
        );
        if reset {
            p.ai_temperature = def.ai_temperature;
            p.ai_approval_policy = def.ai_approval_policy;
            p.ai_system_hint = def.ai_system_hint.clone();
        }
    }

    if (searching || cat == 9)
        && matches_setting(
            q,
            "extensions.catalog",
            &[
                "openvsx",
                "registry",
                "page",
                "katalog",
                "extension",
                "erweiterung",
            ],
        )
    {
        let mut reset = false;
        let modified =
            p.ext_page_size != def.ext_page_size || p.ext_registry_url != def.ext_registry_url;
        shown += setting_card(
            ui,
            "extensions.catalog",
            m.strings.tr(
                "Extensions: Catalog Page Size & Registry",
                "Erweiterungen: Katalog-Seitengröße & Registry",
            ),
            m.strings.tr(
                "Number of extensions loaded per page and Open VSX registry base URL.",
                "Anzahl geladener Erweiterungen pro Seite und Basis-URL der Open-VSX-Registry.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.strings.tr("Page size:", "Pro Seite:"));
                    ui.selectable_value(&mut p.ext_page_size, 25, "25");
                    ui.selectable_value(&mut p.ext_page_size, 50, "50");
                    ui.selectable_value(&mut p.ext_page_size, 100, "100");
                    ui.separator();
                    ui.label("Registry:");
                    ui.add(
                        egui::TextEdit::singleline(&mut p.ext_registry_url).desired_width(240.0),
                    );
                });
            },
        );
        if reset {
            p.ext_page_size = def.ext_page_size;
            p.ext_registry_url = def.ext_registry_url.clone();
        }
    }

    shown
}
