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
    render_text_editor(ui, ctx, m, p, def, sc) + render_files_autosave(ui, ctx, m, p, def, sc)
}

/// Texteditor-Optionen: Schrift, Cursor, Whitespace, Quotes.
fn render_text_editor(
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
    // TEXT EDITOR EXTRAS (cat 1 oder Suche)
    // --------------------------------------------------------------
    if cat == 1 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ed_font");
    }
    if (searching || cat == 1)
        && in_sub("ed_font")
        && matches_setting(
            q,
            "editor.fontFamily",
            &[
                "editor.fontfamily",
                "font",
                "schriftart",
                "mono",
                "jetbrains",
            ],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "editor.fontFamily",
            m.strings.t("tr.editor_font_family_a1498e"),
            m.strings.t("tr.controls_the_monospace_font_family_used_in_the_cod_48a327"),
            p.font_family != def.font_family,
            only_modified,
            &mut reset,
            |ui| {
                ui.add(egui::TextEdit::singleline(&mut p.font_family).desired_width(280.0));
            },
        );
        if reset {
            p.font_family = def.font_family.clone();
        }
    }

    if (searching || cat == 1)
        && in_sub("ed_font")
        && matches_setting(
            q,
            "editor.lineHeight",
            &["editor.lineheight", "line height", "zeilenhöhe", "spacing"],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "editor.lineHeight",
            m.strings.t("tr.editor_line_height_ee1f8f"),
            m.strings.t("tr.controls_line_height_multiplier_in_the_editor_97cc0e"),
            (p.line_height - def.line_height).abs() > 0.01,
            only_modified,
            &mut reset,
            |ui| {
                ui.add(egui::Slider::new(&mut p.line_height, 1.0..=2.2).fixed_decimals(2));
            },
        );
        if reset {
            p.line_height = def.line_height;
        }
    }

    if (searching || cat == 1)
        && in_sub("ed_font")
        && matches_setting(
            q,
            "editor.lineNumbers",
            &[
                "editor.linenumbers",
                "line numbers",
                "zeilennummern",
                "relativ",
            ],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "editor.lineNumbers",
            m.strings
                .t("tr.editor_line_numbers_6de52b"),
            m.strings.t("tr.controls_the_display_of_line_numbers_on_relative_o_050a1f"),
            p.line_numbers != def.line_numbers,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.line_numbers, 0, m.strings.t("tr.on_521c36"));
                    ui.selectable_value(
                        &mut p.line_numbers,
                        1,
                        m.strings.t("tr.relative_2ca946"),
                    );
                    ui.selectable_value(&mut p.line_numbers, 2, m.strings.t("tr.off_d15305"));
                });
            },
        );
        if reset {
            p.line_numbers = def.line_numbers;
        }
    }

    if cat == 1 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ed_cursor");
    }
    if (searching || cat == 1)
        && in_sub("ed_cursor")
        && matches_setting(
            q,
            "editor.cursorStyle",
            &["editor.cursorstyle", "cursor", "blink", "block", "linie"],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "editor.cursorStyle",
            m.strings.t("tr.editor_cursor_style_blinking_3cec74"),
            m.strings.t("tr.controls_the_cursor_shape_and_blinking_animation_ba074b"),
            p.cursor_style != def.cursor_style || p.cursor_blinking != def.cursor_blinking,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.cursor_style, 0, m.strings.t("tr.line_4803e6"));
                    ui.selectable_value(&mut p.cursor_style, 1, "Block");
                    ui.selectable_value(
                        &mut p.cursor_style,
                        2,
                        m.strings.t("tr.underline_852721"),
                    );
                    ui.add_space(10.0);
                    ui.checkbox(&mut p.cursor_blinking, m.strings.t("tr.blinking_d366ec"));
                });
            },
        );
        if reset {
            p.cursor_style = def.cursor_style;
            p.cursor_blinking = def.cursor_blinking;
        }
    }

    if cat == 1 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ed_assist");
    }
    if (searching || cat == 1)
        && in_sub("ed_assist")
        && matches_setting(
            q,
            "editor.editingAssist",
            &[
                "editor.insertspaces",
                "spaces",
                "tabs",
                "einrückung",
                "bracket",
                "html",
                "commit",
            ],
        )
    {
        let mut reset = false;
        let modified = p.insert_spaces != def.insert_spaces
            || p.bracket_colorization != def.bracket_colorization
            || p.html_auto_close != def.html_auto_close
            || p.commit_chars != def.commit_chars;
        shown += setting_card(
            ui,
            "editor.editingAssist",
            m.strings.t("tr.editor_indentation_smart_editing_7f87da"),
            m.strings.t("tr.insert_spaces_on_tab_colorize_matching_brackets_au_9adf59"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.insert_spaces, m.strings.t("tr.insert_spaces_25c27a"));
                    ui.checkbox(&mut p.bracket_colorization, m.strings.t("tr.bracket_pair_colorization_a822f7"));
                    ui.checkbox(&mut p.html_auto_close, m.strings.t("tr.html_auto_close_tags_145ffa"));
                    ui.checkbox(&mut p.commit_chars, m.strings.t("tr.accept_on_commit_characters_9624ea"));
                });
            },
        );
        if reset {
            p.insert_spaces = def.insert_spaces;
            p.bracket_colorization = def.bracket_colorization;
            p.html_auto_close = def.html_auto_close;
            p.commit_chars = def.commit_chars;
        }
    }

    if cat == 1 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ed_minimap");
    }
    if (searching || cat == 1)
        && in_sub("ed_minimap")
        && matches_setting(
            q,
            "editor.minimap.maxColumn",
            &["editor.minimap", "minimap", "breite", "width"],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "editor.minimap.maxColumn",
            m.strings
                .t("tr.editor_minimap_width_98f3bc"),
            m.strings.t("tr.width_of_the_code_minimap_strip_on_the_right_edge__e7a558"),
            (p.minimap_width - def.minimap_width).abs() > 0.5,
            only_modified,
            &mut reset,
            |ui| {
                ui.add(egui::Slider::new(&mut p.minimap_width, 40.0..=110.0).suffix(" px"));
            },
        );
        if reset {
            p.minimap_width = def.minimap_width;
        }
    }

    shown
}

