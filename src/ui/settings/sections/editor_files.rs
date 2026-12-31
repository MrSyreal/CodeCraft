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
            m.strings.tr("Editor: Font Family", "Editor: Schriftart"),
            m.strings.tr(
                "Controls the monospace font family used in the code editor.",
                "Legt die Monospace-Schriftart im Code-Editor fest.",
            ),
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
            m.strings.tr("Editor: Line Height", "Editor: Zeilenhöhe"),
            m.strings.tr(
                "Controls line height multiplier in the editor.",
                "Steuert den Zeilenhöhen-Faktor im Editor.",
            ),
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
                .tr("Editor: Line Numbers", "Editor: Zeilennummern"),
            m.strings.tr(
                "Controls the display of line numbers (On, Relative, Off).",
                "Steuert die Anzeige der Zeilennummern (An, Relativ, Aus).",
            ),
            p.line_numbers != def.line_numbers,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.line_numbers, 0, m.strings.tr("On", "An"));
                    ui.selectable_value(
                        &mut p.line_numbers,
                        1,
                        m.strings.tr("Relative", "Relativ"),
                    );
                    ui.selectable_value(&mut p.line_numbers, 2, m.strings.tr("Off", "Aus"));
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
            m.strings.tr(
                "Editor: Cursor Style & Blinking",
                "Editor: Cursor-Stil & Blinken",
            ),
            m.strings.tr(
                "Controls the cursor shape and blinking animation.",
                "Legt Form und Blinken des Textcursors fest.",
            ),
            p.cursor_style != def.cursor_style || p.cursor_blinking != def.cursor_blinking,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut p.cursor_style, 0, m.strings.tr("Line", "Linie"));
                    ui.selectable_value(&mut p.cursor_style, 1, "Block");
                    ui.selectable_value(
                        &mut p.cursor_style,
                        2,
                        m.strings.tr("Underline", "Unterstrich"),
                    );
                    ui.add_space(10.0);
                    ui.checkbox(&mut p.cursor_blinking, m.strings.tr("Blinking", "Blinkend"));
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
            m.strings.tr("Editor: Indentation & Smart Editing", "Editor: Einrückung & Eingabehilfen"),
            m.strings.tr("Insert spaces on Tab, colorize matching brackets, auto-close HTML tags and commit characters.", "Leerzeichen statt Tab, farbige Klammerpaare, HTML-Auto-Close-Tags und Commit-Zeichen (;)."),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.insert_spaces, m.strings.tr("Insert Spaces", "Leerzeichen statt Tabs"));
                    ui.checkbox(&mut p.bracket_colorization, m.strings.tr("Bracket Pair Colorization", "Klammerpaare einfärben"));
                    ui.checkbox(&mut p.html_auto_close, m.strings.tr("HTML Auto-Close Tags", "HTML-Tags auto-schließen"));
                    ui.checkbox(&mut p.commit_chars, m.strings.tr("Accept on Commit Characters (;)", "Commit-Zeichen (;) aktiv"));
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
                .tr("Editor: Minimap Width", "Editor: Minimap-Breite"),
            m.strings.tr(
                "Width of the code minimap strip on the right edge of the editor.",
                "Breite der Code-Minimap am rechten Editorrand in Pixeln.",
            ),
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
            m.strings.tr(
                "Files: Auto Save Mode & Delay",
                "Dateien: Auto-Save-Modus & Verzögerung",
            ),
            m.strings.tr(
                "Controls when dirty editors are automatically saved.",
                "Legt fest, wann geänderte Dateien automatisch gespeichert werden.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut p.auto_save_mode, 0, m.strings.tr("Off", "Aus"));
                    ui.selectable_value(
                        &mut p.auto_save_mode,
                        1,
                        m.strings.tr("After Delay", "Nach Verzögerung"),
                    );
                    ui.selectable_value(
                        &mut p.auto_save_mode,
                        2,
                        m.strings.tr("On Focus Change", "Bei Fokusverlust"),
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
            m.strings.tr(
                "Files: Line Endings & Save Cleanup",
                "Dateien: Zeilenenden & Bereinigung",
            ),
            m.strings.tr(
                "Default end-of-line character and automatic whitespace cleanup on save.",
                "Standard-Zeilenende und automatische Bereinigung beim Speichern.",
            ),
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
                        m.strings.tr(
                            "Trim Trailing Whitespace",
                            "Nachfolgende Leerzeichen entfernen",
                        ),
                    );
                    ui.checkbox(
                        &mut p.insert_final_newline,
                        m.strings
                            .tr("Insert Final Newline", "Abschluss-Zeilenumbruch einfügen"),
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
                .tr("Files: Exclude Patterns", "Dateien: Ausschlussmuster"),
            m.strings.tr(
                "Comma-separated folders ignored by workspace search and quick open.",
                "Kommagetrennte Ordner, die in der Suche & Schnellauswahl ignoriert werden.",
            ),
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
            m.strings.tr(
                "Editor: Rendering & Wrap Column",
                "Editor: Darstellung & Umbruch-Spalte",
            ),
            m.strings.tr(
                "Font ligatures, smooth scrolling, and word-wrap guide column.",
                "Schrift-Ligaturen, sanftes Scrollen und Zielspalte für den Wortumbruch.",
            ),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        &mut p.font_ligatures,
                        m.strings.tr("Font ligatures", "Schrift-Ligaturen"),
                    );
                    ui.checkbox(
                        &mut p.smooth_scrolling,
                        m.strings.tr("Smooth scrolling", "Sanftes Scrollen"),
                    );
                    ui.label(m.strings.tr("Wrap column:", "Umbruch-Spalte:"));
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
            m.strings.tr("Editor: Whitespace & Auto-Quotes", "Editor: Leerzeichen-Modus & Auto-Quotes"),
            m.strings.tr("Controls whitespace visibility mode and automatic closing quotes.", "Steuert den Sichtbarkeitsmodus für Leerzeichen und automatische Anführungszeichen."),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut p.render_whitespace_mode, 0, m.strings.tr("Off", "Aus"));
                    ui.selectable_value(&mut p.render_whitespace_mode, 1, m.strings.tr("Boundary", "Rand/Auswahl"));
                    ui.selectable_value(&mut p.render_whitespace_mode, 2, m.strings.tr("All", "Alle"));
                    ui.separator();
                    ui.checkbox(&mut p.auto_closing_quotes, m.strings.tr("Auto-close quotes", "Anführungszeichen schließen"));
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
            m.strings.tr("Files: Hot Exit, Encoding & Search Limit", "Dateien: Hot-Exit, Kodierung & Suchlimit"),
            m.strings.tr("Remember unsaved tabs on exit, default file encoding, and max file size for workspace search.", "Ungespeicherte Tabs merken, Standard-Kodierung und max. Dateigröße in KB für die Suche."),
            modified,
            only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.files_hot_exit, m.strings.tr("Hot Exit", "Hot-Exit aktiv"));
                    ui.separator();
                    ui.selectable_value(&mut p.files_encoding, 0, "UTF-8");
                    ui.selectable_value(&mut p.files_encoding, 1, "UTF-8 BOM");
                    ui.selectable_value(&mut p.files_encoding, 2, "ISO-8859-1");
                    ui.separator();
                    ui.label(m.strings.tr("Max search KB:", "Max. KB:"));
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
