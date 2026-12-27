use std::fs;
use std::path::Path;

/// Löst einen relativen Pfad sicher innerhalb des Workspaces auf und blockiert Path-Traversal.
pub(crate) fn resolve_workspace_path(workspace: &Path, rel: &str) -> Result<std::path::PathBuf, String> {
    use std::path::Component;
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        let ws_canon = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
        if rel_path.starts_with(&ws_canon) || rel_path.starts_with(workspace) {
            return Ok(rel_path.to_path_buf());
        }
        return Err(format!("Zugriff außerhalb des Workspaces blockiert: {}", rel));
    }
    let mut normalized = std::path::PathBuf::new();
    for comp in rel_path.components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(format!("Path-Traversal außerhalb des Workspaces blockiert: {}", rel));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Ungültiger Pfad außerhalb des Workspaces: {}", rel));
            }
        }
    }
    Ok(workspace.join(normalized))
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum EditMatch {
    None,
    Ambiguous(usize),
    Unique {
        start: usize,
        end: usize,
        fuzzy_ws: bool,
    },
}

/// Findet `old_text` eindeutig in `orig` (erst exakt, bei 0 Treffern mit zeilenweisem Whitespace-Fallback).
pub(crate) fn find_unique_edit_span(orig: &str, old_text: &str) -> EditMatch {
    if old_text.is_empty() {
        return EditMatch::None;
    }
    let exact_count = orig.matches(old_text).count();
    if exact_count == 1 {
        if let Some(start) = orig.find(old_text) {
            return EditMatch::Unique {
                start,
                end: start + old_text.len(),
                fuzzy_ws: false,
            };
        }
    } else if exact_count > 1 {
        return EditMatch::Ambiguous(exact_count);
    }

    let needle: Vec<&str> = old_text.lines().map(str::trim).collect();
    if needle.is_empty() || needle.iter().all(|l| l.is_empty()) {
        return EditMatch::None;
    }

    let mut line_spans: Vec<(usize, usize, usize, &str)> = Vec::new();
    let mut offset = 0usize;
    for raw_line in orig.split_inclusive('\n') {
        let end_with_nl = offset + raw_line.len();
        let content = raw_line.trim_end_matches(['\r', '\n']);
        let end_no_nl = offset + content.len();
        line_spans.push((offset, end_no_nl, end_with_nl, content));
        offset = end_with_nl;
    }

    let w = needle.len();
    if line_spans.len() < w {
        return EditMatch::None;
    }
    let include_trailing_nl = old_text.ends_with('\n');
    let mut found: Vec<(usize, usize)> = Vec::new();
    for i in 0..=(line_spans.len() - w) {
        let matched = line_spans[i..i + w]
            .iter()
            .zip(needle.iter())
            .all(|(sp, n)| sp.3.trim() == *n);
        if matched {
            let start = line_spans[i].0;
            let end = if include_trailing_nl {
                line_spans[i + w - 1].2
            } else {
                line_spans[i + w - 1].1
            };
            found.push((start, end));
        }
    }

    match found.len() {
        0 => EditMatch::None,
        1 => EditMatch::Unique {
            start: found[0].0,
            end: found[0].1,
            fuzzy_ws: true,
        },
        n => EditMatch::Ambiguous(n),
    }
}

pub(crate) fn apply_unique_edit(
    orig: &str,
    old_text: &str,
    new_text: &str,
    rel: &str,
) -> Result<(String, bool), String> {
    match find_unique_edit_span(orig, old_text) {
        EditMatch::None => Err(format!(
            "'old_text' wurde in {} nicht gefunden. Lies den Bereich mit read_file (start_line/end_line) nach.",
            rel
        )),
        EditMatch::Ambiguous(n) => Err(format!(
            "'old_text' kommt {}x in {} vor und ist nicht eindeutig. Gib etwas mehr Kontextzeilen an.",
            n, rel
        )),
        EditMatch::Unique {
            start,
            end,
            fuzzy_ws,
        } => {
            let mut updated = String::with_capacity(orig.len() + new_text.len());
            updated.push_str(&orig[..start]);
            updated.push_str(new_text);
            updated.push_str(&orig[end..]);
            Ok((updated, fuzzy_ws))
        }
    }
}

