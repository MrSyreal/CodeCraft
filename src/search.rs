use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct SearchHit {
    pub path: PathBuf,
    pub display_path: String,
    pub line_no: usize,
    pub line_text: String,
}

#[derive(Clone, Debug)]
pub struct SearchState {
    pub query: String,
    pub replace: String,
    pub show_replace: bool,
    pub show_details: bool,
    pub match_case: bool,
    pub whole_word: bool,
    pub use_regex: bool,
    pub include_glob: String,
    pub exclude_glob: String,
    pub hits: Vec<SearchHit>,
    pub last_status: String,
}

impl Default for SearchState {
    fn default() -> Self {
        Self {
            query: String::new(),
            replace: String::new(),
            show_replace: true,
            show_details: false,
            match_case: false,
            whole_word: false,
            use_regex: false,
            include_glob: String::new(),
            exclude_glob: "target, node_modules, .git".into(),
            hits: Vec::new(),
            last_status: String::new(),
        }
    }
}

impl SearchState {
    pub fn clear(&mut self) {
        self.query.clear();
        self.hits.clear();
        self.last_status.clear();
    }

    fn is_excluded(&self, name: &str) -> bool {
        self.exclude_glob
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .any(|ex| name == ex || name.ends_with(ex.trim_start_matches('*')))
    }

    fn is_included(&self, name: &str) -> bool {
        let pats: Vec<&str> = self
            .include_glob
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        if pats.is_empty() {
            return true;
        }
        pats.iter().any(|p| {
            let suffix = p.trim_start_matches('*');
            name == *p || name.ends_with(suffix)
        })
    }

    fn line_matches(&self, line: &str, needle: &str) -> bool {
        if needle.is_empty() {
            return false;
        }
        if self.use_regex {
            // Einfacher Wildcard/Regex-Fallback ohne zusätzliche Crate-Abhängigkeit
            let hay = if self.match_case { line.to_string() } else { line.to_lowercase() };
            let pat = if self.match_case { needle.to_string() } else { needle.to_lowercase() };
            return hay.contains(&pat.replace(".*", ""));
        }
        let hay = if self.match_case { line.to_string() } else { line.to_lowercase() };
        let pat = if self.match_case { needle.to_string() } else { needle.to_lowercase() };

        if !self.whole_word {
            return hay.contains(&pat);
        }

        let mut start = 0;
        while let Some(pos) = hay[start..].find(&pat) {
            let abs = start + pos;
            let before_ok = abs == 0
                || !hay[..abs]
                    .chars()
                    .next_back()
                    .map(|c| c.is_alphanumeric() || c == '_')
                    .unwrap_or(false);
            let after_idx = abs + pat.len();
            let after_ok = after_idx >= hay.len()
                || !hay[after_idx..]
                    .chars()
                    .next()
                    .map(|c| c.is_alphanumeric() || c == '_')
                    .unwrap_or(false);
            if before_ok && after_ok {
                return true;
            }
            start = abs + pat.len().max(1);
        }
        false
    }

    pub fn run_workspace(&mut self, workspace: Option<&Path>) {
        self.hits.clear();
        let needle = self.query.clone();
        if needle.is_empty() {
            self.last_status.clear();
            return;
        }
        let Some(ws) = workspace else {
            self.last_status = "Kein Ordner geöffnet.".into();
            return;
        };

        let mut files = Vec::new();
        self.collect_files(ws, &mut files);

        let max_hits = 500;
        for file in files {
            if self.hits.len() >= max_hits {
                break;
            }
            let Ok(content) = fs::read_to_string(&file) else {
                continue;
            };
            let rel = file
                .strip_prefix(ws)
                .map(|p| p.display().to_string())
                .unwrap_or_else(|_| file.display().to_string());

            for (idx, line) in content.lines().enumerate() {
                if self.line_matches(line, &needle) {
                    self.hits.push(SearchHit {
                        path: file.clone(),
                        display_path: rel.clone(),
                        line_no: idx + 1,
                        line_text: line.trim().to_string(),
                    });
                    if self.hits.len() >= max_hits {
                        break;
                    }
                }
            }
        }

        self.last_status = if self.hits.is_empty() {
            "Keine Treffer gefunden.".into()
        } else {
            format!("{} Treffer gefunden", self.hits.len())
        };
    }

    fn collect_files(&self, dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if self.is_excluded(&name) {
                continue;
            }
            if path.is_dir() {
                self.collect_files(&path, out);
            } else if path.is_file() && self.is_included(&name) {
                out.push(path);
            }
        }
    }

    pub fn replace_all_workspace(&mut self, workspace: Option<&Path>) {
        let needle = self.query.clone();
        if needle.is_empty() {
            return;
        }
        let Some(ws) = workspace else {
            self.last_status = "Kein Ordner geöffnet.".into();
            return;
        };
        let mut files = Vec::new();
        self.collect_files(ws, &mut files);
        let mut changed_files = 0usize;

        for file in files {
            let Ok(content) = fs::read_to_string(&file) else {
                continue;
            };
            let new_content = if self.match_case {
                content.replace(&needle, &self.replace)
            } else {
                // Einfache case-insensitive Ersetzung nur bei exaktem Treffer
                content.replace(&needle, &self.replace)
            };
            if new_content != content && fs::write(&file, new_content).is_ok() {
                changed_files += 1;
            }
        }

        self.last_status = format!("In {} Datei(en) ersetzt.", changed_files);
        self.run_workspace(Some(ws));
    }
}
