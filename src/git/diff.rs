use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use super::{GitDiffHunk, GitDiffView, GitState};

pub fn diff_lines(file: &Path) -> std::collections::HashMap<usize, char> {
    let mut map = std::collections::HashMap::new();
    let Some(parent) = file.parent() else {
        return map;
    };
    let Ok(out) = Command::new("git")
        .args(["diff", "-U0", "--"])
        .arg(file)
        .current_dir(parent)
        .output()
    else {
        return map;
    };
    if !out.status.success() {
        return map;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        if line.starts_with("@@ ") {
            // Format: @@ -a[,b] +c[,d] @@
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                let old_part = parts[1].trim_start_matches('-');
                let old_count: usize = old_part.split(',').nth(1).and_then(|s| s.parse().ok()).unwrap_or(1);
                let new_part = parts[2].trim_start_matches('+');
                let mut nit = new_part.split(',');
                let new_start: usize = nit.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                let new_count: usize = nit.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                if new_count == 0 {
                    let marker_line = new_start.max(1);
                    map.insert(marker_line, 'D');
                } else {
                    let kind = if old_count == 0 { 'A' } else { 'M' };
                    for offset in 0..new_count {
                        map.insert(new_start + offset, kind);
                    }
                }
            }
        }
    }
    map
}



impl GitState {
    pub fn open_diff(&mut self, ws: &Path, rel: &str, staged: bool) {
        let args: Vec<&str> = if staged {
            vec!["diff", "--cached", "--", rel]
        } else {
            vec!["diff", "--", rel]
        };
        match Command::new("git").args(&args).current_dir(ws).output() {
            Ok(out) if out.status.success() => {
                let raw = String::from_utf8_lossy(&out.stdout).to_string();
                let mut view = parse_unified_diff(&raw, rel, staged);
                if view.hunks.is_empty() && !staged {
                    // Fallback für neue (untracked) Textdateien als Vorschau
                    let full = ws.join(rel);
                    if let Ok(meta) = std::fs::metadata(&full) {
                        if meta.len() <= 200_000 {
                            if let Ok(content) = std::fs::read_to_string(&full) {
                                let lines: Vec<String> = content.lines().map(|l| format!("+{}", l)).collect();
                                if !lines.is_empty() {
                                    view.hunks.push(GitDiffHunk {
                                        header: format!("@@ -0,0 +1,{} @@ (neue Datei)", lines.len()),
                                        lines,
                                    });
                                }
                            }
                        }
                    }
                }
                self.active_diff = Some(view);
            }
            Ok(out) => {
                self.last_output = String::from_utf8_lossy(&out.stderr).trim().to_string();
            }
            Err(e) => {
                self.last_output = format!("Git-Diff-Fehler: {}", e);
            }
        }
    }

    pub fn apply_hunk(&mut self, ws: &Path, hunk_idx: usize, unstage: bool) {
        let Some(view) = self.active_diff.clone() else { return };
        let Some(hunk) = view.hunks.get(hunk_idx) else { return };
        if view.file_header.is_empty() {
            // Neue (untracked) Datei -> komplett stagen
            if !unstage {
                self.stage_file(ws, &view.file_path);
                self.active_diff = None;
            }
            return;
        }
        let patch = build_hunk_patch(&view.file_header, hunk);
        let mut args = vec!["apply", "--cached"];
        if unstage {
            args.push("--reverse");
        }
        args.push("-");

        let spawned = Command::new("git")
            .args(&args)
            .current_dir(ws)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();

        match spawned {
            Ok(mut child) => {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(patch.as_bytes());
                }
                match child.wait_with_output() {
                    Ok(out) if out.status.success() => {
                        self.last_output = if unstage {
                            format!("Hunk #{} entstagt ({}).", hunk_idx + 1, view.file_path)
                        } else {
                            format!("Hunk #{} gestagt ({}).", hunk_idx + 1, view.file_path)
                        };
                        self.refresh(Some(ws));
                        self.open_diff(ws, &view.file_path, view.staged);
                        if self.active_diff.as_ref().map(|d| d.hunks.is_empty()).unwrap_or(false) {
                            self.active_diff = None;
                        }
                    }
                    Ok(out) => {
                        self.last_output = String::from_utf8_lossy(&out.stderr).trim().to_string();
                    }
                    Err(e) => {
                        self.last_output = format!("Git-Apply-Fehler: {}", e);
                    }
                }
            }
            Err(e) => {
                self.last_output = format!("Git-Apply konnte nicht gestartet werden: {}", e);
            }
        }
    }
}


pub fn parse_unified_diff(raw: &str, file_path: &str, staged: bool) -> GitDiffView {
    let mut file_header = Vec::new();
    let mut hunks: Vec<GitDiffHunk> = Vec::new();
    let mut current: Option<GitDiffHunk> = None;

    for line in raw.lines() {
        if line.starts_with("@@ ") {
            if let Some(h) = current.take() {
                hunks.push(h);
            }
            current = Some(GitDiffHunk {
                header: line.to_string(),
                lines: Vec::new(),
            });
        } else if let Some(h) = current.as_mut() {
            h.lines.push(line.to_string());
        } else {
            file_header.push(line.to_string());
        }
    }
    if let Some(h) = current {
        hunks.push(h);
    }

    GitDiffView {
        file_path: file_path.to_string(),
        staged,
        file_header,
        hunks,
    }
}

