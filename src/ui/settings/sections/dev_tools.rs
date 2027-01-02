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

    // 1. Lern-Layer & UX (cat == 5: Chat & KI-Agent)
    if cat == 5 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "chat_learning");
    }
    if (searching || cat == 5)
        && matches_setting(
            q,
            "chat.learningLayer",
            &[
                "learn", "lern", "modus", "budget", "explain", "erklär", "chat", "ki",
            ],
        )
    {
        let mut reset = false;
        let modified = p.learning_mode != def.learning_mode
            || p.learning_context_budget != def.learning_context_budget
            || p.learning_explain_hooks != def.learning_explain_hooks;
        shown += setting_card(
            ui,
            "chat.learningLayer",
            m.strings.t("tr.learning_mode_context_budget_explain_hooks_e54003"),
            m.strings.t("tr.enable_beginner_friendly_learning_hints_live_conte_d946dd"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.learning_mode, m.strings.t("tr.enable_learning_mode_0152a3"));
                    ui.checkbox(&mut p.learning_context_budget, m.strings.t("tr.show_context_budget_d9ccc9"));
                    ui.checkbox(&mut p.learning_explain_hooks, m.strings.t("tr.explain_hooks_824679"));
                });
            },
        );
        if reset {
            p.learning_mode = def.learning_mode;
            p.learning_context_budget = def.learning_context_budget;
            p.learning_explain_hooks = def.learning_explain_hooks;
        }
    }

    // 2. LSP Auto-Recovery & Auto-Installer (cat == 6: Features & LSP)
    if cat == 6 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "feat_recovery");
    }
    if (searching || cat == 6)
        && matches_setting(
            q,
            "features.lspRecoveryAndInstaller",
            &[
                "lsp",
                "recovery",
                "neustart",
                "installer",
                "paket",
                "resilienz",
            ],
        )
    {
        let mut reset = false;
        let modified = p.lsp_auto_recovery != def.lsp_auto_recovery
            || p.auto_installer_hints != def.auto_installer_hints
            || p.editor_inlay_hints != def.editor_inlay_hints
            || p.editor_signature_help != def.editor_signature_help;
        shown += setting_card(
            ui,
            "features.lspRecoveryAndInstaller",
            m.strings.t("tr.lsp_auto_recovery_package_auto_installer_7ebd31"),
            m.strings.t("tr.automatically_recover_crashed_language_servers_and_659dee"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.lsp_auto_recovery, m.strings.t("tr.lsp_auto_recovery_17776d"));
                    ui.checkbox(&mut p.auto_installer_hints, m.strings.t("tr.auto_installer_hints_317276"));
                    ui.checkbox(&mut p.editor_inlay_hints, "Inlay-Hints");
                    ui.checkbox(&mut p.editor_signature_help, "Signaturhilfe");
                });
            },
        );
        if reset {
            p.lsp_auto_recovery = def.lsp_auto_recovery;
            p.auto_installer_hints = def.auto_installer_hints;
            p.editor_inlay_hints = def.editor_inlay_hints;
            p.editor_signature_help = def.editor_signature_help;
        }
    }

    // 3. Build & Tasks (cat == 12: Build, Testing & Debug)
    if cat == 12 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "dev_build");
    }
    if (searching || cat == 12)
        && matches_setting(
            q,
            "build.tasksAndDiagnostics",
            &[
                "build", "tasks", "vscode", "cargo", "compiler", "diagnose", "fehler",
            ],
        )
    {
        let mut reset = false;
        let modified = p.build_tasks_autodiscovery != def.build_tasks_autodiscovery
            || p.build_jump_first_error != def.build_jump_first_error;
        shown += setting_card(
            ui,
            "build.tasksAndDiagnostics",
            m.strings.t("tr.build_profiles_tasks_json_error_navigation_5cbbef"),
            m.strings.t("tr.auto_discover_vscode_tasks_json_build_profiles_and_b59c57"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.build_tasks_autodiscovery,
                        m.strings.t("tr.auto_discover_vscode_tasks_json_8c8ef7"),
                    );
                    ui.checkbox(
                        &mut p.build_jump_first_error,
                        m.strings.t("tr.jump_to_first_build_error_938421"),
                    );
                });
            },
        );
        if reset {
            p.build_tasks_autodiscovery = def.build_tasks_autodiscovery;
            p.build_jump_first_error = def.build_jump_first_error;
        }
    }

    // 4. Testing & DAP (cat == 12: Build, Testing & Debug)
    if cat == 12 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "dev_testing");
    }
    if (searching || cat == 12)
        && matches_setting(
            q,
            "testing.discoveryAndDap",
            &[
                "test",
                "testing",
                "dap",
                "debug",
                "python",
                "go",
                "js",
                "cargo",
                "variablen",
            ],
        )
    {
        let mut reset = false;
        let modified = p.test_multi_lang_discovery != def.test_multi_lang_discovery
            || p.dap_auto_sync_vars != def.dap_auto_sync_vars;
        shown += setting_card(
            ui,
            "testing.discoveryAndDap",
            m.strings.t("tr.multi_language_test_discovery_dap_debug_ffd7f3"),
            m.strings.t("tr.discover_cargo_python_go_and_js_tests_automaticall_7d036a"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.test_multi_lang_discovery,
                        m.strings.t("tr.multi_language_test_discovery_c1167c"),
                    );
                    ui.checkbox(
                        &mut p.dap_auto_sync_vars,
                        m.strings.t("tr.dap_auto_sync_variable_expansion_b67edd"),
                    );
                });
            },
        );
        if reset {
            p.test_multi_lang_discovery = def.test_multi_lang_discovery;
            p.dap_auto_sync_vars = def.dap_auto_sync_vars;
        }
    }

    // 5. Git Hunks & 3-Wege-Merge (cat == 13: Git & Versionskontrolle)
    if cat == 13 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "git_diff");
    }
    if (searching || cat == 13)
        && matches_setting(
            q,
            "git.hunksAndMerge",
            &[
                "git", "hunk", "diff", "merge", "diff3", "rebase", "reflog", "konflikt",
            ],
        )
    {
        let mut reset = false;
        let modified = p.git_inline_hunks != def.git_inline_hunks
            || p.git_three_way_merge != def.git_three_way_merge;
        shown += setting_card(
            ui,
            "git.hunksAndMerge",
            m.strings.t("tr.git_editor_hunks_3_way_merge_960880"),
            m.strings.t("tr.show_inline_git_hunk_markers_in_the_editor_gutter__afe129"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.git_inline_hunks, m.strings.t("tr.editor_hunk_markers_c0b67e"));
                    ui.checkbox(&mut p.git_three_way_merge, m.strings.t("tr.3_way_merge_editor_diff3_615f46"));
                });
            },
        );
        if reset {
            p.git_inline_hunks = def.git_inline_hunks;
            p.git_three_way_merge = def.git_three_way_merge;
        }
    }

    // 6. GUI Designer (cat == 12: Build, Testing & Tools)
    if (searching || cat == 12)
        && matches_setting(
            q,
            "guiDesigner.options",
            &[
                "gui", "designer", "egui", "preview", "marker", "codegen", "layout",
            ],
        )
    {
        let mut reset = false;
        let modified = p.gui_designer_live_preview != def.gui_designer_live_preview
            || p.gui_designer_wrap_fn != def.gui_designer_wrap_fn
            || p.gui_designer_auto_sync != def.gui_designer_auto_sync
            || p.gui_designer_hot_reload != def.gui_designer_hot_reload
            || p.gui_designer_live_edit != def.gui_designer_live_edit
            || p.gui_designer_marker_tag != def.gui_designer_marker_tag;
        shown += setting_card(
            ui,
            "guiDesigner.options",
            m.strings.t("tr.gui_designer_preview_codegen_166cd5"),
            m.strings.t("tr.configure_live_preview_function_wrapper_and_marker_0f1545"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.gui_designer_live_preview, m.strings.t("tr.live_preview_7d0b61"));
                    ui.checkbox(&mut p.gui_designer_wrap_fn, m.strings.t("tr.wrap_in_pub_fn_129bbc"));
                    ui.checkbox(&mut p.gui_designer_auto_sync, m.strings.t("tr.auto_sync_to_editor_49f9ee"));
                    ui.checkbox(&mut p.gui_designer_hot_reload, m.strings.t("tr.browser_hot_reload_c6970c"));
                    ui.checkbox(&mut p.gui_designer_live_edit, m.strings.t("tr.inline_live_edit_294a8a"));
                });
                ui.horizontal(|ui| {
                    ui.label(m.strings.t("tr.marker_tag_4da293"));
                    ui.add(egui::TextEdit::singleline(&mut p.gui_designer_marker_tag).desired_width(180.0));
                });
            },
        );
        if reset {
            p.gui_designer_live_preview = def.gui_designer_live_preview;
            p.gui_designer_wrap_fn = def.gui_designer_wrap_fn;
            p.gui_designer_marker_tag = def.gui_designer_marker_tag.clone();
            p.gui_designer_auto_sync = def.gui_designer_auto_sync;
            p.gui_designer_hot_reload = def.gui_designer_hot_reload;
            p.gui_designer_live_edit = def.gui_designer_live_edit;
        }
    }


    if matches_setting(
        q,
        m.strings.t("tr.databases_discovery_engine_673a7e"),
        &["db", "database", "datenbank", "sqlite", "postgres", "mysql", "redis", "duckdb", "mongodb"],
    ) {
        let mut reset = false;
        let modified = p.db_auto_discover != def.db_auto_discover || p.db_default_engine != def.db_default_engine;
        shown += setting_card(
            ui,
            "databases.options",
            m.strings.t("tr.databases_discovery_engine_673a7e"),
            m.strings.t("tr.auto_discover_local_sqlite_duckdb_files_and_select_c754ec"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.checkbox(&mut p.db_auto_discover, m.strings.t("tr.auto_discover_workspace_databases_9c5eb0"));
                ui.horizontal(|ui| {
                    ui.label(m.strings.t("tr.default_engine_0a969c"));
                    egui::ComboBox::from_id_salt("set_db_def_engine")
                        .selected_text(p.db_default_engine.as_str())
                        .width(130.0)
                        .show_ui(ui, |ui| {
                            for eng in ["sqlite", "postgres", "mysql", "redis", "duckdb", "mongodb"] {
                                ui.selectable_value(&mut p.db_default_engine, eng.to_string(), eng);
                            }
                        });
                });
            },
        );
        if reset {
            p.db_auto_discover = def.db_auto_discover;
            p.db_default_engine = def.db_default_engine.clone();
        }
    }

    if matches_setting(
        q,
        m.strings.t("tr.project_variables_key_a130be"),
        &["vars", "variables", "variablen", "env", "template", "secrets"],
    ) {
        let mut reset = false;
        let modified = p.vars_resolve_templates != def.vars_resolve_templates || p.vars_export_env != def.vars_export_env;
        shown += setting_card(
            ui,
            "variables.options",
            m.strings.t("tr.project_variables_key_a130be"),
            m.strings.t("tr.control_key_template_resolution_in_gui_db_and_auto_8b2229"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.vars_resolve_templates, m.strings.t("tr.resolve_key_templates_7e002a"));
                    ui.checkbox(&mut p.vars_export_env, m.strings.t("tr.export_as_env_variables_e8eb7a"));
                });
            },
        );
        if reset {
            p.vars_resolve_templates = def.vars_resolve_templates;
            p.vars_export_env = def.vars_export_env;
        }
    }

    shown
}
