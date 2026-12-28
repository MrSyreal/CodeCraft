use std::path::Path;
use std::process::Command;

use super::GitState;

impl GitState {
    pub fn is_rebasing(&self, ws: &Path) -> bool {
        let git_dir = ws.join(".git");
        git_dir.join("rebase-merge").exists() || git_dir.join("rebase-apply").exists()
    }

    pub fn rebase_onto(&mut self, ws: &Path, target: &str) {
        let target = target.trim();
        if target.is_empty() {
            self.last_output = "Rebase-Ziel (Branch/Commit) fehlt.".into();
            return;
        }
        self.run_history_cmd(ws, &["rebase", target]);
    }

    pub fn rebase_continue(&mut self, ws: &Path) {
        self.run_history_cmd(ws, &["rebase", "--continue"]);
    }

    pub fn rebase_abort(&mut self, ws: &Path) {
        self.run_history_cmd(ws, &["rebase", "--abort"]);
    }

    pub fn cherry_pick(&mut self, ws: &Path, commit_ref: &str) {
        let commit_ref = commit_ref.trim();
        if commit_ref.is_empty() {
            self.last_output = "Commit-Hash für Cherry-Pick fehlt.".into();
            return;
        }
        self.run_history_cmd(ws, &["cherry-pick", commit_ref]);
    }

    pub fn refresh_reflog(&mut self, ws: &Path, limit: usize) {
        let n = limit.clamp(1, 50).to_string();
        let out = Command::new("git")
            .args(["reflog", "-n", &n, "--pretty=format:%h %gd %gs"])
            .current_dir(ws)
            .output();
        match out {
            Ok(o) if o.status.success() => {
                self.reflog_entries = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect();
            }
            _ => {
                self.reflog_entries.clear();
            }
        }
    }

    fn run_history_cmd(&mut self, ws: &Path, args: &[&str]) {
        match Command::new("git").args(args).current_dir(ws).output() {
            Ok(o) => {
                let txt = format!(
                    "{}{}",
                    String::from_utf8_lossy(&o.stdout),
                    String::from_utf8_lossy(&o.stderr)
                );
                let trimmed = txt.trim();
                self.last_output = if trimmed.is_empty() {
                    if o.status.success() {
                        format!("git {} OK", args.join(" "))
                    } else {
                        format!("git {} failed / fehlgeschlagen", args.join(" "))
                    }
                } else {
                    trimmed.to_string()
                };
            }
            Err(e) => {
                self.last_output = format!(
                    "Git not available ({}) — check PATH / Git-Fehler: {}",
                    e, e
                )
            }
        }
        self.refresh(Some(ws));
        self.refresh_reflog(ws, 12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(ws: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(ws)
            .output()
            .expect("git command failed");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    #[test]
    fn reflog_and_cherry_pick_work_in_temp_repo() {
        let dir = std::env::temp_dir().join(format!("codecraft_git_hist_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        git(&dir, &["init"]);
        git(&dir, &["config", "user.name", "Test"]);
        git(&dir, &["config", "user.email", "test@example.com"]);

        std::fs::write(dir.join("a.txt"), "base
").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-m", "init"]);

        git(&dir, &["checkout", "-b", "feature"]);
        std::fs::write(dir.join("feat.txt"), "hello
").unwrap();
        git(&dir, &["add", "."]);
        git(&dir, &["commit", "-m", "add feat"]);
        let feat_sha = git(&dir, &["rev-parse", "--short", "HEAD"]);

        git(&dir, &["checkout", "-"]);
        let mut st = GitState::default();
        st.cherry_pick(&dir, &feat_sha);
        assert!(dir.join("feat.txt").exists(), "cherry-pick should apply feat.txt");
        assert!(!st.reflog_entries.is_empty(), "reflog should contain entries");
        assert!(!st.is_rebasing(&dir));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
