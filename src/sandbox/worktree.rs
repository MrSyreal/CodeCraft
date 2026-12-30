use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

use crate::diagnostics::workspace_qa::{
    run_workspace_qa, WorkspaceQaOptions, WorkspaceQaReport,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum IsolationBackend {
    GitWorktree,
    TempCopy,
}

impl IsolationBackend {
    pub fn label(self) -> &'static str {
        match self {
            IsolationBackend::GitWorktree => "git-worktree",
            IsolationBackend::TempCopy => "temp-copy",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorktreeSession {
    pub id: String,
    pub backend: IsolationBackend,
    pub original_workspace: PathBuf,
    pub sandbox_path: PathBuf,
    pub branch_name: Option<String>,
    pub created_unix: u64,
}

#[derive(Clone, Debug, Default)]
pub struct WorktreeDiffSummary {
    pub changed_files: Vec<String>,
    pub stat_text: String,
}

fn is_ignored_rel(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "venv" | "dist" | "build" | "__pycache__"
    )
}

pub fn is_git_repo(workspace: &Path) -> bool {
    Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(workspace)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn has_git_head(workspace: &Path) -> bool {
    Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(workspace)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn sanitize_label(label: &str) -> String {
    let clean: String = label
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let trimmed = clean.trim_matches('-');
    if trimmed.is_empty() {
        "task".into()
    } else {
        trimmed.chars().take(24).collect()
    }
}

fn copy_workspace_filtered(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Sandbox-Ordner erstellen fehlgeschlagen: {e}"))?;
    for entry in WalkDir::new(src)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !is_ignored_rel(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.ok())
    {
        let rel = entry
            .path()
            .strip_prefix(src)
            .map_err(|e| format!("Pfad-Fehler: {e}"))?;
        if rel.as_os_str().is_empty() {
            continue;
        }
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("mkdir {}: {e}", target.display()))?;
        } else if entry.file_type().is_file() {
            if let Some(parent) = target.parent() {
                let _ = fs::create_dir_all(parent);
            }
            fs::copy(entry.path(), &target)
                .map_err(|e| format!("copy {}: {e}", rel.display()))?;
        }
    }
    Ok(())
}

/// Erstellt eine isolierte Arbeitskopie für jedes beliebige Projekt:
/// nutzt `git worktree` bei Git-Repos (mit HEAD) oder sonst einen gefilterten `TempCopy`-Snapshot.
pub fn create_worktree_session(workspace: &Path, label: &str) -> Result<WorktreeSession, String> {
    let orig = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let safe_label = sanitize_label(label);
    let id = format!("{}-{}-{}", safe_label, std::process::id(), ts);
    let root = std::env::temp_dir().join("codecraft-worktrees");
    fs::create_dir_all(&root).map_err(|e| format!("Temp-Root fehlgeschlagen: {e}"))?;
    let sandbox_path = root.join(&id);

    if is_git_repo(&orig) && has_git_head(&orig) {
        let branch = format!("codecraft/ai-{id}");
        let out = Command::new("git")
            .args([
                "worktree",
                "add",
                "-b",
                &branch,
                &sandbox_path.to_string_lossy(),
                "HEAD",
            ])
            .current_dir(&orig)
            .output()
            .map_err(|e| format!("git worktree fehlgeschlagen: {e}"))?;
        if out.status.success() {
            return Ok(WorktreeSession {
                id,
                backend: IsolationBackend::GitWorktree,
                original_workspace: orig,
                sandbox_path,
                branch_name: Some(branch),
                created_unix: ts,
            });
        }
    }

    copy_workspace_filtered(&orig, &sandbox_path)?;
    Ok(WorktreeSession {
        id,
        backend: IsolationBackend::TempCopy,
        original_workspace: orig,
        sandbox_path,
        branch_name: None,
        created_unix: ts,
    })
}

fn collect_changed_files_copy(orig: &Path, sbx: &Path) -> Vec<String> {
    let mut changed = Vec::new();
    let mut seen = HashSet::new();
    for entry in WalkDir::new(sbx)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !is_ignored_rel(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let Ok(rel) = entry.path().strip_prefix(sbx) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().to_string();
        seen.insert(rel_str.clone());
        let orig_file = orig.join(rel);
        let same = match (fs::read(&orig_file), fs::read(entry.path())) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        };
        if !same {
            changed.push(rel_str);
        }
    }
    changed.sort();
    changed
}

pub fn diff_summary(session: &WorktreeSession) -> Result<WorktreeDiffSummary, String> {
    if session.backend == IsolationBackend::GitWorktree {
        let status = Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&session.sandbox_path)
            .output()
            .map_err(|e| format!("git status fehlgeschlagen: {e}"))?;
        let mut files = Vec::new();
        for ln in String::from_utf8_lossy(&status.stdout).lines() {
            if ln.len() >= 4 {
                files.push(ln[3..].trim().to_string());
            }
        }
        let stat = Command::new("git")
            .args(["diff", "--stat"])
            .current_dir(&session.sandbox_path)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        return Ok(WorktreeDiffSummary {
            changed_files: files,
            stat_text: stat,
        });
    }

    let files = collect_changed_files_copy(&session.original_workspace, &session.sandbox_path);
    let stat_text = format!("{} geänderte/neue Datei(en)", files.len());
    Ok(WorktreeDiffSummary {
        changed_files: files,
        stat_text,
    })
}

