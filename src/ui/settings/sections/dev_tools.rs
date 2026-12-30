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
            m.strings.tr("Learning Mode, Context Budget & Explain Hooks", "Lern-Modus, Kontext-Budget & Erklär-Hooks"),
            m.strings.tr(
                "Enable beginner-friendly learning hints, live context budget meter, and inline explain hooks.",
                "Aktiviert den Lern-Modus (Standard: aus), die Kontext-Budget-Anzeige und Erklär-Hooks.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.learning_mode, m.strings.tr("Enable Learning Mode", "Lern-Modus aktivieren"));
                    ui.checkbox(&mut p.learning_context_budget, m.strings.tr("Show context budget", "Kontext-Budget anzeigen"));
                    ui.checkbox(&mut p.learning_explain_hooks, m.strings.tr("Explain hooks", "Erklär-Hooks aktiv"));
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
            || p.auto_installer_hints != def.auto_installer_hints;
        shown += setting_card(
            ui,
            "features.lspRecoveryAndInstaller",
            m.strings.tr("LSP Auto-Recovery & Package Auto-Installer", "LSP Auto-Recovery & Auto-Installer"),
            m.strings.tr(
                "Automatically recover crashed language servers and suggest install commands for missing packages.",
                "Startet abgestürzte Sprachserver automatisch neu und schlägt Installationsbefehle für fehlende Pakete vor.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.lsp_auto_recovery, m.strings.tr("LSP Auto-Recovery", "LSP Auto-Recovery aktiv"));
                    ui.checkbox(&mut p.auto_installer_hints, m.strings.tr("Auto-Installer hints", "Auto-Installer-Vorschläge"));
                });
            },
        );
        if reset {
            p.lsp_auto_recovery = def.lsp_auto_recovery;
            p.auto_installer_hints = def.auto_installer_hints;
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
            m.strings.tr("Build Profiles, tasks.json & Error Navigation", "Build-Profile, tasks.json & Fehler-Sprung"),
            m.strings.tr(
                "Auto-discover .vscode/tasks.json build profiles and jump directly to the first compiler error.",
                "Erkennt .vscode/tasks.json-Profile automatisch und springt direkt zum ersten Compiler-Fehler.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.build_tasks_autodiscovery,
                        m.strings.tr("Auto-discover .vscode/tasks.json", ".vscode/tasks.json automatisch erkennen"),
                    );
                    ui.checkbox(
                        &mut p.build_jump_first_error,
                        m.strings.tr("Jump to first build error", "Zum ersten Build-Fehler springen"),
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
            m.strings.tr("Multi-Language Test Discovery & DAP Debug", "Multi-Sprach-Test-Discovery & DAP-Debug"),
            m.strings.tr(
                "Discover Cargo, Python, Go, and JS tests automatically and sync DAP variable expansion.",
                "Erkennt Cargo-, Python-, Go- & JS-Tests automatisch und synchronisiert die DAP-Variablen-Expansion.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.test_multi_lang_discovery,
                        m.strings.tr("Multi-language test discovery", "Multi-Sprach-Test-Discovery"),
                    );
                    ui.checkbox(
                        &mut p.dap_auto_sync_vars,
                        m.strings.tr("DAP auto-sync & variable expansion", "DAP Auto-Sync & Variablen-Expansion"),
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
            m.strings.tr("Git: Editor Hunks & 3-Way Merge", "Git: Editor-Hunks & 3-Wege-Merge"),
            m.strings.tr(
                "Show inline git hunk markers in the editor gutter and use the 3-way merge view for conflicts.",
                "Zeigt Git-Hunk-Markierungen am Editorrand und nutzt die 3-Wege-Merge-Ansicht bei Konflikten.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.git_inline_hunks, m.strings.tr("Editor hunk markers", "Editor-Hunk-Markierungen"));
                    ui.checkbox(&mut p.git_three_way_merge, m.strings.tr("3-Way Merge editor (diff3)", "3-Wege-Merge-Editor (diff3)"));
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
            m.strings.tr("GUI Designer: Preview & Codegen", "GUI-Designer: Vorschau & Code-Generator"),
            m.strings.tr(
                "Configure live preview, function wrapper, and marker tag for generated egui blocks.",
                "Steuert Live-Vorschau, Funktions-Wrapper und Marker-Tag für generierte egui-Blöcke.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.gui_designer_live_preview, m.strings.tr("Live preview", "Live-Vorschau"));
                    ui.checkbox(&mut p.gui_designer_wrap_fn, m.strings.tr("Wrap in pub fn", "In pub fn einbetten"));
                    ui.checkbox(&mut p.gui_designer_auto_sync, m.strings.tr("Auto-Sync to Editor", "Auto-Sync in Editor"));
                    ui.checkbox(&mut p.gui_designer_hot_reload, m.strings.tr("Browser Hot-Reload", "Browser-Live-Reload"));
                    ui.checkbox(&mut p.gui_designer_live_edit, m.strings.tr("Inline Live-Edit", "Live-Edit (Doppelklick)"));
                });
                ui.horizontal(|ui| {
                    ui.label(m.strings.tr("Marker tag:", "Marker-Tag:"));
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
        m.strings.tr("Databases: Discovery & Engine", "Datenbanken: Erkennung & Engine"),
        &["db", "database", "datenbank", "sqlite", "postgres", "mysql", "redis", "duckdb", "mongodb"],
    ) {
        let mut reset = false;
        let modified = p.db_auto_discover != def.db_auto_discover || p.db_default_engine != def.db_default_engine;
        shown += setting_card(
            ui,
            "databases.options",
            m.strings.tr("Databases: Discovery & Engine", "Datenbanken: Erkennung & Engine"),
            m.strings.tr(
                "Auto-discover local SQLite/DuckDB files and select the default engine for new profiles.",
                "Erkennt lokale SQLite-/DuckDB-Dateien automatisch und legt die Standard-Engine für neue Profile fest.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.checkbox(&mut p.db_auto_discover, m.strings.tr("Auto-discover workspace databases", "Workspace-Datenbanken automatisch erkennen"));
                ui.horizontal(|ui| {
                    ui.label(m.strings.tr("Default engine:", "Standard-Engine:"));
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
        m.strings.tr("Project Variables ({{key}})", "Projekt-Variablen ({{key}})"),
        &["vars", "variables", "variablen", "env", "template", "secrets"],
    ) {
        let mut reset = false;
        let modified = p.vars_resolve_templates != def.vars_resolve_templates || p.vars_export_env != def.vars_export_env;
        shown += setting_card(
            ui,
            "variables.options",
            m.strings.tr("Project Variables ({{key}})", "Projekt-Variablen ({{key}})"),
            m.strings.tr(
                "Control {{key}} template resolution in GUI/DB and automatic ENV export from .codecraft/vars.json.",
                "Steuert die {{key}}-Auflösung in GUI/DB sowie den automatischen ENV-Export aus .codecraft/vars.json.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.vars_resolve_templates, m.strings.tr("Resolve {{key}} templates", "{{key}}-Platzhalter auflösen"));
                    ui.checkbox(&mut p.vars_export_env, m.strings.tr("Export as ENV variables", "Als ENV-Variablen exportieren"));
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
