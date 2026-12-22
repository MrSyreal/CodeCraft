use crate::model::CodeCraftModel;




pub fn build_slash_prompt(
    m: &CodeCraftModel,
    cmd: &str,
    user_arg: &str,
) -> Result<String, &'static str> {
    let arg = user_arg.trim();
    let active_tab = if !m.welcome_active {
        m.tabs.get(m.active_tab)
    } else {
        None
    };

    let mut ctx_block = String::new();
    let mut has_file_ctx = false;
    if let Some(tab) = active_tab {
        let fname = tab
            .path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| tab.title.clone());
        let trimmed_content = tab.content.trim();
        if !trimmed_content.is_empty() || tab.path.is_some() {
            has_file_ctx = true;
            let max_chars = 8000usize;
            let snippet: String = tab.content.chars().take(max_chars).collect();
            let trunc = if tab.content.chars().count() > max_chars {
                "\n... (gekürzt)"
            } else {
                ""
            };
            ctx_block.push_str(&format!(
                "\n\nAktive Datei: `{}`\n```\n{}{}\n```",
                fname, snippet, trunc
            ));
        }
    }
    if !m.lsp.diagnostics.is_empty() {
        ctx_block.push_str(&format!(
            "\n\nAktive LSP-Diagnosen:\n{}",
            m.lsp
                .diagnostics
                .iter()
                .take(10)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n")
        ));
    }

    if cmd == "/commit" {
        let mut git_info = String::new();
        if let Some(ws) = &m.workspace_root {
            if let Ok(out) = std::process::Command::new("git")
                .args(["status", "-s"])
                .current_dir(ws)
                .output()
            {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    git_info.push_str(&format!("\n\ngit status -s:\n```\n{}\n```", s));
                }
            }
            if let Ok(out) = std::process::Command::new("git")
                .args(["diff", "--stat"])
                .current_dir(ws)
                .output()
            {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    git_info.push_str(&format!("\n\ngit diff --stat:\n```\n{}\n```", s));
                }
            }
        }
        let extra = if arg.is_empty() {
            String::new()
        } else {
            format!("\nHinweis: {}", arg)
        };
        return Ok(format!(
            "Erstelle eine prägnante Conventional-Commit-Nachricht (Titel + max. 3 Bulletpoints) auf Basis der Änderungen.{}{}",
            extra, git_info
        ));
    }

    if !has_file_ctx && arg.is_empty() {
        return Err("Bitte Dateiname, Funktion oder Code im Eingabefeld eingeben (oder eine Datei öffnen).");
    }

    let instruction = match cmd {
        "/fix" => "Finde und behebe Fehler oder Probleme im folgenden Kontext und erkläre kurz die Ursache.",
        "/explain" => "Erkläre Aufbau, Ablauf und Besonderheiten des folgenden Codes klar und verständlich auf Deutsch.",
        "/debug" => "Analysiere die Fehlerursache Schritt für Schritt (inkl. Hypothesen & minimalem Fix).",
        "/test" => "Schlage konkrete Unit-/Integrations-Tests inklusive wichtiger Randfälle vor.",
        "/refactor" => "Vereinfache und strukturiere den Code sauberer und idiomatischer, ohne Verhalten zu brechen.",
        "/optimize" => "Analysiere Engpässe (Performance, Speicher, UI-Frame-Zeit) und schlage konkrete Optimierungen vor.",
        "/review" => "Führe ein kritisches Code-Review durch (Bugs, Sicherheit, Edge-Cases, Lesbarkeit).",
        "/doc" => "Ergänze prägnante Doc-Kommentare und eine kurze Nutzungsbeschreibung.",
        _ => "Bearbeite die folgende Anfrage präzise.",
    };

    let focus_line = if arg.is_empty() {
        String::new()
    } else {
        format!("\nFokus / Eingabe: {}", arg)
    };
    Ok(format!("{}{}{}", instruction, focus_line, ctx_block))
}

