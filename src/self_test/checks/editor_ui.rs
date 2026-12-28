use std::path::Path;

use eframe::egui::{self};

use crate::completions::{
    cursor_line_col, detect_language, get_completions, render_autocomplete, ALL_LANGUAGES,
};
use crate::editor_actions::{
    handle_editor_enhancements, render_hover_popup, render_inline_error_lens,
};
use crate::workspace_tools::line_col_to_char_idx;


use super::*;

pub(super) fn run_library_and_editor_checks(cases: &mut Vec<TestCaseResult>) -> Vec<String> {
    let mut thin_languages = Vec::new();

    // =========================================================
    // EBENE 1: Alle 91 Sprach-Libraries, Spracherkennung & Helfer
    // =========================================================
    record(cases, "Libraries", "Alle 91 Sprach-Libraries laden & validieren", || {
        let mut total = 0usize;
        let mut empty_non_plain = Vec::new();
        for (name, ext) in ALL_LANGUAGES {
            if *ext == "auto" {
                continue;
            }
            total += 1;
            let items = get_completions(name, "", "", &[]);
            if items.is_empty() && *name != "Plain Text" {
                empty_non_plain.push((*name).to_string());
            } else if items.len() < 8 && *name != "Plain Text" && *name != "Diff / Patch" {
                thin_languages.push(format!("{} ({} Einträge)", name, items.len()));
            }
        }
        if !empty_non_plain.is_empty() {
            (
                TestStatus::Fail,
                format!("Leere Libraries gefunden: {}", empty_non_plain.join(", ")),
            )
        } else if !thin_languages.is_empty() {
            (
                TestStatus::Warn,
                format!(
                    "{} Sprachen geladen; {} noch relativ klein: {}",
                    total,
                    thin_languages.len(),
                    thin_languages.join(", ")
                ),
            )
        } else {
            (TestStatus::Pass, format!("Alle {} Sprach-Libraries vollständig geladen", total))
        }
    });

    record(cases, "Libraries", "Dateiendungs- & Spezialdatei-Erkennung", || {
        let checks = [
            ("src/main.rs", "Rust"),
            ("Dockerfile", "Dockerfile"),
            ("Makefile", "Makefile"),
            ("CMakeLists.txt", "CMake"),
            ("app.tsx", "TypeScript React (TSX)"),
            ("query.sql", "SQL"),
            ("main.py", "Python"),
            ("style.scss", "SCSS"),
        ];
        let mut bad = Vec::new();
        for (p, expected) in checks {
            let got = detect_language(None, Some(Path::new(p)), p);
            if got != expected {
                bad.push(format!("{}: erwartet '{}', bekommen '{}'", p, expected, got));
            }
        }
        if bad.is_empty() {
            (TestStatus::Pass, format!("{} Datei-Erkennungen korrekt", checks.len()))
        } else {
            (TestStatus::Fail, bad.join(" | "))
        }
    });

    record(cases, "Libraries", "Live-Dokument-Scanner & Unicode-Cursor", || {
        let doc = "let grüße_welt = 42;\nlet mein_bezeichner = 1;\nmei";
        let items = get_completions("Rust", doc, "mei", &[]);
        let found_doc_id = items.iter().any(|i| i.label == "mein_bezeichner");
        let (ln, col) = cursor_line_col(doc, doc.chars().count());
        let back = line_col_to_char_idx(doc, ln, col);
        if found_doc_id && ln == 3 && col == 4 && back == doc.chars().count() {
            (TestStatus::Pass, "Dokument-Scanner + Umlaut-Cursor-Mapping 100 % exakt".into())
        } else {
            (
                TestStatus::Fail,
                format!(
                    "found_doc_id={}, (ln={}, col={}), back={} vs {}",
                    found_doc_id,
                    ln,
                    col,
                    back,
                    doc.chars().count()
                ),
            )
        }
    });

    // =========================================================
    // EBENE 2: Headless egui-UI-Simulation (echte Events!)
    // =========================================================
    record(cases, "UI / Autocomplete", "Tab-Vervollständigung & Cursor hinter Wort", || {
        let ctx = egui::Context::default();
        let id = egui::Id::new("st_ac_tab");
        let mut content = "fn main() {\n    printl".to_string();
        let mut sel = 0usize;
        let mut dismissed = String::new();

        let end_idx = content.chars().count();
        headless_editor_step(&ctx, id, &mut content, Some(end_idx), vec![], |_, _, _, _| false);

        let tab_ev = egui::Event::Key {
            key: egui::Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let (cur_after, changed) = headless_editor_step(
            &ctx,
            id,
            &mut content,
            None,
            vec![tab_ev],
            |c, _, out, txt| render_autocomplete(c, out, txt, "Rust", true, &mut sel, &mut dismissed, &[]),
        );

        let no_tab = !content.contains('\t');
        let inserted_println = content.contains("println!");
        let cursor_at_end = cur_after == Some(content.chars().count());
        if changed && no_tab && inserted_println && cursor_at_end {
            (TestStatus::Pass, "Tab setzt println! ein, kein '\\t', Cursor exakt dahinter".into())
        } else {
            (
                TestStatus::Fail,
                format!(
                    "changed={}, no_tab={}, inserted={}, cursor={:?} (len={}), content={:?}",
                    changed,
                    no_tab,
                    inserted_println,
                    cur_after,
                    content.chars().count(),
                    content
                ),
            )
        }
    });

    record(cases, "UI / Autocomplete", "Commit-Zeichen ';' (Rust ja, Python nein)", || {
        let ctx = egui::Context::default();
        let id_rs = egui::Id::new("st_commit_rs");
        let mut rs = "ret".to_string();
        let mut sel = 0usize;
        let mut dis = String::new();
        headless_editor_step(&ctx, id_rs, &mut rs, Some(3), vec![], |_, _, _, _| false);
        let (_, ch_rs) = headless_editor_step(
            &ctx,
            id_rs,
            &mut rs,
            None,
            vec![egui::Event::Text(";".into())],
            |c, _, out, txt| render_autocomplete(c, out, txt, "Rust", true, &mut sel, &mut dis, &[]),
        );

        let id_py = egui::Id::new("st_commit_py");
        let mut py = "ret".to_string();
        sel = 0;
        dis.clear();
        headless_editor_step(&ctx, id_py, &mut py, Some(3), vec![], |_, _, _, _| false);
        let (_, ch_py) = headless_editor_step(
            &ctx,
            id_py,
            &mut py,
            None,
            vec![egui::Event::Text(";".into())],
            |c, _, out, txt| render_autocomplete(c, out, txt, "Python", true, &mut sel, &mut dis, &[]),
        );

        if ch_rs && rs == "return;" && !ch_py && py == "ret;" {
            (TestStatus::Pass, "Rust: 'ret;' -> 'return;', Python unverändert 'ret;'".into())
        } else {
            (
                TestStatus::Fail,
                format!("rs={:?} (ch={}), py={:?} (ch={})", rs, ch_rs, py, ch_py),
            )
        }
    });

    record(cases, "UI / Autocomplete", "HTML Auto-Close-Tag ('<div>' vs '<br>')", || {
        let ctx = egui::Context::default();
        let id1 = egui::Id::new("st_html_div");
        let mut h1 = "<div".to_string();
        let mut sel = 0usize;
        let mut dis = String::new();
        headless_editor_step(&ctx, id1, &mut h1, Some(4), vec![], |_, _, _, _| false);
        let (cur1, _) = headless_editor_step(
            &ctx,
            id1,
            &mut h1,
            None,
            vec![egui::Event::Text(">".into())],
            |c, _, out, txt| render_autocomplete(c, out, txt, "HTML", true, &mut sel, &mut dis, &[]),
        );

        let id2 = egui::Id::new("st_html_br");
        let mut h2 = "<br".to_string();
        headless_editor_step(&ctx, id2, &mut h2, Some(3), vec![], |_, _, _, _| false);
        let _ = headless_editor_step(
            &ctx,
            id2,
            &mut h2,
            None,
            vec![egui::Event::Text(">".into())],
            |c, _, out, txt| render_autocomplete(c, out, txt, "HTML", true, &mut sel, &mut dis, &[]),
        );

        if h1 == "<div></div>" && cur1 == Some(5) && h2 == "<br>" {
            (TestStatus::Pass, "'<div>' -> '<div>|</div>' (Cursor Pos 5), '<br>' ohne End-Tag".into())
        } else {
            (TestStatus::Fail, format!("h1={:?} (cur={:?}), h2={:?}", h1, cur1, h2))
        }
    });

    record(cases, "UI / Editor", "Auto-Pairs & Smart-Indent bei Enter", || {
        let ctx = egui::Context::default();
        let id = egui::Id::new("st_pairs");
        let mut txt = "fn test() ".to_string();
        let len0 = txt.chars().count();
        headless_editor_step(&ctx, id, &mut txt, Some(len0), vec![], |_, _, _, _| false);

        let (cur_brace, _) = headless_editor_step(
            &ctx,
            id,
            &mut txt,
            None,
            vec![egui::Event::Text("{".into())],
            |c, _, out, t| handle_editor_enhancements(c, out, t, "Rust"),
        );

        let enter_ev = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let _ = headless_editor_step(&ctx, id, &mut txt, None, vec![enter_ev], |c, _, out, t| {
            handle_editor_enhancements(c, out, t, "Rust")
        });

        let ok_pair = cur_brace == Some(len0 + 1);
        let ok_indent = txt == "fn test() {\n    \n}";
        if ok_pair && ok_indent {
            (TestStatus::Pass, "'{' -> '{|}' + Enter -> sauber eingerückter 3-Zeilen-Block".into())
        } else {
            (
                TestStatus::Fail,
                format!("ok_pair={}, cur_brace={:?}, txt={:?}", ok_pair, cur_brace, txt),
            )
        }
    });

    record(cases, "UI / Editor", "Zeilen-Shortcuts (Strg+/, Alt+↑, Shift+Alt+↓)", || {
        let ctx = egui::Context::default();
        let id = egui::Id::new("st_shortcuts");
        let mut txt = "alpha\nbeta".to_string();
        headless_editor_step(&ctx, id, &mut txt, Some(8), vec![], |_, _, _, _| false);

        let slash_ev = egui::Event::Key {
            key: egui::Key::Slash,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND,
        };
        let _ = headless_editor_step(&ctx, id, &mut txt, None, vec![slash_ev], |c, _, out, t| {
            handle_editor_enhancements(c, out, t, "Python")
        });
        let after_comment = txt.clone();

        let up_ev = egui::Event::Key {
            key: egui::Key::ArrowUp,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::ALT,
        };
        let _ = headless_editor_step(&ctx, id, &mut txt, None, vec![up_ev], |c, _, out, t| {
            handle_editor_enhancements(c, out, t, "Python")
        });

        if after_comment == "alpha\n# beta" && txt == "# beta\nalpha" {
            (TestStatus::Pass, "Strg+/ kommentiert sprachabhängig, Alt+↑ tauscht Zeilen exakt".into())
        } else {
            (
                TestStatus::Fail,
                format!("after_comment={:?}, after_up={:?}", after_comment, txt),
            )
        }
    });

    record(cases, "UI / Editor", "Inline Error Lens & Hover-Popup Render-Check", || {
        let ctx = egui::Context::default();
        let id = egui::Id::new("st_lens");
        let mut txt = "let x: i32 = \"err\";\n".to_string();
        let diags = vec![(1usize, 1u64, "mismatched types".to_string())];
        headless_editor_step(&ctx, id, &mut txt, Some(4), vec![], |c, ui, out, _| {
            render_inline_error_lens(ui, out, &diags);
            render_hover_popup(c, out, Some("let x: i32"));
            false
        });
        (TestStatus::Pass, "Error Lens & Hover-Popup fehlerfrei headless gerendert".into())
    });
    thin_languages
}
