use std::path::Path;
use std::process::Command;

#[derive(Clone, Debug)]
pub struct GitChange {
    pub status: String,
    pub path: String,
    pub staged: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GitState {
    pub is_repo: bool,
    pub branch: String,
    pub staged_changes: Vec<GitChange>,
    pub unstaged_changes: Vec<GitChange>,
    pub commit_msg: String,
    pub last_output: String,
    pub show_clone_dialog: bool,
    pub clone_url: String,
    pub clone_target: String,
}

impl GitState {
    pub fn refresh(&mut self, workspace: Option<&Path>) {
        self.staged_changes.clear();
        self.unstaged_changes.clear();
        self.branch.clear();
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


#[allow(dead_code)]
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