/// Führt die projekt-bewusste Workspace-QA-Pipeline direkt innerhalb des isolierten Worktrees aus.
pub fn verify_worktree(session: &WorktreeSession, opts: &WorkspaceQaOptions) -> WorkspaceQaReport {
    run_workspace_qa(&session.sandbox_path, opts)
}

/// Übernimmt alle geänderten und neuen Dateien aus der isolierten Sandbox in den echten Workspace
/// und räumt den Worktree/Wegwerf-Branch anschließend sauber auf.
pub fn apply_worktree_to_workspace(session: &WorktreeSession) -> Result<Vec<String>, String> {
    let summary = diff_summary(session)?;
    let mut applied = Vec::new();
    for rel in &summary.changed_files {
        let src = session.sandbox_path.join(rel);
        let dst = session.original_workspace.join(rel);
        if src.is_file() {
            if let Some(parent) = dst.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Zielordner {} fehlgeschlagen: {e}", parent.display()))?;
            }
            fs::copy(&src, &dst)
                .map_err(|e| format!("Übernahme von {} fehlgeschlagen: {e}", rel))?;
            applied.push(rel.clone());
        } else if !src.exists() && dst.is_file() {
            let _ = fs::remove_file(&dst);
            applied.push(format!("{rel} (gelöscht)"));
        }
    }
    discard_worktree(session)?;
    Ok(applied)
}

/// Verwirft die isolierte Sandbox vollständig, ohne den echten Workspace anzufassen.
pub fn discard_worktree(session: &WorktreeSession) -> Result<(), String> {
    if session.backend == IsolationBackend::GitWorktree {
        let _ = Command::new("git")
            .args([
                "worktree",
                "remove",
                "--force",
                &session.sandbox_path.to_string_lossy(),
            ])
            .current_dir(&session.original_workspace)
            .output();
        if let Some(branch) = &session.branch_name {
            let _ = Command::new("git")
                .args(["branch", "-D", branch])
                .current_dir(&session.original_workspace)
                .output();
        }
    }
    if session.sandbox_path.exists() {
        let _ = fs::remove_dir_all(&session.sandbox_path);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git_ok(dir: &Path, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .output()
            .expect("git command");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    }

    #[test]
    fn git_worktree_isolates_verifies_and_applies_cleanly() {
        let dir = std::env::temp_dir().join(format!("codecraft_wt_git_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        git_ok(&dir, &["init"]);
        git_ok(&dir, &["config", "user.email", "test@codecraft.local"]);
        git_ok(&dir, &["config", "user.name", "CodeCraft Test"]);
        fs::write(dir.join("hello.txt"), "v1\n").unwrap();
        git_ok(&dir, &["add", "."]);
        git_ok(&dir, &["commit", "-m", "init"]);

        let sess = create_worktree_session(&dir, "demo").expect("create worktree");
        assert_eq!(sess.backend, IsolationBackend::GitWorktree);

        fs::write(sess.sandbox_path.join("hello.txt"), "v2_from_ai\n").unwrap();
        fs::write(sess.sandbox_path.join("new_file.txt"), "created\n").unwrap();
        // Haupt-Workspace bleibt waehrend der Arbeit unberuehrt
        assert_eq!(fs::read_to_string(dir.join("hello.txt")).unwrap(), "v1\n");
        assert!(!dir.join("new_file.txt").exists());

        let rep = verify_worktree(
            &sess,
            &WorkspaceQaOptions {
                run_commands: false,
                write_report: "off".into(),
                ..Default::default()
            },
        );
        assert_eq!(rep.overall, crate::diagnostics::workspace_qa::StageStatus::Pass);

        let applied = apply_worktree_to_workspace(&sess).expect("apply worktree");
        assert!(applied.iter().any(|f| f == "hello.txt"));
        assert!(applied.iter().any(|f| f == "new_file.txt"));
        assert_eq!(fs::read_to_string(dir.join("hello.txt")).unwrap(), "v2_from_ai\n");
        assert!(!sess.sandbox_path.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn non_git_project_uses_temp_copy_isolation_and_discard() {
        let dir = std::env::temp_dir().join(format!("codecraft_wt_plain_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("app.py"), "print('v1')\n").unwrap();

        let sess = create_worktree_session(&dir, "python-app").expect("create copy sandbox");
        assert_eq!(sess.backend, IsolationBackend::TempCopy);
        fs::write(sess.sandbox_path.join("app.py"), "print('broken')\n").unwrap();

        let diff = diff_summary(&sess).expect("diff");
        assert_eq!(diff.changed_files, vec!["app.py".to_string()]);

        discard_worktree(&sess).expect("discard");
        assert_eq!(fs::read_to_string(dir.join("app.py")).unwrap(), "print('v1')\n");
        assert!(!sess.sandbox_path.exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
