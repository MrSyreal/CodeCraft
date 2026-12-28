use std::path::Path;
use std::process::Command;
use super::{GitChange, GitState};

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
            self.last_output = "Please enter a commit message / Bitte Commit-Nachricht eingeben.".into();
            return;
        }
        match Command::new("git").args(["commit", "-m", &msg]).current_dir(ws).output() {
            Ok(out) if out.status.success() => {
                self.commit_msg.clear();
                self.last_output = "Commit created / Commit erfolgreich erstellt.".into();
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
                self.last_output = if err.is_empty() {
                    "git commit failed / fehlgeschlagen".into()
                } else {
                    err
                };
            }
            Err(e) => {
                self.last_output = format!(
                    "Git binary not found or failed ({}) — install git & check PATH / Git-Fehler: {}",
                    e, e
                );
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

}
