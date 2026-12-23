use eframe::egui;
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
    // TEXT EDITOR EXTRAS (cat 1 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 1 {
        if in_sub("ed_font") && matches_setting(q, "editor.fontFamily", &["editor.fontfamily", "font", "schriftart", "mono", "jetbrains"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "editor.fontFamily",
                m.strings.tr("Editor: Font Family", "Editor: Schriftart"),
                m.strings.tr("Controls the monospace font family used in the code editor.", "Legt die Monospace-Schriftart im Code-Editor fest."),
                p.font_family != def.font_family,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.font_family).desired_width(280.0));
                },
            );
            if reset { p.font_family = def.font_family.clone(); }
        }

        if in_sub("ed_font") && matches_setting(q, "editor.lineHeight", &["editor.lineheight", "line height", "zeilenhöhe", "spacing"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "editor.lineHeight",
                m.strings.tr("Editor: Line Height", "Editor: Zeilenhöhe"),
                m.strings.tr("Controls line height multiplier in the editor.", "Steuert den Zeilenhöhen-Faktor im Editor."),
                (p.line_height - def.line_height).abs() > 0.01,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add(egui::Slider::new(&mut p.line_height, 1.0..=2.2).fixed_decimals(2));
                },
            );
            if reset { p.line_height = def.line_height; }
        }

        if in_sub("ed_font") && matches_setting(q, "editor.lineNumbers", &["editor.linenumbers", "line numbers", "zeilennummern", "relativ"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "editor.lineNumbers",
                m.strings.tr("Editor: Line Numbers", "Editor: Zeilennummern"),
                m.strings.tr("Controls the display of line numbers (On, Relative, Off).", "Steuert die Anzeige der Zeilennummern (An, Relativ, Aus)."),
                p.line_numbers != def.line_numbers,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut p.line_numbers, 0, m.strings.tr("On", "An"));
                        ui.selectable_value(&mut p.line_numbers, 1, m.strings.tr("Relative", "Relativ"));
                        ui.selectable_value(&mut p.line_numbers, 2, m.strings.tr("Off", "Aus"));
                    });
                },
            );
            if reset { p.line_numbers = def.line_numbers; }
        }

        if in_sub("ed_cursor") && matches_setting(q, "editor.cursorStyle", &["editor.cursorstyle", "cursor", "blink", "block", "linie"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "editor.cursorStyle",
                m.strings.tr("Editor: Cursor Style & Blinking", "Editor: Cursor-Stil & Blinken"),
                m.strings.tr("Controls the cursor shape and blinking animation.", "Legt Form und Blinken des Textcursors fest."),
                p.cursor_style != def.cursor_style || p.cursor_blinking != def.cursor_blinking,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut p.cursor_style, 0, m.strings.tr("Line", "Linie"));
                        ui.selectable_value(&mut p.cursor_style, 1, "Block");
                        ui.selectable_value(&mut p.cursor_style, 2, m.strings.tr("Underline", "Unterstrich"));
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

        if in_sub("ed_assist") && matches_setting(q, "editor.editingAssist", &["editor.insertspaces", "spaces", "tabs", "einrückung", "bracket", "html", "commit"]) {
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

        if in_sub("ed_minimap") && matches_setting(q, "editor.minimap.maxColumn", &["editor.minimap", "minimap", "breite", "width"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "editor.minimap.maxColumn",
                m.strings.tr("Editor: Minimap Width", "Editor: Minimap-Breite"),
                m.strings.tr("Width of the code minimap strip on the right edge of the editor.", "Breite der Code-Minimap am rechten Editorrand in Pixeln."),
                (p.minimap_width - def.minimap_width).abs() > 0.5,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add(egui::Slider::new(&mut p.minimap_width, 40.0..=110.0).suffix(" px"));
                },
            );
            if reset { p.minimap_width = def.minimap_width; }
        }
    }

    // --------------------------------------------------------------
    // FILES & AUTO-SAVE (cat 10, cat 0 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 10 || cat == 0 {
        if in_sub("files_autosave") && matches_setting(q, "files.autoSave", &["files.autosave", "autosave", "speichern", "delay", "verzögerung"]) {
            let mut reset = false;
            let modified = p.auto_save_mode != def.auto_save_mode || p.auto_save_delay_ms != def.auto_save_delay_ms;
            shown += setting_card(
                ui,
                "files.autoSave",
                m.strings.tr("Files: Auto Save Mode & Delay", "Dateien: Auto-Save-Modus & Verzögerung"),
                m.strings.tr("Controls when dirty editors are automatically saved.", "Legt fest, wann geänderte Dateien automatisch gespeichert werden."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut p.auto_save_mode, 0, m.strings.tr("Off", "Aus"));
                        ui.selectable_value(&mut p.auto_save_mode, 1, m.strings.tr("After Delay", "Nach Verzögerung"));
                        ui.selectable_value(&mut p.auto_save_mode, 2, m.strings.tr("On Focus Change", "Bei Fokusverlust"));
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
    }

    if searching || cat == 10 {
        if in_sub("files_eol") && matches_setting(q, "files.eol", &["files.eol", "eol", "lf", "crlf", "zeilenende", "whitespace", "newline"]) {
            let mut reset = false;
            let modified = p.default_eol != def.default_eol
                || p.trim_trailing_ws != def.trim_trailing_ws
                || p.insert_final_newline != def.insert_final_newline;
            shown += setting_card(
                ui,
                "files.eol",
                m.strings.tr("Files: Line Endings & Save Cleanup", "Dateien: Zeilenenden & Bereinigung"),
                m.strings.tr("Default end-of-line character and automatic whitespace cleanup on save.", "Standard-Zeilenende und automatische Bereinigung beim Speichern."),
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
                        ui.checkbox(&mut p.trim_trailing_ws, m.strings.tr("Trim Trailing Whitespace", "Nachfolgende Leerzeichen entfernen"));
                        ui.checkbox(&mut p.insert_final_newline, m.strings.tr("Insert Final Newline", "Abschluss-Zeilenumbruch einfügen"));
                    });
                },
            );
            if reset {
                p.default_eol = def.default_eol;
                p.trim_trailing_ws = def.trim_trailing_ws;
                p.insert_final_newline = def.insert_final_newline;
            }
        }

        if in_sub("files_exclude") && matches_setting(q, "files.exclude", &["files.exclude", "exclude", "ausschluss", "ignore", "target", "node_modules"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "files.exclude",
                m.strings.tr("Files: Exclude Patterns", "Dateien: Ausschlussmuster"),
                m.strings.tr("Comma-separated folders ignored by workspace search and quick open.", "Kommagetrennte Ordner, die in der Suche & Schnellauswahl ignoriert werden."),
                p.files_exclude != def.files_exclude,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add(egui::TextEdit::singleline(&mut p.files_exclude).desired_width(340.0));
                },
            );
            if reset { p.files_exclude = def.files_exclude.clone(); }
        }
    }

    shown
}
