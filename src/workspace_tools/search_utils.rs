use std::path::{Path, PathBuf};
use walkdir::WalkDir;



pub(super) fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "venv" | "__pycache__" | "dist" | "build" | ".next" | ".idea"
    )
}

pub(super) fn collect_workspace_files(ws: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in WalkDir::new(ws)
        .max_depth(8)
        .into_iter()
        .filter_entry(|e| {
            if e.depth() == 0 {
                return true;
            }
            if e.file_type().is_dir() {
                if let Some(n) = e.file_name().to_str() {
                    return !is_ignored_dir(n);
                }
            }
            true
        })
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            files.push(entry.into_path());
            if files.len() >= 2000 {
                break;
            }
        }
    }
    files
}

/// Einfaches, schnelles Fuzzy-Scoring (Subsequence + Bonus für exakte/Wortanfang-Treffer).
pub(super) fn fuzzy_score(query: &str, candidate: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q: Vec<char> = query.to_ascii_lowercase().chars().collect();
    let c: Vec<char> = candidate.to_ascii_lowercase().chars().collect();
    let mut qi = 0usize;
    let mut score = 0i32;
    let mut consecutive = 0i32;

    for (ci, &ch) in c.iter().enumerate() {
        if qi < q.len() && ch == q[qi] {
            score += 10 + consecutive * 6;
            if ci == 0 || matches!(c[ci - 1], '/' | '\\' | '_' | '-' | '.') {
                score += 15;
            }
            consecutive += 1;
            qi += 1;
        } else {
            consecutive = 0;
        }
    }
    if qi == q.len() {
        Some(score - (c.len() as i32 / 4))
    } else {
        None
    }
}

