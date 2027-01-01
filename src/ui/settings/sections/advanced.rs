use super::super::prefs::IdePrefs;
use super::super::widgets::{matches_setting, setting_card};
use crate::model::CodeCraftModel;
use eframe::egui;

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

    // 1. Live-Web-Preview & Repo-Map (cat == 10: Dateien)
    if cat == 10 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "files_preview_repomap");
    }
    if (searching || cat == 10)
        && matches_setting(
            q,
            "files.previewAndRepoMap",
            &[
                "preview",
                "web",
                "reload",
                "repomap",
                "gitignore",
                "token",
                "budget",
            ],
        )
    {
        let mut reset = false;
        let modified = p.web_preview_auto_reload != def.web_preview_auto_reload
            || p.repo_map_respect_gitignore != def.repo_map_respect_gitignore
            || p.repo_map_token_budget != def.repo_map_token_budget;
        shown += setting_card(
            ui,
            "files.previewAndRepoMap",
            m.strings.t("tr.web_preview_repo_map_budget_5aacce"),
            m.strings.t("tr.auto_reload_live_web_preview_and_configure_gitigno_2a20ad"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.web_preview_auto_reload, m.strings.t("tr.auto_reload_web_preview_214358"));
                    ui.checkbox(&mut p.repo_map_respect_gitignore, m.strings.t("tr.respect_gitignore_89f547"));
                    ui.label(m.strings.t("tr.repo_map_tokens_30224b"));
                    ui.add(egui::Slider::new(&mut p.repo_map_token_budget, 500..=32000));
                });
            },
        );
        if reset {
            p.web_preview_auto_reload = def.web_preview_auto_reload;
            p.repo_map_respect_gitignore = def.repo_map_respect_gitignore;
            p.repo_map_token_budget = def.repo_map_token_budget;
        }
    }

    // 2. Multi-Role-Agent, Auto-Router & Capability-Gates (cat == 5: Chat & KI-Agent)
    if cat == 5 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "chat_routing");
    }
    if (searching || cat == 5)
        && matches_setting(
            q,
            "chat.agent.routingAndGates",
            &[
                "router",
                "pipeline",
                "planner",
                "coder",
                "reviewer",
                "capability",
                "gate",
                "write",
                "limit",
            ],
        )
    {
        let mut reset = false;
        let modified = p.ai_auto_router != def.ai_auto_router
            || p.ai_pipeline_enabled != def.ai_pipeline_enabled
            || p.ai_capability_gates != def.ai_capability_gates
            || p.ai_max_write_files != def.ai_max_write_files;
        shown += setting_card(
            ui,
            "chat.agent.routingAndGates",
            m.strings.t("tr.auto_router_pipeline_capability_gates_e70cf4"),
            m.strings.t("tr.configure_automatic_task_routing_planner_coder_rev_bcbbe0"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.ai_auto_router, m.strings.t("tr.auto_task_router_c77a4e"));
                    ui.checkbox(&mut p.ai_pipeline_enabled, m.strings.t("tr.planner_coder_reviewer_d54f73"));
                    ui.checkbox(&mut p.ai_capability_gates, m.strings.t("tr.capability_gates_s_m_l_5d2895"));
                    ui.label(m.strings.t("tr.max_files_run_17b1a7"));
                    ui.add(egui::DragValue::new(&mut p.ai_max_write_files).range(1..=50));
                });
            },
        );
        if reset {
            p.ai_auto_router = def.ai_auto_router;
            p.ai_pipeline_enabled = def.ai_pipeline_enabled;
            p.ai_capability_gates = def.ai_capability_gates;
            p.ai_max_write_files = def.ai_max_write_files;
        }
    }

    // 3. Remote-SSH-LSP (cat == 6: Features & LSP)
    if cat == 6 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "feat_ssh_lsp");
    }
    if (searching || cat == 6)
        && matches_setting(
            q,
            "features.remoteSshLsp",
            &["ssh", "remote", "lsp", "stdio", "host", "timeout"],
        )
    {
        let mut reset = false;
        let modified = p.lsp_ssh_enabled != def.lsp_ssh_enabled
            || p.lsp_ssh_host != def.lsp_ssh_host
            || p.lsp_ssh_timeout_ms != def.lsp_ssh_timeout_ms;
        shown += setting_card(
            ui,
            "features.remoteSshLsp",
            m.strings.t("tr.remote_ssh_lsp_stdio_c606ae"),
            m.strings.t("tr.run_language_servers_over_ssh_stdio_with_a_default_d1b3a7"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.lsp_ssh_enabled, m.strings.t("tr.enable_remote_ssh_lsp_9f5437"));
                    ui.label("Host:");
                    ui.add(
                        egui::TextEdit::singleline(&mut p.lsp_ssh_host)
                            .desired_width(180.0)
                            .hint_text("user@dev-host"),
                    );
                    ui.label("Timeout:");
                    ui.add(egui::Slider::new(&mut p.lsp_ssh_timeout_ms, 1000..=30000).suffix(" ms"));
                });
            },
        );
        if reset {
            p.lsp_ssh_enabled = def.lsp_ssh_enabled;
            p.lsp_ssh_host = def.lsp_ssh_host.clone();
            p.lsp_ssh_timeout_ms = def.lsp_ssh_timeout_ms;
        }
    }

    // 4. Hybrid-Sync-Hub (cat == 7: Anwendung)
    if cat == 7 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "app_sync_hub");
    }
    if (searching || cat == 7)
        && matches_setting(
            q,
            "application.hybridSyncHub",
            &["sync", "hub", "lan", "port", "token", "remote", "github"],
        )
    {
        let mut reset = false;
        let modified = p.sync_lan_hub_enabled != def.sync_lan_hub_enabled
            || p.sync_lan_port != def.sync_lan_port
            || p.sync_require_token != def.sync_require_token
            || p.sync_remote_url != def.sync_remote_url;
        shown += setting_card(
            ui,
            "application.hybridSyncHub",
            m.strings.t("tr.hybrid_sync_hub_lan_remote_a6aecc"),
            m.strings.t("tr.configure_the_local_lan_sync_hub_port_x_codecraft__97f43e"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.sync_lan_hub_enabled, m.strings.t("tr.enable_lan_sync_hub_3de370"));
                    ui.label("Port:");
                    ui.add(egui::DragValue::new(&mut p.sync_lan_port).range(1024..=65535));
                    ui.checkbox(&mut p.sync_require_token, m.strings.t("tr.require_x_codecraft_token_7e959d"));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label("Remote URL:");
                    ui.add(
                        egui::TextEdit::singleline(&mut p.sync_remote_url)
                            .desired_width(300.0)
                            .hint_text("https://..."),
                    );
                });
            },
        );
        if reset {
            p.sync_lan_hub_enabled = def.sync_lan_hub_enabled;
            p.sync_lan_port = def.sync_lan_port;
            p.sync_require_token = def.sync_require_token;
            p.sync_remote_url = def.sync_remote_url.clone();
        }
    }

    // 5. Sandbox & Signaturprüfung (cat == 8: Sicherheit)
    if cat == 8 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "sec_sandbox");
    }
    if (searching || cat == 8)
        && matches_setting(
            q,
            "security.sandboxAndSignatures",
            &[
                "sandbox", "bwrap", "unshare", "net", "readonly", "signatur", "manifest", "ed25519",
            ],
        )
    {
        let mut reset = false;
        let modified = p.sandbox_bwrap_enabled != def.sandbox_bwrap_enabled
            || p.sandbox_unshare_net != def.sandbox_unshare_net
            || p.sandbox_readonly_mounts != def.sandbox_readonly_mounts
            || p.security_strict_manifest_sig != def.security_strict_manifest_sig;
        shown += setting_card(
            ui,
            "security.sandboxAndSignatures",
            m.strings.t("tr.sandbox_bwrap_manifest_signatures_3382a9"),
            m.strings.t("tr.isolate_agent_commands_with_bubblewrap_unshare_net_269a61"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.sandbox_bwrap_enabled, m.strings.t("tr.process_sandbox_bwrap_seatbelt_win_c7b1b1"));
                    ui.checkbox(&mut p.sandbox_unshare_net, "--unshare-net");
                    ui.checkbox(&mut p.sandbox_readonly_mounts, m.strings.t("tr.read_only_system_mounts_6276e9"));
                    ui.checkbox(&mut p.security_strict_manifest_sig, m.strings.t("tr.strict_ed25519_signatures_7e47bf"));
                });
            },
        );
        if reset {
            p.sandbox_bwrap_enabled = def.sandbox_bwrap_enabled;
            p.sandbox_unshare_net = def.sandbox_unshare_net;
            p.sandbox_readonly_mounts = def.sandbox_readonly_mounts;
            p.security_strict_manifest_sig = def.security_strict_manifest_sig;
        }
    }

    // 6. Tastenkürzel / Keybindings (cat == 14)
    if cat == 14 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "keys_editor");
    }
    if (searching || cat == 14)
        && matches_setting(
            q,
            "keybindings.editor",
            &[
                "key",
                "shortcut",
                "tastenkürzel",
                "keybinding",
                "ctrl+k",
                "comment",
                "quick open",
            ],
        )
    {
        let mut reset = false;
        let modified = p.kb_inline_ai != def.kb_inline_ai
            || p.kb_toggle_comment != def.kb_toggle_comment
            || p.kb_move_line_up != def.kb_move_line_up
            || p.kb_quick_open != def.kb_quick_open;
        shown += setting_card(
            ui,
            "keybindings.editor",
            m.strings.t("tr.keybindings_editor_navigation_f0389c"),
            m.strings.t("tr.customize_core_editor_shortcuts_for_inline_ai_edit_c446cd"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                egui::Grid::new("kb_editor_grid").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
                    ui.label(m.strings.t("tr.inline_ai_edit_3a7c42"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_inline_ai).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.toggle_line_comment_be8c6d"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_toggle_comment).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.move_line_up_388f34"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_move_line_up).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.quick_open_file_ec9140"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_quick_open).desired_width(130.0));
                    ui.end_row();
                });
            },
        );
        if reset {
            p.kb_inline_ai = def.kb_inline_ai.clone();
            p.kb_toggle_comment = def.kb_toggle_comment.clone();
            p.kb_move_line_up = def.kb_move_line_up.clone();
            p.kb_quick_open = def.kb_quick_open.clone();
        }
    }

    if cat == 14 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "keys_tools");
    }
    if (searching || cat == 14)
        && matches_setting(
            q,
            "keybindings.tools",
            &[
                "key",
                "shortcut",
                "tastenkürzel",
                "build",
                "symbol",
                "terminal",
                "settings",
            ],
        )
    {
        let mut reset = false;
        let modified = p.kb_run_build != def.kb_run_build
            || p.kb_go_to_symbol != def.kb_go_to_symbol
            || p.kb_toggle_terminal != def.kb_toggle_terminal
            || p.kb_open_settings != def.kb_open_settings;
        shown += setting_card(
            ui,
            "keybindings.tools",
            m.strings.t("tr.keybindings_build_symbols_panels_fe1c61"),
            m.strings.t("tr.customize_shortcuts_for_build_tasks_go_to_symbol_i_51418a"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                egui::Grid::new("kb_tools_grid").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
                    ui.label(m.strings.t("tr.run_build_task_3f0927"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_run_build).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.go_to_symbol_b4abd4"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_go_to_symbol).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.toggle_terminal_4ede38"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_toggle_terminal).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.t("tr.open_settings_5b305c"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_open_settings).desired_width(130.0));
                    ui.end_row();
                });
            },
        );
        if reset {
            p.kb_run_build = def.kb_run_build.clone();
            p.kb_go_to_symbol = def.kb_go_to_symbol.clone();
            p.kb_toggle_terminal = def.kb_toggle_terminal.clone();
            p.kb_open_settings = def.kb_open_settings.clone();
        }
    }

    shown
}