pub fn build_hunk_patch(file_header: &[String], hunk: &GitDiffHunk) -> String {
    let mut out = String::new();
    for h in file_header {
        out.push_str(h);
        out.push('\n');
    }
    out.push_str(&hunk.header);
    out.push('\n');
    for l in &hunk.lines {
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// Wandelt einen Unified-Diff-Hunk in zeilenweise Side-by-Side-Paare `(links/alt, rechts/neu)` um.
pub fn build_side_by_side_rows(hunk: &GitDiffHunk) -> Vec<(Option<String>, Option<String>)> {
    let mut rows = Vec::new();
    let mut removed: Vec<String> = Vec::new();
    let mut added: Vec<String> = Vec::new();

    let flush = |rem: &mut Vec<String>, add: &mut Vec<String>, out: &mut Vec<(Option<String>, Option<String>)>| {
        let count = rem.len().max(add.len());
        for i in 0..count {
            out.push((rem.get(i).cloned(), add.get(i).cloned()));
        }
        rem.clear();
        add.clear();
    };

    for line in &hunk.lines {
        if line.starts_with('-') {
            removed.push(line.clone());
        } else if line.starts_with('+') {
            added.push(line.clone());
        } else {
            flush(&mut removed, &mut added, &mut rows);
            rows.push((Some(line.clone()), Some(line.clone())));
        }
    }
    flush(&mut removed, &mut added, &mut rows);
    rows
}

#[cfg(test)]
mod git_diff_tests {
    use super::*;

    #[test]
    fn parses_unified_diff_into_hunks_and_builds_patch() {
        let raw = "\
diff --git a/src/lib.rs b/src/lib.rs
index 1111111..2222222 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,3 @@
 fn a() {
-    let x = 1;
+    let x = 2;
 }
@@ -10,2 +10,3 @@
 fn b() {}
+fn c() {}
";
        let view = parse_unified_diff(raw, "src/lib.rs", false);
        assert_eq!(view.file_header.len(), 4);
        assert_eq!(view.hunks.len(), 2);
        let patch = build_hunk_patch(&view.file_header, &view.hunks[0]);
        assert!(patch.contains("+++ b/src/lib.rs\n@@ -1,3 +1,3 @@\n"));
        assert!(patch.contains("-    let x = 1;\n+    let x = 2;\n"));
        assert!(!patch.contains("fn c()"));
    }

    #[test]
    fn pairs_removed_and_added_lines_side_by_side() {
        let hunk = GitDiffHunk {
            header: "@@ -1,2 +1,3 @@".into(),
            lines: vec![
                " ctx".into(),
                "-old1".into(),
                "+new1".into(),
                "+new2".into(),
            ],
        };
        let rows = build_side_by_side_rows(&hunk);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], (Some(" ctx".into()), Some(" ctx".into())));
        assert_eq!(rows[1], (Some("-old1".into()), Some("+new1".into())));
        assert_eq!(rows[2], (None, Some("+new2".into())));
    }
}

pub fn hunk_contains_line(hunk: &GitDiffHunk, line_1based: usize) -> bool {
    let Some(plus_part) = hunk.header.split('+').nth(1) else {
        return false;
    };
    let span = plus_part.split_whitespace().next().unwrap_or("");
    let mut parts = span.split(',');
    let start: usize = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let count: usize = parts.next().and_then(|v| v.parse().ok()).unwrap_or(1);
    if start == 0 {
        return false;
    }
    let end = start + count.saturating_sub(1);
    line_1based >= start && line_1based <= end
}

impl GitState {
    pub fn stage_hunk_at_line(&mut self, ws: &Path, rel: &str, line_1based: usize) -> Result<String, String> {
        self.open_diff(ws, rel, false);
        let Some(view) = self.active_diff.clone() else {
            return Err("Kein unstaged Diff für diese Datei gefunden.".into());
        };
        let idx = view
            .hunks
            .iter()
            .position(|h| hunk_contains_line(h, line_1based))
            .or(if view.hunks.len() == 1 { Some(0) } else { None });
        let Some(hunk_idx) = idx else {
            return Err(format!("Kein Git-Hunk an Zeile {} gefunden.", line_1based));
        };
        self.apply_hunk(ws, hunk_idx, false);
        Ok(format!("Hunk #{} ({}) gestaged.", hunk_idx + 1, rel))
    }
}

#[cfg(test)]
mod editor_hunk_tests {
    use super::*;

    #[test]
    fn detects_line_inside_hunk_range() {
        let h = GitDiffHunk {
            header: "@@ -10,3 +12,4 @@ fn demo()".into(),
            lines: vec![],
        };
        assert!(!hunk_contains_line(&h, 11));
        assert!(hunk_contains_line(&h, 12));
        assert!(hunk_contains_line(&h, 15));
        assert!(!hunk_contains_line(&h, 16));
    }
}
