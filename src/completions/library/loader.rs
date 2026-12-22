use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use serde::Deserialize;

use crate::completions::*;

use super::*;

#[derive(Deserialize, Default)]
struct LangLibFile {
    #[serde(default)]
    extends: Vec<String>,
    #[serde(default)]
    keywords: Vec<String>,
    #[serde(default)]
    types: Vec<String>,
    #[serde(default)]
    builtins: Vec<LibEntry>,
    #[serde(default)]
    snippets: Vec<LibEntry>,
}

#[derive(Deserialize)]
struct LibEntry {
    label: String,
    insert: String,
    detail: String,
}


fn user_override_path(slug: &str) -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(
        PathBuf::from(home)
            .join(".config")
            .join("codecraft")
            .join("completions")
            .join(format!("{}.json", slug)),
    )
}

fn push_lib_items(lib: LangLibFile, out: &mut Vec<CompletionItem>, seen: &mut HashSet<String>) {
    for w in lib.keywords {
        if seen.insert(w.clone()) {
            out.push(CompletionItem {
                label: w.clone(),
                insert_text: w,
                detail: "Keyword".to_string(),
                kind: CompletionKind::Keyword,
            });
        }
    }
    for t in lib.types {
        if seen.insert(t.clone()) {
            out.push(CompletionItem {
                label: t.clone(),
                insert_text: t,
                detail: "Type".to_string(),
                kind: CompletionKind::Type,
            });
        }
    }
    for b in lib.builtins {
        if seen.insert(b.label.clone()) {
            out.push(CompletionItem {
                label: b.label,
                insert_text: b.insert,
                detail: b.detail,
                kind: CompletionKind::Function,
            });
        }
    }
    for s in lib.snippets {
        if seen.insert(s.label.clone()) {
            out.push(CompletionItem {
                label: s.label,
                insert_text: s.insert,
                detail: s.detail,
                kind: CompletionKind::Snippet,
            });
        }
    }
}

fn load_slug_recursive(
    slug: &str,
    out: &mut Vec<CompletionItem>,
    seen: &mut HashSet<String>,
    visited: &mut HashSet<String>,
) {
    if !visited.insert(slug.to_string()) {
        return;
    }

    // 1. Eingebettete JSON-Library laden
    if let Some(raw) = embedded_json(slug) {
        if let Ok(parsed) = serde_json::from_str::<LangLibFile>(raw) {
            let parents = parsed.extends.clone();
            push_lib_items(parsed, out, seen);
            for parent in parents {
                load_slug_recursive(&parent, out, seen, visited);
            }
        }
    }

    // 2. Optionale User-Library aus ~/.config/codecraft/completions/<slug>.json dazumischen
    if let Some(path) = user_override_path(slug) {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(parsed) = serde_json::from_str::<LangLibFile>(&raw) {
                let parents = parsed.extends.clone();
                push_lib_items(parsed, out, seen);
                for parent in parents {
                    load_slug_recursive(&parent, out, seen, visited);
                }
            }
        }
    }
}

pub(super) fn cached_library(lang: &str) -> Vec<CompletionItem> {
    static CACHE: OnceLock<Mutex<HashMap<String, Vec<CompletionItem>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let slug = language_slug(lang);

    if let Ok(guard) = cache.lock() {
        if let Some(items) = guard.get(slug) {
            return items.clone();
        }
    }

    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut visited = HashSet::new();
    load_slug_recursive(slug, &mut out, &mut seen, &mut visited);

    if let Ok(mut guard) = cache.lock() {
        guard.insert(slug.to_string(), out.clone());
    }
    out
}

