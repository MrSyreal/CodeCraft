use std::collections::HashSet;

use crate::completions::*;

use super::*;

/// Sammelt alle Bezeichner (Variablen, Funktionsnamen, Typen) aus dem aktuellen Dokument
fn collect_document_words(
    content: &str,
    current_prefix: &str,
    out: &mut Vec<CompletionItem>,
    seen: &mut HashSet<String>,
) {
    let mut word = String::new();
    for ch in content.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            if word.len() >= 2 && word != current_prefix && !word.chars().all(|c| c.is_ascii_digit()) {
                if seen.insert(word.clone()) {
                    out.push(CompletionItem {
                        label: word.clone(),
                        insert_text: word.clone(),
                        detail: "Dokument".to_string(),
                        kind: CompletionKind::Variable,
                    });
                }
            }
            word.clear();
        }
    }
    if word.len() >= 2 && word != current_prefix && !word.chars().all(|c| c.is_ascii_digit()) {
        if seen.insert(word.clone()) {
            out.push(CompletionItem {
                label: word.clone(),
                insert_text: word,
                detail: "Dokument".to_string(),
                kind: CompletionKind::Variable,
            });
        }
    }
}

pub fn get_completions(
    lang: &str,
    content: &str,
    prefix: &str,
    lsp_items: &[CompletionItem],
) -> Vec<CompletionItem> {
    let mut all: Vec<CompletionItem> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    // 1. Echte LSP-Treffer zuerst (Methoden, externe Crates/Packages, Signaturen)
    for item in lsp_items {
        if seen.insert(item.label.clone()) {
            all.push(item.clone());
        }
    }
    // 2. Statische JSON-Sprach-Library als Offline-Fallback / Ergänzung
    for item in cached_library(lang) {
        if seen.insert(item.label.clone()) {
            all.push(item);
        }
    }
    // 3. Dokument-Bezeichner
    collect_document_words(content, prefix, &mut all, &mut seen);

    let p_low = prefix.to_ascii_lowercase();
    let mut matched: Vec<CompletionItem> = if p_low.is_empty() {
        all
    } else {
        all.into_iter()
            .filter(|i| {
                let l = i.label.to_ascii_lowercase();
                l != p_low && l.contains(&p_low)
            })
            .collect()
    };

    matched.sort_by(|a, b| {
        let a_starts = a.label.to_ascii_lowercase().starts_with(&p_low);
        let b_starts = b.label.to_ascii_lowercase().starts_with(&p_low);
        b_starts
            .cmp(&a_starts)
            .then_with(|| a.label.len().cmp(&b.label.len()))
            .then_with(|| a.label.cmp(&b.label))
    });
    matched.truncate(16);
    matched
}

