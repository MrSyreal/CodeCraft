use crate::llm::capabilities::{classify_profile, select_model_with_fallback};
use crate::llm::LlmProviderProfile;
use crate::model::AgentEvent;
use std::sync::mpsc::Sender;

/// Prüft, ob das gewünschte Modell in `available_models` vorhanden ist, und wechselt
/// bei Bedarf per Tier-Fallback auf ein verfügbares Modell (inkl. Statusmeldung).
pub(crate) fn apply_model_fallback(
    profile: &mut LlmProviderProfile,
    available_models: &[String],
    tx: &Sender<AgentEvent>,
) {
    if profile.kind != crate::llm::LlmProviderKind::Ollama {
        return;
    }
    let preferred = profile.model.trim();
    if preferred.is_empty() || available_models.is_empty() {
        return;
    }
    let is_auto = preferred.eq_ignore_ascii_case("auto");
    if is_auto && !crate::ui::settings::live::ai_auto_router_live() {
        return;
    }
    let caps = classify_profile(profile);
    if is_auto {
        if let Some(chosen) = select_model_with_fallback("auto", available_models, caps.tier) {
            let _ = tx.send(AgentEvent::Status(format!("Auto-Router: {}", chosen)));
            profile.model = chosen;
        }
        return;
    }
    if let Some(chosen) = select_model_with_fallback(preferred, available_models, caps.tier) {
        if chosen != preferred {
            let _ = tx.send(AgentEvent::Status(format!(
                "⚠ Fallback: {} → {}",
                preferred, chosen
            )));
            profile.model = chosen;
        }
    }
}

/// Erzeugt eine kompakte Statuszeile für aktive Kontext-Chips & geschätztes Token-Budget.
pub(crate) fn build_context_chip_summary(
    selection: Option<&str>,
    active_file: Option<&str>,
    diagnostics_count: usize,
    terminal_tail: Option<&str>,
    max_chars: usize,
) -> String {
    let mut parts = Vec::new();
    if let Some(s) = selection.filter(|x| !x.trim().is_empty()) {
        parts.push(format!("selection={}c", s.chars().count()));
    }
    if let Some(f) = active_file.filter(|x| !x.trim().is_empty()) {
        parts.push(format!("file={}", f));
    }
    if diagnostics_count > 0 {
        parts.push(format!("diag={}", diagnostics_count));
    }
    if let Some(t) = terminal_tail.filter(|x| !x.trim().is_empty()) {
        parts.push(format!("term={}c", t.chars().count()));
    }
    let joined = if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join(" | ")
    };
    let approx_tokens = (joined.len() / 4).max(1);
    format!("[chips: {} | ~{}tok / {}c]", joined, approx_tokens, max_chars)
}

/// Hängt Editor-Auswahl (falls vorhanden) und aktive Datei (falls aktiviert) UTF-8-sicher
/// an die letzte Chat-Nachricht vor dem LLM-Request an.
pub(crate) fn attach_prompt_context(
    llm_messages: &mut [crate::llm::ChatMessage],
    selected_text: &str,
    active_tab: Option<(&str, &str)>,
    terminal_tail: Option<&str>,
    active_file_cap: usize,
) {
    let Some(last) = llm_messages.last_mut() else {
        return;
    };
    let sel = selected_text.trim();
    if !sel.is_empty() {
        let sel_cap = (active_file_cap / 2).max(1_000);
        let sel_snippet = crate::llm::capabilities::safe_truncate_utf8(sel, sel_cap);
        last.content.push_str(&format!(
            "\n\n[Aktive Editor-Auswahl]\n```\n{}\n```",
            sel_snippet
        ));
    }
    if let Some((title, content)) = active_tab {
        let snippet = crate::llm::capabilities::safe_truncate_utf8(content, active_file_cap);
        last.content.push_str(&format!(
            "\n\n[Aktive Datei: {}]\n```\n{}\n```",
            title, snippet
        ));
    }
    if let Some(term) = terminal_tail.map(str::trim).filter(|s| !s.is_empty()) {
        let term_snippet = crate::llm::capabilities::safe_truncate_utf8(term, 2_500);
        last.content.push_str(&format!(
            "\n\n[Letzte Terminal-Ausgabe]\n```\n{}\n```",
            term_snippet
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn context_chip_summary_formats_active_and_empty_states() {
        let empty = build_context_chip_summary(None, None, 0, None, 12000);
        assert!(empty.contains("chips: none"));
        assert!(empty.contains("/ 12000c]"));

        let full = build_context_chip_summary(
            Some("let x = 1;"),
            Some("main.rs"),
            3,
            Some("error[E0308]"),
            8000,
        );
        assert!(full.contains("selection=10c"));
        assert!(full.contains("file=main.rs"));
        assert!(full.contains("diag=3"));
        assert!(full.contains("term=12c"));
    }

    #[test]
    fn model_fallback_switches_and_emits_status_event() {
        let mut profile = LlmProviderProfile {
            name: "Ollama".to_string(),
            kind: crate::llm::LlmProviderKind::Ollama,
            base_url: "http://127.0.0.1:11434".to_string(),
            model: "missing-coder:7b".to_string(),
            api_key_env: String::new(),
            api_key: String::new(),
        };
        let avail = vec!["qwen2.5-coder:7b".to_string()];
        let (tx, rx) = channel();

        apply_model_fallback(&mut profile, &avail, &tx);

        assert_eq!(profile.model, "qwen2.5-coder:7b");
        let ev = rx.try_recv().expect("Fallback status event expected");
        match ev {
            AgentEvent::Status(msg) => assert!(msg.contains("Fallback")),
            other => panic!("Expected Status event, got {:?}", other),
        }
    }

    #[test]
    fn attach_prompt_context_includes_selection_and_active_file() {
        let mut msgs = vec![crate::llm::ChatMessage {
            role: "user".into(),
            content: "Erkläre das".into(),
        }];
        attach_prompt_context(
            &mut msgs,
            "fn foo() {}",
            Some(("main.rs", "fn main() { foo(); }")),
            Some("error[E0308]: mismatched types"),
            2000,
        );
        assert!(msgs[0].content.contains("[Aktive Editor-Auswahl]"));
        assert!(msgs[0].content.contains("fn foo() {}"));
        assert!(msgs[0].content.contains("[Aktive Datei: main.rs]"));
        assert!(msgs[0].content.contains("fn main() { foo(); }"));
        assert!(msgs[0].content.contains("[Letzte Terminal-Ausgabe]"));
        assert!(msgs[0].content.contains("error[E0308]"));
    }
}
