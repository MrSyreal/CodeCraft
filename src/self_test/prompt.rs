

use crate::model::CodeCraftModel;

use super::*;

/// Baut einen fokussierten Analyse- & Optimierungs-Prompt für den eingebauten KI-Agenten.
pub fn build_ai_qa_prompt_with_mode(
    report: &SelfTestReport,
    focus: AiAuditFocus,
    apply_top_fix: bool,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "CodeCraft Self-Test & Parity-Audit (Parity: {} %, {} PASS, {} WARN, {} FAIL, {} ms).\n\n",
        report.parity_score_pct,
        report.passed(),
        report.warned(),
        report.failed(),
        report.total_ms
    ));

    out.push_str("=== TESTERGEBNISSE ===\n");
    for c in &report.cases {
        let tag = match c.status {
            TestStatus::Pass => "PASS",
            TestStatus::Warn => "WARN",
            TestStatus::Fail => "FAIL",
        };
        out.push_str(&format!(
            "[{}] {} :: {} ({} ms) -> {}\n",
            tag, c.category, c.name, c.duration_ms, c.detail
        ));
    }

    if !report.missing_ide_features.is_empty() {
        out.push_str("\n=== FEHLENDE CodeCraft-FUNKTIONEN ===\n- ");
        out.push_str(&report.missing_ide_features.join("\n- "));
        out.push('\n');
    }
    if !report.missing_settings.is_empty() {
        out.push_str("\n=== NOCH NICHT IN EINSTELLUNGEN GEBÜNDELT ===\n- ");
        out.push_str(&report.missing_settings.join("\n- "));
        out.push('\n');
    }
    if !report.layout_findings.is_empty() {
        out.push_str("\n=== LAYOUT- & PERFORMANCE-HINWEISE ===\n- ");
        out.push_str(&report.layout_findings.join("\n- "));
        out.push('\n');
    }
    if !report.agent_chat_findings.is_empty() {
        out.push_str("\n=== KI-CHAT / AGENTEN-LÜCKEN ===\n- ");
        out.push_str(&report.agent_chat_findings.join("\n- "));
        out.push('\n');
    }
    if !report.thin_languages.is_empty() {
        out.push_str("\n=== DÜNNE SPRACH-LIBRARIES ===\n");
        out.push_str(&report.thin_languages.iter().take(15).cloned().collect::<Vec<_>>().join(", "));
        out.push('\n');
    }

    out.push_str(
        "\n=== PROJEKTKONTEXT (PRIVATER MAINTAINER-BUILD) ===\n\
         - Stack: Rust + eframe/egui 0.29, lokales Ollama-/OpenAI-Discovery über `controller::discover_models`.\n\
         - Repo-Trennung: QA-/Audit-Code bleibt in `~/codecraft` hinter `#[cfg(feature = \"maintainer-qa\")]`; Endnutzer-Features gehen später nach `~/codecraft-public`.\n\
         - Bitte vermeide allgemeine Floskeln: nenne immer konkrete Dateien (`src/...`), Aufwand (Klein/Mittel/Groß) und Nutzen (Hoch/Mittel/Niedrig).\n"
    );

    let task = match focus {
        AiAuditFocus::Full => {
            "\nBitte antworte auf Deutsch in 4 kompakten Abschnitten:\n\
             1. **Fehler & WARN-Fixes** (exakte Datei + Änderungsvorschlag)\n\
             2. **Layout & Performance** (Editor-Fläche bei 900x600/1280x720, Panel-Ergonomie, FPS)\n\
             3. **Public vs. Privat** (welche Verbesserungen für alle Nutzer vs. nur `maintainer-qa` sinnvoll sind)\n\
             4. **Top-3 KI-Chat/Agent-Upgrades** (sortiert nach Nutzen/Aufwand, konkret umsetzbar)"
        }
        AiAuditFocus::Layout => {
            "\nFokussiere dich auf **Layout & UI-Ergonomie** in egui 0.29 (`src/ui/chat/`, `src/ui/sidebar/`, `src/ui/bottom_panel/`, `src/ui/status_bar/`): \
             Schlage bis zu 5 konkrete Code-Verbesserungen für 900x600, 1280x720 und Frame-Zeiten vor."
        }
        AiAuditFocus::SettingsAndGaps => {
            "\nFokussiere dich auf **Einstellungen, Sprach-Libraries & Lücken**: \
             Priorisiere die wichtigsten offenen Punkte (inkl. kleiner Libraries) nach Nutzen/Aufwand und kennzeichne `public` vs. `maintainer-qa`."
        }
        AiAuditFocus::AgentChat => {
            "\nFokussiere dich auf **KI-Chat, Modellwahl & Agenten-Workflow** (`src/ui/chat/`, `src/controller/agent/`, `src/llm.rs`, `src/agent.rs`): \
             Schlage 5 konkrete Verbesserungen vor (Kontext-Chips, Streaming/Cancel, Diff-Review, Tool-Ausgaben, Rollen-Wechsel mit Ollama-Auto-Discovery)."
        }
        AiAuditFocus::PublicReadiness => {
            "\nFokussiere dich auf die **Trennung Privat (`~/codecraft`) vs. Öffentlich (`~/codecraft-public`)**: \
             Welche neuen Features (Chat, Libraries, Responsive-UI, Discovery) sollten sauber ins öffentliche Repo übernommen werden, und welche Stellen müssen strikt hinter `#[cfg(feature = \"maintainer-qa\")]` bleiben?"
        }
        AiAuditFocus::Security => {
            "\nFokussiere dich auf **Sicherheit & Guardrails** (`src/agent.rs`, `src/controller/agent/`, `src/llm.rs`, `src/diff.rs`): \
             Prüfe Path-Traversal-Schutz, `run_command`-Safety-Filter, API-Key-/Secret-Handling, Web-Docs-Allowlist und Prompt-Injection-Risiken anhand echter Dateizeilen (`read_file`). Nenne bis zu 5 konkrete Härtungsmaßnahmen."
        }
        AiAuditFocus::Performance => {
            "\nFokussiere dich auf **Performance & Render-Loop** in egui (`src/ui/`, `src/editor/`, `src/completions/`, `src/app.rs`): \
             Suche nach unnötigen `.clone()`-Aufrufen/Allokationen pro Frame, teuren Schleifen bei großen Dateien (> 20k Zeilen) und den langsamsten Self-Test-Checks. Schlage bis zu 5 messbare Optimierungen vor."
        }
        AiAuditFocus::Refactoring => {
            "\nFokussiere dich auf **Refactoring, Modularität & Code-Smells**: \
             Prüfe große Dateien (> 300 Zeilen), Funktionen > 120 Zeilen, `.unwrap()`-Stellen und `#[allow(...)]`-Attribute. Erstelle einen risikoarmen, nummerierten Aufteilungsplan mit exakten Zeilenbereichen und Borrow-Checker-sicherem Datenfluss."
        }
        AiAuditFocus::EditorLsp => {
            "\nFokussiere dich auf **Editor, LSP & IntelliSense** (`src/editor/`, `src/ui/editor/`, `src/lsp.rs`, `src/completions/`, `src/editor_actions.rs`): \
             Prüfe Autocomplete, Unicode-Cursor-Mapping, Multi-Group-Tabs, Inline Error Lens und LSP-Fehlerbehandlung. Schlage bis zu 5 konkrete Qualitäts-Upgrades vor."
        }
        AiAuditFocus::UxI18n => {
            "\nFokussiere dich auf **UX, Shortcuts & DE/EN-Übersetzungen (i18n)** (`src/i18n.rs`, `src/commands.rs`, `src/ui/menus/`, `src/ui/settings/`): \
             Finde fest verdrahtete Einzel-Sprach-Texte ohne `m.strings.tr`, doppelte oder fehlende Tastenkürzel, fehlende Schrift-Glyphen und Kontrast-Probleme."
        }
        AiAuditFocus::GitDiffSync => {
            "\nFokussiere dich auf **Git, Diff-Engine & Sync-Hub** (`src/git.rs`, `src/diff.rs`, `src/ui/sidebar/git.rs`): \
             Prüfe ChangeSet-Rollbacks, Zeilen-Diffs, Git-Fehlerfälle (detached HEAD, Konflikte) sowie Manifest- & Secret-Guard im Sync-Hub. Nenne bis zu 5 konkrete Verbesserungen."
        }
        AiAuditFocus::BuildTerminalDebug => {
            "\nFokussiere dich auf **Build, Terminal & Debug (DAP)** (`src/diagnostics.rs`, `src/dap.rs`, `src/terminal.rs`, `src/ui/bottom_panel/`): \
             Prüfe Build-Profil-Erkennung, Compiler-Fehler-Parser, PTY-Stabilität und DAP-Lebenszyklus. Schlage bis zu 5 konkrete Verbesserungen vor."
        }
        AiAuditFocus::TestCoverage => {
            "\nFokussiere dich auf **Test-Abdeckung & Edge-Cases** (`src/self_test/checks/`, `src/controller/`): \
             Identifiziere wichtige Codepfade ohne automatische Absicherung und schlage bis zu 5 schnelle, deterministische neue Checks für `--self-test` vor."
        }
        AiAuditFocus::ErrorStability => {
            "\nFokussiere dich auf **Fehlerbehandlung & Stabilität** (`src/llm.rs`, `src/agent.rs`, `src/lsp.rs`, `src/controller/`): \
             Suche gezielt nach riskanten `.unwrap()`/`.expect()`/`panic!`-Stellen, verschluckten `let _ = ...`-Fehlern sowie möglichen Mutex-/Thread-Deadlocks und schlage sichere Fixes vor."
        }
    };
    out.push_str(task);
    out.push_str(
        "\n\n### Wichtige Verifikations-Regeln (kein Raten):\n\
         - Nenne ausschließlich Dateien, Typen, Funktionen und Crates, die im Report stehen oder die du zuvor per `list_dir`/`read_file` geprüft hast (Stack: Rust, eframe/egui 0.29, ureq, std::thread — KEIN tokio).\n\
         - Prüfe betroffene Code-Stellen immer per `read_file` (±15 Kontextzeilen) und bei Parameter-/Allow-Änderungen bis zur schließenden `}`.\n",
    );
    if apply_top_fix {
        out.push_str(
            "\n### Ausführungsmodus: Analyse + Top-1 direkt umsetzen (WICHTIG)\n\
             1. Analysiere den gewählten Fokus-Bereich anhand echter Dateien per `read_file`.\n\
             2. Setze GENAU DEN wirkungsvollsten, risikoarmen Einzel-Punkt zwingend über einen echten `edit_file`-Tool-Aufruf um — schreibe NIEMALS Code-Diffs (`<<<<`/`====`/`>>>>` oder Markdown-Patches) als Text in den Chat, sonst kann der Nutzer die Änderung nicht per Diff-Card bestätigen! (Nur bei Funktionen > 120 Zeilen: KEIN blindes `edit_file`; zuerst echte Zeilenbereiche per `read_file` lesen, einen nummerierten Aufteilungsplan mit Zeilenbereichen & Borrow-Checker-sicherem Datenfluss vorschlagen, mit `\"action\": null` enden und explizit fragen: \"Soll ich Teilschritt 1 jetzt umsetzen? (Ja / Schritt-Nummer / Nein)\").\n",
        );
    } else {
        out.push_str(
            "\n### Ausführungsmodus: Nur Analyse (Plan)\n\
             1. Prüfe relevante Dateien ausschließlich Read-Only per `list_dir`/`read_file` — führe noch KEIN `edit_file` oder `write_file` aus.\n\
             2. Liefere eine kompakte, nummerierte Liste echter, verifizierter Funde mit exaktem Dateipfad, Zeilenbereich, Aufwand und Nutzen.\n\
             3. Beende mit `\"action\": null` und frage explizit: \"Welchen Punkt soll ich jetzt umsetzen? (Nummer / Nein)\".\n",
        );
    }
    out
}


