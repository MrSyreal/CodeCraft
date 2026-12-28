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
    let selected = m.editor_selected_text.trim();
    if !selected.is_empty() {
        has_file_ctx = true;
        let max_sel = 4000usize;
        let sel_snippet: String = selected.chars().take(max_sel).collect();
        let sel_trunc = if selected.chars().count() > max_sel {
            "\n... (Auswahl gekürzt)"
        } else {
            ""
        };
        let fname = active_tab
            .map(|t| {
                t.path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| t.title.clone())
            })
            .unwrap_or_else(|| "Editor".into());
        ctx_block.push_str(&format!(
            "\n\nMarkierte Code-Auswahl (aus `{}`):\n```\n{}{}\n```",
            fname, sel_snippet, sel_trunc
        ));
    } else if let Some(tab) = active_tab {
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
    if m.chat_include_terminal {
        let tail = m.active_terminal_tail(40);
        if !tail.trim().is_empty() {
            has_file_ctx = true;
            let term_snippet: String = tail.chars().take(2500).collect();
            ctx_block.push_str(&format!(
                "\n\nLetzte Terminal-Ausgabe:\n```\n{}\n```",
                term_snippet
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

    if !has_file_ctx && arg.is_empty() && cmd != "/structure" {
        return Err("Bitte Dateiname, Funktion oder Code im Eingabefeld eingeben (oder eine Datei öffnen).");
    }

    let instruction = match cmd {
        "/fix" => "Finde und behebe Fehler oder Probleme im folgenden Kontext und erkläre kurz die Ursache.",
        "/explain" => "Erkläre Aufbau, Ablauf und Besonderheiten des folgenden Codes klar und verständlich auf Deutsch.",
        "/debug" => "Analysiere die Fehlerursache Schritt für Schritt (inkl. Hypothesen & minimalem Fix).",
        "/test" => "Schlage konkrete Unit-/Integrations-Tests inklusive wichtiger Randfälle vor.",
        "/refactor" => "Vereinfache und strukturiere den Code sauberer und idiomatischer, ohne Verhalten zu brechen.",
        "/structure" => "STRUKTUR-VORSCHLAG (STRIKT READ-ONLY): Analysiere den Code bzw. Workspace und erstelle einen konkreten, nummerierten Aufteilungs- und Refactoring-Plan.\n\
Regeln:\n\
1. Nutze ausschließlich lesende Tools (read_file, list_dir, search_workspace). Führe KEIN edit_file und KEIN write_file aus!\n\
2. Nenne für jeden vorgeschlagenen Teilschritt: Ziel-Funktion/Modul, exakte Zeilenbereiche, Borrow-Checker-sicheren Datenfluss (keine gleichzeitigen &m und &mut m Borrows) sowie Risiko/Aufwand.\n\
3. Beende deine Antwort zwingend mit \"action\": null und stelle am Ende genau diese Bestätigungsfrage: \"Soll ich einen dieser Teilschritte umsetzen? Antworte mit 'Ja' (für Schritt 1), einer Schritt-Nummer (z. B. 'Schritt 2') oder 'Nein' zum Abbrechen.\"",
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




pub(super) fn handle_trust_command(m: &mut CodeCraftModel, cmd: &str) {
    m.chat_input.clear();
    let Some(ws) = m.workspace_root.clone() else {
        m.status_message = m.strings.get("sandbox.trust.no_workspace").to_string();
        return;
    };
    let ws_str = ws.display().to_string();
    let res = if cmd == "/trust" {
        crate::sandbox::trust::trust_workspace(&ws)
            .map(|_| m.strings.tf("sandbox.trust.granted", &[("path", &ws_str)]))
    } else {
        crate::sandbox::trust::revoke_workspace_trust(&ws)
            .map(|_| m.strings.tf("sandbox.trust.revoked", &[("path", &ws_str)]))
    };
    m.status_message = match res {
        Ok(msg) => msg,
        Err(e) => format!("Workspace-Trust-Fehler: {}", e),
    };
}

#[cfg(test)]
mod tests {
    use super::build_slash_prompt;
    use crate::model::CodeCraftModel;

    #[test]
    fn slash_prompt_prioritizes_editor_selection() {
        let m = CodeCraftModel {
            editor_selected_text: "fn add(a: i32, b: i32) -> i32 { a + b }".into(),
            ..Default::default()
        };
        let prompt = build_slash_prompt(&m, "/explain", "").expect("Prompt erwartet");
        assert!(prompt.contains("Markierte Code-Auswahl"));
        assert!(prompt.contains("fn add(a: i32, b: i32)"));
    }

    #[test]
    fn slash_prompt_without_context_returns_hint() {
        let m = CodeCraftModel::default();
        assert!(build_slash_prompt(&m, "/fix", "").is_err());
    }

    #[test]
    fn slash_structure_works_readonly_with_confirmation() {
        let m = CodeCraftModel::default();
        let prompt = build_slash_prompt(&m, "/structure", "").expect("Structure-Prompt erwartet");
        assert!(prompt.contains("STRIKT READ-ONLY"));
        assert!(prompt.contains("Bestätigungsfrage"));
    }
}
