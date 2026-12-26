use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Clone, Debug)]
pub struct GitChange {
    pub status: String,
    pub path: String,
    pub staged: bool,
}

#[derive(Clone, Debug)]
pub struct GitDiffHunk {
    pub header: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct GitDiffView {
    pub file_path: String,
    pub staged: bool,
    pub file_header: Vec<String>,
    pub hunks: Vec<GitDiffHunk>,
}

#[derive(Clone, Debug, Default)]
pub struct GitState {
    pub is_repo: bool,
    pub branch: String,
    pub branches: Vec<String>,
    pub new_branch_name: String,
    pub stash_count: usize,
    pub staged_changes: Vec<GitChange>,
    pub unstaged_changes: Vec<GitChange>,
    pub commit_msg: String,
    pub last_output: String,
    pub show_clone_dialog: bool,
    pub clone_url: String,
    pub clone_target: String,
    pub active_diff: Option<GitDiffView>,
    pub unified_diff_mode: bool,
}

impl GitState {
    pub fn refresh(&mut self, workspace: Option<&Path>) {
        self.staged_changes.clear();
        self.unstaged_changes.clear();
        self.branch.clear();
        self.branches.clear();
        self.stash_count = 0;
        self.is_repo = false;

        let Some(ws) = workspace else {
            return;
        };

        if let Ok(out) = Command::new("git")
            .args(["rev-parse", "--is-inside-work-tree"])
            .current_dir(ws)
            .output()
        {
            if out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == "true" {
                self.is_repo = true;
            }
        }
        if !self.is_repo {
            return;
        }

        if let Ok(out) = Command::new("git")
            .args(["rev-parse", "--abbrev-ref", "HEAD"])
            .current_dir(ws)
            .output()
        {
            if out.status.success() {
                self.branch = String::from_utf8_lossy(&out.stdout).trim().to_string();
            }
        }

        if let Ok(out) = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(ws)
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    if line.len() < 4 {
                        continue;
                    }
                    let mut chars = line.chars();
                    let x = chars.next().unwrap_or(' ');
                    let y = chars.next().unwrap_or(' ');
                    let path = line[3..].trim().to_string();

                    if x != ' ' && x != '?' {
                        self.staged_changes.push(GitChange {
                            status: x.to_string(),
                            path: path.clone(),
                            staged: true,
                        });
                    }
                    if y != ' ' || x == '?' {
                        let st = if x == '?' { "U".to_string() } else { y.to_string() };
                        self.unstaged_changes.push(GitChange {
                            status: st,
                            path,
                            staged: false,
                        });
                    }
                }
            }
        }

        if let Ok(out) = Command::new("git")
            .args(["branch", "--format=%(refname:short)"])
            .current_dir(ws)
            .output()
        {
            if out.status.success() {
                self.branches = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
            }
        }

        if let Ok(out) = Command::new("git")
            .args(["stash", "list"])
            .current_dir(ws)
            .output()
        {
            if out.status.success() {
                self.stash_count = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .count();
            }
        }
    }

    pub fn init_repo(&mut self, ws: &Path) {
        self.run_simple(ws, &["init"], "Repository initialisiert.");
    }

    pub fn stage_file(&mut self, ws: &Path, rel: &str) {
        self.run_simple(ws, &["add", rel], &format!("Gestagt: {}", rel));
    }

    pub fn unstage_file(&mut self, ws: &Path, rel: &str) {
        self.run_simple(ws, &["reset", "HEAD", "--", rel], &format!("Entstagt: {}", rel));
    }

    pub fn discard_file(&mut self, ws: &Path, rel: &str) {
        self.run_simple(ws, &["checkout", "--", rel], &format!("Verworfen: {}", rel));
    }

    pub fn stage_all(&mut self, ws: &Path) {
        self.run_simple(ws, &["add", "-A"], "Alle Änderungen gestagt.");
    }

    pub fn commit(&mut self, ws: &Path) {
        let msg = self.commit_msg.trim().to_string();
        if msg.is_empty() {
            self.last_output = "Bitte Commit-Nachricht eingeben.".into();
            return;
        }
        match Command::new("git").args(["commit", "-m", &msg]).current_dir(ws).output() {
            Ok(out) if out.status.success() => {
                self.commit_msg.clear();
                self.last_output = "Commit erfolgreich erstellt.".into();
            }
            Ok(out) => {
                self.last_output = String::from_utf8_lossy(&out.stderr).trim().to_string();
            }
            Err(e) => {
                self.last_output = format!("Git-Fehler: {}", e);
            }
        }
        self.refresh(Some(ws));
    }

    pub fn pull(&mut self, ws: &Path) {
        self.run_simple(ws, &["pull"], "Pull abgeschlossen.");
    }

    pub fn push(&mut self, ws: &Path) {
        self.run_simple(ws, &["push"], "Push abgeschlossen.");
    }

    pub fn sync(&mut self, ws: &Path) {
        self.pull(ws);
        self.push(ws);
    }

    pub fn clone_repo(&mut self, url: &str, target_dir: &str) -> Result<std::path::PathBuf, String> {
        let url = url.trim();
        if url.is_empty() {
            return Err("Bitte eine Git-URL eingeben.".into());
        }
        let target = target_dir.trim();
        let out = if target.is_empty() {
            Command::new("git").args(["clone", url]).output()
        } else {
            Command::new("git").args(["clone", url, target]).output()
        };
        match out {
            Ok(o) if o.status.success() => {
                let path = if !target.is_empty() {
                    std::path::PathBuf::from(target)
                } else {
                    let name = url
                        .trim_end_matches('/')
                        .rsplit('/')
                        .next()
                        .unwrap_or("repo")
                        .trim_end_matches(".git");
                    std::path::PathBuf::from(name)
                };
                self.last_output = format!("Geklont nach {}", path.display());
                Ok(path)
            }
            Ok(o) => Err(String::from_utf8_lossy(&o.stderr).trim().to_string()),
            Err(e) => Err(format!("Git-Fehler: {}", e)),
        }
    }

    fn run_simple(&mut self, ws: &Path, args: &[&str], ok_msg: &str) {
        match Command::new("git").args(args).current_dir(ws).output() {
            Ok(out) if out.status.success() => self.last_output = ok_msg.into(),
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                self.last_output = if err.is_empty() { ok_msg.into() } else { err };
            }
            Err(e) => self.last_output = format!("Git-Fehler: {}", e),
        }
        self.refresh(Some(ws));
    }
}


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
    pub fn checkout_branch(&mut self, ws: &Path, branch: &str) {
        let b = branch.trim();
        if b.is_empty() || b == self.branch {
            return;
        }
        self.run_simple(ws, &["checkout", b], &format!("Gewechselt zu Branch '{}'.", b));
    }

    pub fn create_branch(&mut self, ws: &Path, name: &str) {
        let b = name.trim();
        if b.is_empty() {
            self.last_output = "Bitte einen Branch-Namen eingeben.".into();
            return;
        }
        self.run_simple(ws, &["checkout", "-b", b], &format!("Neuer Branch '{}' erstellt.", b));
    }

    pub fn stash_push(&mut self, ws: &Path) {
        self.run_simple(ws, &["stash", "push", "-u", "-m", "CodeCraft stash"], "Änderungen im Stash gesichert.");
    }

    pub fn stash_pop(&mut self, ws: &Path) {
        self.run_simple(ws, &["stash", "pop"], "Letzter Stash wiederhergestellt.");
    }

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
