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
            m.strings.tr("Web Preview & Repo-Map Budget", "Web-Vorschau & Repo-Map-Budget"),
            m.strings.tr(
                "Auto-reload live web preview and configure .gitignore filtering and token budget for the Repo-Map.",
                "Automatisches Neuladen der Live-Web-Vorschau sowie .gitignore-Filter und Token-Budget der Repo-Map.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.web_preview_auto_reload, m.strings.tr("Auto-reload Web Preview", "Web-Vorschau automatisch neu laden"));
                    ui.checkbox(&mut p.repo_map_respect_gitignore, m.strings.tr("Respect .gitignore", ".gitignore beachten"));
                    ui.label(m.strings.tr("Repo-Map tokens:", "Repo-Map Tokens:"));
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
            m.strings.tr("Auto-Router, Pipeline & Capability Gates", "Auto-Router, Pipeline & Capability-Gates"),
            m.strings.tr(
                "Configure automatic task routing, Planner->Coder->Reviewer pipeline, model capability gates, and write limits.",
                "Steuert den Aufgaben-Router, die Planner→Coder→Reviewer-Pipeline, Modell-Capability-Gates und das Datei-Schreiblimit.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.ai_auto_router, m.strings.tr("Auto task router", "Aufgaben-Router aktiv"));
                    ui.checkbox(&mut p.ai_pipeline_enabled, m.strings.tr("Planner → Coder → Reviewer", "Planner → Coder → Reviewer"));
                    ui.checkbox(&mut p.ai_capability_gates, m.strings.tr("Capability gates (S/M/L)", "Capability-Gates (S/M/L)"));
                    ui.label(m.strings.tr("Max files/run:", "Max. Dateien:"));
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
            m.strings.tr("Remote SSH LSP (stdio)", "Remote-SSH-LSP (stdio)"),
            m.strings.tr(
                "Run language servers over SSH stdio with a default target host and handshake timeout.",
                "Startet Sprachserver über SSH-stdio mit Standard-Zielhost und Verbindungs-Timeout.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.lsp_ssh_enabled, m.strings.tr("Enable Remote SSH LSP", "Remote-SSH-LSP aktivieren"));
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
            m.strings.tr("Hybrid Sync Hub (LAN & Remote)", "Hybrid-Sync-Hub (LAN & Remote)"),
            m.strings.tr(
                "Configure the local LAN sync hub port, X-CodeCraft-Token protection, and remote manifest URL.",
                "Konfiguriert den lokalen LAN-Sync-Hub-Port, X-CodeCraft-Token-Schutz und eine Remote-Sync-URL.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.sync_lan_hub_enabled, m.strings.tr("Enable LAN Sync Hub", "LAN-Sync-Hub aktiv"));
                    ui.label("Port:");
                    ui.add(egui::DragValue::new(&mut p.sync_lan_port).range(1024..=65535));
                    ui.checkbox(&mut p.sync_require_token, m.strings.tr("Require X-CodeCraft-Token", "X-CodeCraft-Token erzwingen"));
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
            m.strings.tr("Sandbox (bwrap) & Manifest Signatures", "Sandbox (bwrap) & Manifest-Signaturen"),
            m.strings.tr(
                "Isolate agent commands with bubblewrap (--unshare-net, read-only mounts) and enforce Ed25519 manifest signatures.",
                "Isoliert Agent-Befehle per bubblewrap (--unshare-net, Read-Only-Mounts) und erzwingt Ed25519-Manifest-Signaturen.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.sandbox_bwrap_enabled, m.strings.tr("Process Sandbox (bwrap / Seatbelt / Win)", "Prozess-Sandbox (bwrap / Seatbelt / Win)"));
                    ui.checkbox(&mut p.sandbox_unshare_net, "--unshare-net");
                    ui.checkbox(&mut p.sandbox_readonly_mounts, m.strings.tr("Read-only system mounts", "Read-Only-Mounts"));
                    ui.checkbox(&mut p.security_strict_manifest_sig, m.strings.tr("Strict Ed25519 signatures", "Strikte Ed25519-Signaturprüfung"));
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
            m.strings.tr("Keybindings: Editor & Navigation", "Tastenkürzel: Editor & Navigation"),
            m.strings.tr(
                "Customize core editor shortcuts for inline AI edit, comments, line movement, and quick open.",
                "Passe zentrale Editor-Shortcuts für Inline-KI-Edit, Kommentare, Zeilen-Tausch und Schnellauswahl an.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                egui::Grid::new("kb_editor_grid").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
                    ui.label(m.strings.tr("Inline AI Edit:", "Inline-KI-Edit:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_inline_ai).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Toggle Line Comment:", "Zeile kommentieren:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_toggle_comment).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Move Line Up:", "Zeile nach oben:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_move_line_up).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Quick Open File:", "Datei-Schnellauswahl:"));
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
            m.strings.tr("Keybindings: Build, Symbols & Panels", "Tastenkürzel: Build, Symbole & Panels"),
            m.strings.tr(
                "Customize shortcuts for build tasks, go-to-symbol, integrated terminal, and settings.",
                "Passe Shortcuts für Build-Tasks, Symbol-Sprung, integriertes Terminal und Einstellungen an.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                egui::Grid::new("kb_tools_grid").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
                    ui.label(m.strings.tr("Run Build Task:", "Build-Task starten:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_run_build).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Go to Symbol:", "Zu Symbol springen:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_go_to_symbol).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Toggle Terminal:", "Terminal umschalten:"));
                    ui.add(egui::TextEdit::singleline(&mut p.kb_toggle_terminal).desired_width(130.0));
                    ui.end_row();
                    ui.label(m.strings.tr("Open Settings:", "Einstellungen öffnen:"));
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