pub fn trigger_ai_audit(m: &mut CodeCraftModel, focus: AiAuditFocus) {
    let needs_init = crate::self_test::scanner::qa_picker()
        .lock()
        .map(|st| !st.initialized)
        .unwrap_or(false);
    if needs_init {
        let self_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let init_root = if self_root.join("src").is_dir() {
            self_root
        } else if let Some(ref ws) = m.workspace_root {
            ws.clone()
        } else {
            self_root
        };
        let scanned = scan_qa_files(&init_root);
        if let Ok(mut st) = crate::self_test::scanner::qa_picker().lock() {
            st.root = init_root;
            st.files = scanned;
            st.initialized = true;
        }
    }

    let report = m
        .self_test_report
        .clone()
        .unwrap_or_else(run_full_self_test);
    m.self_test_report = Some(report.clone());
    let mut prompt = build_ai_qa_prompt_with_mode(&report, focus, true);
    let files_section = build_selected_files_prompt_section();
    if files_section.is_empty() {
        let overview = crate::self_test::scanner::build_focus_files_overview(focus);
        prompt.push_str(&overview);
    } else {
        prompt.push_str(&files_section);
    }
    m.show_right_chat = true;
    crate::controller::send_agent_message(m, Some(prompt));
    m.status_message = if files_section.is_empty() {
        "QA-Audit (Analyse + Top-1-Fix) an KI-Agenten gesendet.".into()
    } else {
        "QA-Audit (Analyse + Top-1-Fix inkl. Dateien) an KI-Agenten gesendet.".into()
    };
}