/// Dateien: Auto-Save, Zeilenenden, Kodierung, Hot-Exit, Suchlimit.
fn render_files_autosave(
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
    // FILES & AUTO-SAVE (cat 10, cat 0 oder Suche)
    // --------------------------------------------------------------
    if (cat == 10 || cat == 0) && !searching {
        super::maybe_scroll_anchor(ui, ctx, "files_autosave");
    }
    if (searching || cat == 10 || cat == 0)
        && in_sub("files_autosave")
        && matches_setting(
            q,
            "files.autoSave",
            &[
                "files.autosave",
                "autosave",
                "speichern",
                "delay",
                "verzögerung",
            ],
        )
    {
        let mut reset = false;
        let modified = p.auto_save_mode != def.auto_save_mode
            || p.auto_save_delay_ms != def.auto_save_delay_ms;
        shown += setting_card(
            ui,
            "files.autoSave",
            m.strings.t("tr.files_auto_save_mode_delay_fa9805"),
            m.strings.t("tr.controls_when_dirty_editors_are_automatically_save_b33b55"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut p.auto_save_mode, 0, m.strings.t("tr.off_d15305"));
                    ui.selectable_value(
                        &mut p.auto_save_mode,
                        1,
                        m.strings.t("tr.after_delay_ea0e46"),
                    );
                    ui.selectable_value(
                        &mut p.auto_save_mode,
                        2,
                        m.strings.t("tr.on_focus_change_dc9141"),
                    );
                });
                if p.auto_save_mode == 1 {
                    ui.add_space(4.0);
                    ui.add(egui::Slider::new(&mut p.auto_save_delay_ms, 200..=5000).suffix(" ms"));
                }
            },
        );
        if reset {
            p.auto_save_mode = def.auto_save_mode;
            p.auto_save_delay_ms = def.auto_save_delay_ms;
        }
    }

    if cat == 10 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "files_eol");
    }
    if (searching || cat == 10)
        && in_sub("files_eol")
        && matches_setting(
            q,
            "files.eol",
            &[
                "files.eol",
                "eol",
                "lf",
                "crlf",
                "zeilenende",
                "whitespace",
                "newline",
            ],
        )
    {
        let mut reset = false;
        let modified = p.default_eol != def.default_eol
            || p.trim_trailing_ws != def.trim_trailing_ws
            || p.insert_final_newline != def.insert_final_newline;
        shown += setting_card(
            ui,
            "files.eol",
            m.strings.t("tr.files_line_endings_save_cleanup_8864db"),
            m.strings.t("tr.default_end_of_line_character_and_automatic_whites_308052"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.default_eol, 0, "LF (\n · Linux/macOS)");
                    ui.selectable_value(&mut p.default_eol, 1, "CRLF (\r\n · Windows)");
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.trim_trailing_ws,
                        m.strings.t("tr.trim_trailing_whitespace_78474e"),
                    );
                    ui.checkbox(
                        &mut p.insert_final_newline,
                        m.strings
                            .t("tr.insert_final_newline_cb85a2"),
                    );
                });
            },
        );
        if reset {
            p.default_eol = def.default_eol;
            p.trim_trailing_ws = def.trim_trailing_ws;
            p.insert_final_newline = def.insert_final_newline;
        }
    }

    if cat == 10 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "files_exclude");
    }
    if (searching || cat == 10)
        && in_sub("files_exclude")
        && matches_setting(
            q,
            "files.exclude",
            &[
                "files.exclude",
                "exclude",
                "ausschluss",
                "ignore",
                "target",
                "node_modules",
            ],
        )
    {
        let mut reset = false;
        shown += setting_card(
            ui,
            "files.exclude",
            m.strings
                .t("tr.files_exclude_patterns_a51009"),
            m.strings.t("tr.comma_separated_folders_ignored_by_workspace_searc_5621d8"),
            p.files_exclude != def.files_exclude,
            only_modified,
            &mut reset,
            |ui| {
                ui.add(egui::TextEdit::singleline(&mut p.files_exclude).desired_width(340.0));
            },
        );
        if reset {
            p.files_exclude = def.files_exclude.clone();
        }
    }

    if cat == 1 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "ed_rendering");
    }
    if (searching || cat == 1)
        && in_sub("ed_font")
        && matches_setting(
            q,
            "editor.rendering",
            &["ligature", "smooth", "scroll", "wrap", "spalte", "column"],
        )
    {
        let mut reset = false;
        let modified = p.font_ligatures != def.font_ligatures
            || p.smooth_scrolling != def.smooth_scrolling
            || p.word_wrap_column != def.word_wrap_column;
        shown += setting_card(
            ui,
            "editor.rendering",
            m.strings.t("tr.editor_rendering_wrap_column_d25583"),
            m.strings.t("tr.font_ligatures_smooth_scrolling_and_word_wrap_guid_5599b9"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.font_ligatures,
                        m.strings.t("tr.font_ligatures_1d8657"),
                    );
                    ui.checkbox(
                        &mut p.smooth_scrolling,
                        m.strings.t("tr.smooth_scrolling_d3c238"),
                    );
                    ui.label(m.strings.t("tr.wrap_column_6f808d"));
                    ui.add(egui::Slider::new(&mut p.word_wrap_column, 60..=200));
                });
            },
        );
        if reset {
            p.font_ligatures = def.font_ligatures;
            p.smooth_scrolling = def.smooth_scrolling;
            p.word_wrap_column = def.word_wrap_column;
        }
    }

    if (searching || cat == 1)
        && in_sub("ed_assist")
        && matches_setting(
            q,
            "editor.whitespaceAndQuotes",
            &["whitespace", "leerzeichen", "quotes", "anführungszeichen"],
        )
    {
        let mut reset = false;
        let modified = p.render_whitespace_mode != def.render_whitespace_mode
            || p.auto_closing_quotes != def.auto_closing_quotes;
        shown += setting_card(
            ui,
            "editor.whitespaceAndQuotes",
            m.strings.t("tr.editor_whitespace_auto_quotes_5d196c"),
            m.strings.t("tr.controls_whitespace_visibility_mode_and_automatic__6c6ef1"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut p.render_whitespace_mode, 0, m.strings.t("tr.off_d15305"));
                    ui.selectable_value(&mut p.render_whitespace_mode, 1, m.strings.t("tr.boundary_e234de"));
                    ui.selectable_value(&mut p.render_whitespace_mode, 2, m.strings.t("tr.all_b1c94c"));
                    ui.separator();
                    ui.checkbox(&mut p.auto_closing_quotes, m.strings.t("tr.auto_close_quotes_c974b5"));
                });
            },
        );
        if reset {
            p.render_whitespace_mode = def.render_whitespace_mode;
            p.auto_closing_quotes = def.auto_closing_quotes;
        }
    }

    if cat == 10 && !searching {
        super::maybe_scroll_anchor(ui, ctx, "files_encoding");
    }
    if (searching || cat == 10)
        && in_sub("files_exclude")
        && matches_setting(
            q,
            "files.hotExitAndEncoding",
            &["hot", "exit", "encoding", "utf", "size", "suche"],
        )
    {
        let mut reset = false;
        let modified = p.files_hot_exit != def.files_hot_exit
            || p.files_encoding != def.files_encoding
            || p.files_max_search_kb != def.files_max_search_kb;
        shown += setting_card(
            ui,
            "files.hotExitAndEncoding",
            m.strings.t("tr.files_hot_exit_encoding_search_limit_61bdeb"),
            m.strings.t("tr.remember_unsaved_tabs_on_exit_default_file_encodin_c05176"),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.files_hot_exit, m.strings.t("tr.hot_exit_a50888"));
                    ui.separator();
                    ui.selectable_value(&mut p.files_encoding, 0, "UTF-8");
                    ui.selectable_value(&mut p.files_encoding, 1, "UTF-8 BOM");
                    ui.selectable_value(&mut p.files_encoding, 2, "ISO-8859-1");
                    ui.separator();
                    ui.label(m.strings.t("tr.max_search_kb_da855a"));
                    ui.add(egui::Slider::new(&mut p.files_max_search_kb, 128..=16384));
                });
            },
        );
        if reset {
            p.files_hot_exit = def.files_hot_exit;
            p.files_encoding = def.files_encoding;
            p.files_max_search_kb = def.files_max_search_kb;
        }
    }

    shown
}
