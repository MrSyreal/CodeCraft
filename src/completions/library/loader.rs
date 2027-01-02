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
#[serde(untagged)]
enum LibEntry {
    /// Kurzform: nackter Name, z. B. `"abs"`. Einfügen = Name, Detail = Builtin.
    Name(String),
    /// Vollform mit Label, Einfügetext und Detail.
    Full {
        label: String,
        insert: String,
        detail: String,
    },
}

impl LibEntry {
    fn into_parts(self) -> (String, String, String) {
        match self {
            LibEntry::Name(n) => (n.clone(), n, "Builtin".to_string()),
            LibEntry::Full { label, insert, detail } => (label, insert, detail),
        }
    }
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
        let (label, insert, detail) = b.into_parts();
        if seen.insert(label.clone()) {
            out.push(CompletionItem {
                label,
                insert_text: insert,
                detail,
                kind: CompletionKind::Function,
            });
        }
    }
    for s in lib.snippets {
        let (label, insert, detail) = s.into_parts();
        if seen.insert(label.clone()) {
            out.push(CompletionItem {
                label,
                insert_text: insert,
                detail,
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

static CACHE: OnceLock<Mutex<HashMap<String, Vec<CompletionItem>>>> = OnceLock::new();

pub(super) fn cached_library(lang: &str) -> Vec<CompletionItem> {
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


/// Pfad der Nutzer-Vervollständigungsdatei für eine Sprache (Slug).
pub fn user_completion_file(slug: &str) -> Option<PathBuf> {
    user_override_path(slug)
}

/// Liest den Inhalt der Nutzerdatei; leer, wenn sie nicht existiert.
pub fn read_user_completion(slug: &str) -> String {
    user_override_path(slug)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

/// Schreibt die Nutzerdatei, validiert das JSON vorher und leert den Cache.
pub fn write_user_completion(slug: &str, content: &str) -> Result<PathBuf, String> {
    serde_json::from_str::<serde_json::Value>(content)
        .map_err(|e| format!("Ungültiges JSON: {e}"))?;
    let path = user_override_path(slug).ok_or("HOME nicht gesetzt")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, content).map_err(|e| e.to_string())?;
    invalidate_cache(slug);
    Ok(path)
}

/// Entfernt einen Sprach-Eintrag aus dem Cache, damit die Änderung sofort wirkt.
pub fn invalidate_cache(slug: &str) {
    if let Some(cache) = CACHE.get() {
        if let Ok(mut guard) = cache.lock() {
            guard.remove(slug);
        }
    }
}

#[cfg(test)]
mod short_builtin_tests {
    use super::*;

    /// Regression: Builtins als nackte Strings (`"abs"`) dürfen die Sprache nicht leeren.
    #[test]
    fn short_form_builtins_load_items() {
        for slug in ["python", "odin", "javascript", "scss", "prisma", "elm"] {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            let mut visited = HashSet::new();
            load_slug_recursive(slug, &mut out, &mut seen, &mut visited);
            assert!(!out.is_empty(), "slug '{slug}' lieferte keine Completion-Items");
        }
    }
}
