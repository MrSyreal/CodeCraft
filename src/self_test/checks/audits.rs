



use super::*;

pub(super) fn run_parity_and_ux_audits(
    cases: &mut Vec<TestCaseResult>,
) -> (usize, Vec<String>, Vec<String>, Vec<String>) {
    let mut missing_ide_features = Vec::new();
    let mut missing_settings = Vec::new();
    let mut agent_chat_findings = Vec::new();
    let mut parity_score_pct = 0usize;

    // =========================================================
    // EBENE 5: Parity-Audit-, Einstellungs- & KI-Agent-Audit
    // =========================================================
    let src_bundle = read_src_bundle();
    let dialogs_src = read_file_or_empty("src/ui/dialogs");
    let chat_src = read_file_or_empty("src/ui/chat");

    record(cases, "Parity Audit", "Vollständigkeits-Audit gegen IDE-Kernfunktionen", || {
        if src_bundle.is_empty() {
            return (TestStatus::Warn, "src/-Ordner nicht im aktuellen Arbeitsverzeichnis (Parity-Scan übersprungen)".into());
        }
        let matrix: &[(&str, &[&str])] = &[
            ("91 Sprach-Libraries + Autocomplete", &["ALL_LANGUAGES", "render_autocomplete"]),
            ("LSP Completion, Hover & Go-to-Definition", &["textDocument/completion", "textDocument/hover", "textDocument/definition"]),
            ("LSP Symbol umbenennen (F2 / rename)", &["textDocument/rename"]),
            ("LSP Code Actions / Quick Fix", &["textDocument/codeAction"]),
            ("Auto-Pairs & Smart-Indent", &["handle_editor_enhancements"]),
            ("Zeilen-Shortcuts (Strg+/, Alt+↑/↓)", &["capture_line_shortcuts"]),
            ("Inline Error Lens", &["render_inline_error_lens"]),
            ("Fuzzy File Finder (Strg+P)", &["render_quick_open"]),
            ("Projektweite Suche (Strg+Shift+F)", &["render_project_search"]),
            ("Suchen & Ersetzen im Dokument (Regex)", &["replace_all", "regex"]),
            ("Multi-Cursor-Bearbeitung", &["multi_cursor"]),
            ("Code-Folding (Blöcke einklappen)", &["code_folding", "folded_lines"]),
            ("Minimap", &["minimap"]),
            ("Breadcrumbs & Editor-Tabs", &["breadcrumb"]),
            ("Split-Editor / Editor-Gruppen", &["ensure_groups"]),
            ("Command Palette (Strg+Shift+P)", &["ToggleCommandPalette"]),
            ("Integriertes PTY-Terminal", &["pty.poll"]),
            ("One-Click Auto-Run", &["detect_run_command"]),
            ("Git-Integration (Status/Diff)", &["git status", "git diff"]),
            ("Extensions / VSIX & Themes", &["install_vsix_from_path"]),
            ("Outline / Gehe zu Symbol (Strg+Shift+O)", &["documentSymbol"]),
            ("Gehe zu Zeile Dialog (Strg+G)", &["goto_line"]),
            ("Format-on-Save (LSP formatting)", &["textDocument/formatting"]),
            ("Debugger / Breakpoints (DAP)", &["breakpoints"]),
        ];

        let mut hit = 0usize;
        for (label, needles) in matrix {
            let present = needles.iter().any(|n| src_bundle.contains(n));
            if present {
                hit += 1;
            } else {
                missing_ide_features.push((*label).to_string());
            }
        }
        parity_score_pct = (hit * 100) / matrix.len();
        let status = if parity_score_pct >= 80 {
            TestStatus::Pass
        } else {
            TestStatus::Warn
        };
        (
            status,
            format!(
                "Parity Audit-Score: {} % ({}/{} Kernbereiche aktiv; {} offen)",
                parity_score_pct,
                hit,
                matrix.len(),
                missing_ide_features.len()
            ),
        )
    });

    record(cases, "Einstellungen", "Zentrale Zusammenführung aller IDE-Funktionen in Settings", || {
        if dialogs_src.is_empty() {
            return (TestStatus::Warn, "src/ui/dialogs.rs nicht lesbar".into());
        }
        let expected_settings = [
            ("Auto-Pairs Schalter", "setting_auto_pairs"),
            ("Smart-Indent Schalter", "setting_smart_indent"),
            ("Commit-Zeichen (; / ( / .) Schalter", "setting_commit_chars"),
            ("HTML Auto-Close-Tag Schalter", "setting_html_autoclose"),
            ("Inline Error Lens Schalter", "setting_inline_error_lens"),
            ("Autocomplete Ein/Aus", "status_autocomplete"),
            ("Tab-Breite (2/4/8)", "tab_size"),
            ("Editor-Schriftgröße", "editor_font_size"),
            ("Persistentes Speichern (settings.json)", "save_settings"),
        ];
        for (label, token) in expected_settings {
            if !dialogs_src.contains(token) && !src_bundle.contains(token) {
                missing_settings.push(label.to_string());
            }
        }
        if missing_settings.is_empty() {
            (TestStatus::Pass, "Alle Editor-, LSP- & Komfort-Funktionen zentral in Einstellungen gebündelt".into())
        } else {
            (
                TestStatus::Warn,
                format!("{} Funktionen noch nicht zentral in den Einstellungen steuerbar", missing_settings.len()),
            )
        }
    });

    record(cases, "KI-Chat & Agent", "Audit des KI-Agenten-Chats (Slash-Commands, Kontext, UX)", || {
        if chat_src.is_empty() {
            return (TestStatus::Warn, "src/ui/chat/ nicht lesbar".into());
        }
        let checks = [
            ("Slash-Commands (/fix, /explain, /test, /compact, /qa)", "/explain"),
            ("Kontext-Chips (Aktive Datei / LSP-Fehler / Terminal)", "Kontext:"),
            ("Einklappbare Tool-/Code-Ausgaben (CollapsingHeader)", "CollapsingHeader"),
            ("Chat-Verlauf leeren / Neue Session", "start_new_session"),
        ];
        for (label, needle) in checks {
            if !chat_src.contains(needle) {
                agent_chat_findings.push(label.to_string());
            }
        }
        if agent_chat_findings.is_empty() {
            (TestStatus::Pass, "KI-Chat hat Slash-Commands, Kontext-Chips, einklappbare Blöcke & Session-Reset".into())
        } else {
            (
                TestStatus::Warn,
                format!("{} Optimierungen im KI-Chat offen: {}", agent_chat_findings.len(), agent_chat_findings.join(", ")),
            )
        }
    });

    (parity_score_pct, missing_ide_features, missing_settings, agent_chat_findings)
}
