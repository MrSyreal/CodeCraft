use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

pub const MAX_SCAN_FILES: usize = 3_000;
const MAX_SCAN_BUDGET: Duration = Duration::from_millis(350);

#[derive(Debug)]
struct IgnoreRule {
    pattern: String,
    dir_only: bool,
    anchored: bool,
}

#[derive(Debug)]
pub struct IgnoreBudget {
    rules: Vec<IgnoreRule>,
    visited: usize,
    started: Instant,
    truncated: bool,
}

impl IgnoreBudget {
    pub fn new(workspace: &Path) -> Self {
        let mut rules = Vec::new();
        if let Ok(raw) = fs::read_to_string(workspace.join(".gitignore")) {
            for line in raw.lines() {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') || t.starts_with('!') {
                    continue;
                }
                let dir_only = t.ends_with('/');
                let anchored = t.starts_with('/');
                let pat = t.trim_start_matches('/').trim_end_matches('/').to_string();
                if !pat.is_empty() {
                    rules.push(IgnoreRule {
                        pattern: pat,
                        dir_only,
                        anchored,
                    });
                }
            }
        }
        Self {
            rules,
            visited: 0,
            started: Instant::now(),
            truncated: false,
        }
    }

    pub fn is_ignored(&self, rel_posix: &str, is_dir: bool) -> bool {
        let rel = rel_posix.trim_start_matches('/');
        let file_name = rel.rsplit('/').next().unwrap_or(rel);
        for rule in &self.rules {
            if rule.dir_only && !is_dir {
                // Auch Dateien innerhalb eines ignorierten Ordners überspringen
                let prefix = format!("{}/", rule.pattern);
                if rel.starts_with(&prefix) || rel.contains(&format!("/{}", prefix)) {
                    return true;
                }
                continue;
            }
            if rule.anchored || rule.pattern.contains('/') {
                if glob_match(&rule.pattern, rel) || rel.starts_with(&format!("{}/", rule.pattern)) {
                    return true;
                }
            } else if glob_match(&rule.pattern, file_name) {
                return true;
            }
        }
        false
    }

    /// Zählt besuchte Einträge und stoppt rechtzeitig bei riesigen Fremd-Repos.
    pub fn tick(&mut self) -> bool {
        self.visited += 1;
        if self.visited > MAX_SCAN_FILES || self.started.elapsed() > MAX_SCAN_BUDGET {
            self.truncated = true;
            return false;
        }
        true
    }

    pub fn was_truncated(&self) -> bool {
        self.truncated
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    if !pattern.contains('*') {
        return pattern == text;
    }
    let parts: Vec<&str> = pattern.split('*').collect();
    let mut pos = 0usize;
    for (idx, part) in parts.iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        if idx == 0 && !pattern.starts_with('*') {
            if !text.starts_with(part) {
                return false;
            }
            pos = part.len();
        } else if idx == parts.len() - 1 && !pattern.ends_with('*') {
            return text[pos..].ends_with(part);
        } else if let Some(found) = text[pos..].find(part) {
            pos += found + part.len();
        } else {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_root_gitignore_patterns() {
        let dir = std::env::temp_dir().join(format!("cc_ign_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(".gitignore"), "# comment\ngenerated/\n*.log\n/secret.txt\n").unwrap();

        let b = IgnoreBudget::new(&dir);
        assert!(b.is_ignored("generated", true));
        assert!(b.is_ignored("generated/foo.rs", false));
        assert!(b.is_ignored("logs/app.log", false));
        assert!(b.is_ignored("secret.txt", false));
        assert!(!b.is_ignored("src/main.rs", false));

        let _ = fs::remove_dir_all(&dir);
    }
}
