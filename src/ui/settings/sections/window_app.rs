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
            m.strings.t("tr.ai_agent_context_response_ux_362331"),
            m.strings.t("tr.choose_which_ide_context_is_shared_with_the_agent__951247"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.ai_include_diagnostics, m.strings.t("tr.include_lsp_diagnostics_94c21f"));
                    ui.checkbox(&mut p.ai_include_terminal, m.strings.t("tr.include_last_terminal_output_c60509"));
                    ui.checkbox(&mut p.ai_compact_tools, m.strings.t("tr.collapsible_tool_blocks_b46421"));
                    ui.checkbox(&mut p.ai_stream_responses, m.strings.t("tr.stream_responses_357423"));
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Slider::new(&mut p.ai_max_context_lines, 50..=2000)
                        .text(m.strings.t("tr.max_context_lines_0333dd")),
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
            m.strings.t("tr.lsp_search_git_defaults_cd8b34"),
            m.strings.t("tr.configure_hover_tooltips_completion_debounce_works_36dae6"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.lsp_hover_popups, m.strings.t("tr.lsp_hover_popups_04a30f"));
                    ui.checkbox(&mut p.search_case_sensitive, m.strings.t("tr.search_case_sensitive_99fc80"));
                    ui.checkbox(&mut p.search_regex_default, m.strings.t("tr.search_regex_default_6f90d3"));
                    ui.checkbox(&mut p.git_auto_refresh, m.strings.t("tr.git_auto_refresh_8caadc"));
                });
                ui.add_space(4.0);
                ui.add(
                    egui::Slider::new(&mut p.lsp_autocomplete_delay_ms, 0..=500)
                        .suffix(" ms")
                        .text(m.strings.t("tr.autocomplete_delay_bfe7a9")),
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
            m.strings.t("tr.security_workspace_trust_offline_ai_a3b644"),
            m.strings.t("tr.protect_untrusted_folders_and_optionally_restrict__b024b3"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                if workspace_scope {
                    ui.label(RichText::new(m.strings.t("tr.application_security_settings_can_only_be_changed__4da13f")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                }
                ui.add_enabled_ui(!workspace_scope, |ui| {
                    ui.checkbox(&mut p.security_workspace_trust, m.strings.t("tr.enable_workspace_trust_f6d544"));
                    ui.checkbox(&mut p.security_local_only_ai, m.strings.t("tr.local_only_ai_mode_block_cloud_apis_f8351b"));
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
            m.strings.t("tr.extensions_auto_update_ad492a"),
            m.strings.t("tr.automatically_check_open_vsx_for_updates_to_instal_92535f"),
            p.ext_auto_update != def.ext_auto_update,
            only_modified,
            &mut reset,
            |ui| {
                ui.add_enabled_ui(!workspace_scope, |ui| {
                    ui.checkbox(
                        &mut p.ext_auto_update,
                        m.strings.t("tr.auto_check_extension_updates_296f56"),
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
            m.strings.t("tr.chat_agent_temperature_approvals_system_hint_cb1a34"),
            m.strings.t("tr.model_temperature_tool_confirmation_level_and_opti_d61522"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.strings.t("tr.temperature_0cf80c"));
                    ui.add(egui::Slider::new(&mut p.ai_temperature, 0.0..=1.2).fixed_decimals(2));
                    ui.separator();
                    ui.selectable_value(&mut p.ai_approval_policy, 0, m.strings.t("tr.always_ask_2dd6b5"));
                    ui.selectable_value(&mut p.ai_approval_policy, 1, m.strings.t("tr.smart_write_shell_832d58"));
                    ui.selectable_value(&mut p.ai_approval_policy, 2, "Auto-Pilot");
                });
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut p.ai_system_hint)
                        .desired_width(420.0)
                        .hint_text(m.strings.t("tr.optional_system_hint_for_all_agent_turns_b1953e")),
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
            m.strings.t("tr.extensions_catalog_page_size_registry_42e8a2"),
            m.strings.t("tr.number_of_extensions_loaded_per_page_and_open_vsx__389409"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.strings.t("tr.page_size_f91aee"));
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
