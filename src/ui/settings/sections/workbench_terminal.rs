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
    // WORKBENCH & TABS (cat 3, cat 4, cat 0 oder Suche)
    // --------------------------------------------------------------
    if (cat == 3 || cat == 0) && !searching {
        super::maybe_scroll_anchor(ui, ctx, "wb_tabs");
    }
    if (searching || cat == 3 || cat == 0)
        && in_sub("wb_tabs")
        && matches_setting(
            q,
            "workbench.editor.tabGrouping",
            &[
                "workbench.editor.tabs",
                "tab",
                "group",
                "gruppierung",
                "ordner",
                "typ",
                "overflow",
            ],
        )
    {
        let mut reset = false;
        let modified =
            p.tab_group_mode != def.tab_group_mode || p.tab_close_mode != def.tab_close_mode;
        shown += setting_card(
            ui,
            "workbench.editor.tabGrouping",
            m.strings.t("tr.workbench_editor_tab_grouping_overflow_559812"),
            m.strings.t("tr.group_open_editor_tabs_by_folder_or_file_type_with_26f2e4"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(m.strings.t("tr.grouping_f98231")).size(11.5));
                    ui.selectable_value(&mut p.tab_group_mode, 0, m.strings.t("tr.none_6adf97"));
                    ui.selectable_value(&mut p.tab_group_mode, 1, m.strings.t("tr.by_folder_99c379"));
                    ui.selectable_value(&mut p.tab_group_mode, 2, m.strings.t("tr.by_file_type_29db6e"));
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(m.strings.t("tr.close_button_d5b768")).size(11.5));
                    ui.selectable_value(&mut p.tab_close_mode, 0, m.strings.t("tr.always_68eec4"));
                    ui.selectable_value(&mut p.tab_close_mode, 1, m.strings.t("tr.active_tab_only_12e2a4"));
                });
            },
        );
        if reset {
            p.tab_group_mode = def.tab_group_mode;
            p.tab_close_mode = def.tab_close_mode;
        }
    }

    if (cat == 3 || cat == 4) && !searching {
        super::maybe_scroll_anchor(ui, ctx, "wb_chrome");
    }
    if (searching || cat == 3 || cat == 4)
        && in_sub("wb_chrome")
        && matches_setting(
            q,
            "workbench.chrome",
            &[
                "workbench.layout",
                "breadcrumbs",
                "status",
                "activity",
                "close",
                "bestätigung",
            ],
        )
    {
        let mut reset = false;
        let modified = p.show_breadcrumbs != def.show_breadcrumbs
            || p.show_status_bar != def.show_status_bar
            || p.show_activity_bar != def.show_activity_bar
            || p.confirm_before_close != def.confirm_before_close;
        shown += setting_card(
            ui,
            "workbench.chrome",
            m.strings.t("tr.workbench_chrome_window_confirmation_32722e"),
            m.strings.t("tr.configure_visibility_of_workbench_chrome_bars_and__a41391"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.show_breadcrumbs, "Breadcrumbs");
                    ui.checkbox(&mut p.show_status_bar, m.strings.t("tr.status_bar_778c6a"));
                    ui.checkbox(&mut p.show_activity_bar, m.strings.t("tr.activity_bar_dc21c0"));
                    ui.checkbox(&mut p.confirm_before_close, m.strings.t("tr.confirm_unsaved_close_54fd33"));
                });
            },
        );
        if reset {
            p.show_breadcrumbs = def.show_breadcrumbs;
            p.show_status_bar = def.show_status_bar;
            p.show_activity_bar = def.show_activity_bar;
            p.confirm_before_close = def.confirm_before_close;
        }
    }

    // --------------------------------------------------------------
    // TERMINAL (cat 11 oder Suche)
    // --------------------------------------------------------------
    if cat == 11 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "term_profile");
    }
    if (searching || cat == 11)
        && in_sub("term_profile")
        && matches_setting(
            q,
            "terminal.integrated.defaultProfile.linux",
            &[
                "terminal.integrated.defaultprofile",
                "shell",
                "bash",
                "zsh",
                "python",
                "profil",
            ],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "terminal.integrated.defaultProfile.linux",
            m.strings.t("tr.terminal_default_shell_profile_e7e890"),
            m.strings.t("tr.default_shell_launched_when_creating_a_new_integra_5825b9"),
            m.default_shell_profile != crate::platform::default_shell_profile(),
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    for &prof in crate::platform::default_shell_profile_names() {
                        if ui
                            .selectable_label(m.default_shell_profile == prof, prof)
                            .clicked()
                        {
                            m.default_shell_profile = prof.to_string();
                        }
                    }
                });
            },
        );
        if reset {
            m.default_shell_profile = crate::platform::default_shell_profile().to_string();
        }
    }

    if cat == 11 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "term_behavior");
    }
    if (searching || cat == 11)
        && in_sub("term_behavior")
        && matches_setting(
            q,
            "terminal.integrated.scrollback",
            &[
                "terminal.integrated.scrollback",
                "scrollback",
                "puffer",
                "zeilen",
                "cursor",
                "wrap",
            ],
        )
    {
        let mut reset = false;
        let modified = p.term_scrollback != def.term_scrollback
            || p.term_cursor_style != def.term_cursor_style
            || p.term_cursor_blink != def.term_cursor_blink
            || p.term_word_wrap != def.term_word_wrap
            || p.term_confirm_exit != def.term_confirm_exit;
        shown += setting_card(
            ui,
            "terminal.integrated.scrollback",
            m.strings.t("tr.terminal_scrollback_cursor_behavior_b986c4"),
            m.strings.t("tr.maximum_buffered_terminal_lines_cursor_style_wrapp_1fa84e"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.add(egui::Slider::new(&mut p.term_scrollback, 200..=20000).suffix(" lines"));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut p.term_cursor_style, 0, "Block");
                    ui.selectable_value(&mut p.term_cursor_style, 1, m.strings.t("tr.line_4803e6"));
                    ui.selectable_value(&mut p.term_cursor_style, 2, m.strings.t("tr.underline_852721"));
                    ui.add_space(8.0);
                    ui.checkbox(&mut p.term_cursor_blink, m.strings.t("tr.blink_cfad0a"));
                    ui.checkbox(&mut p.term_word_wrap, m.strings.t("tr.word_wrap_9a9f56"));
                    ui.checkbox(&mut p.term_confirm_exit, m.strings.t("tr.confirm_on_kill_46de57"));
                });
            },
        );
        if reset {
            p.term_scrollback = def.term_scrollback;
            p.term_cursor_style = def.term_cursor_style;
            p.term_cursor_blink = def.term_cursor_blink;
            p.term_word_wrap = def.term_word_wrap;
            p.term_confirm_exit = def.term_confirm_exit;
        }
    }

    if cat == 11 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "term_env");
    }
    if (searching || cat == 11)
        && in_sub("term_profile")
        && matches_setting(
            q,
            "terminal.integrated.environment",
            &["terminal", "font", "cwd", "ordner", "bell", "schrift"],
        )
    {
        let mut reset = false;
        let modified = (p.term_font_size - def.term_font_size).abs() > 0.05
            || p.term_cwd_mode != def.term_cwd_mode
            || p.term_bell != def.term_bell;
        shown += setting_card(
            ui,
            "terminal.integrated.environment",
            m.strings.t("tr.terminal_font_size_start_directory_bell_b5faf6"),
            m.strings.t("tr.independent_terminal_font_size_default_working_dir_af347b"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(m.strings.t("tr.font_7b3387"));
                    ui.add(egui::Slider::new(&mut p.term_font_size, 9.0..=22.0).suffix(" px"));
                    ui.separator();
                    ui.selectable_value(&mut p.term_cwd_mode, 0, m.strings.t("tr.workspace_03a219"));
                    ui.selectable_value(&mut p.term_cwd_mode, 1, m.strings.t("tr.active_file_807357"));
                    ui.selectable_value(&mut p.term_cwd_mode, 2, "Home");
                    ui.separator();
                    ui.checkbox(&mut p.term_bell, m.strings.t("tr.terminal_bell_2b5b0e"));
                });
            },
        );
        if reset {
            p.term_font_size = def.term_font_size;
            p.term_cwd_mode = def.term_cwd_mode;
            p.term_bell = def.term_bell;
        }
    }

    shown
}
