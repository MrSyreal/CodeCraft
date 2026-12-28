use similar::{ChangeTag, TextDiff};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    pub sign: char, // '+', '-', ' '
    pub text: String,
}

pub fn compute_diff(old_text: &str, new_text: &str) -> Vec<DiffLine> {
    let diff = TextDiff::from_lines(old_text, new_text);
    let mut lines = Vec::new();
    for change in diff.iter_all_changes() {
        let sign = match change.tag() {
            ChangeTag::Delete => '-',
            ChangeTag::Insert => '+',
            ChangeTag::Equal => ' ',
        };
        lines.push(DiffLine {
            sign,
            text: change.value().trim_end_matches('\n').to_string(),
        });
    }
    lines
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ChangeStatus {
    Pending,
    Applied,
    Reverted,
}

/// Einzelne geplante oder angewendete Dateiänderung inklusive Original-Snapshot für Rollback.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct FileChange {
    pub path: PathBuf,
    /// `None` bedeutet: Datei existierte vor dem ChangeSet noch nicht (wird bei Rollback gelöscht).
    pub original_content: Option<String>,
    pub new_content: String,
    pub status: ChangeStatus,
    pub diff_lines: Vec<DiffLine>,
    pub added_lines: usize,
    pub removed_lines: usize,
    /// Optionaler Hook für Phase 4 (Erklär-/Lern-Modus: "Warum diese Änderung?").
    pub rationale: Option<String>,
    pub selected: bool,
}

#[allow(dead_code)]
impl FileChange {
    pub fn from_disk(path: PathBuf, new_content: String, rationale: Option<String>) -> Self {
        let original_content = std::fs::read_to_string(&path).ok();
        let old_ref = original_content.as_deref().unwrap_or("");
        let diff_lines = compute_diff(old_ref, &new_content);
        let added_lines = diff_lines.iter().filter(|l| l.sign == '+').count();
        let removed_lines = diff_lines.iter().filter(|l| l.sign == '-').count();
        Self {
            path,
            original_content,
            new_content,
            status: ChangeStatus::Pending,
            diff_lines,
            added_lines,
            removed_lines,
            rationale,
            selected: true,
        }
    }

    pub fn apply(&mut self) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(&self.path, &self.new_content)?;
        self.status = ChangeStatus::Applied;
        Ok(())
    }

    pub fn rollback(&mut self) -> std::io::Result<()> {
        match &self.original_content {
            Some(old) => {
                if let Some(parent) = self.path.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)?;
                    }
                }
                std::fs::write(&self.path, old)?;
            }
            None => {
                if self.path.exists() {
                    std::fs::remove_file(&self.path)?;
                }
            }
        }
        self.status = ChangeStatus::Reverted;
        Ok(())
    }
}

/// Gebündelte Multi-File-Änderung mit atomarem Rollback bei Fehlern.
#[derive(Clone, Debug, Default)]
#[allow(dead_code)]
pub struct ChangeSet {
    pub title: String,
    pub changes: Vec<FileChange>,
}

#[allow(dead_code)]
impl ChangeSet {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            changes: Vec::new(),
        }
    }

    pub fn add_file_change(
        &mut self,
        path: PathBuf,
        new_content: String,
        rationale: Option<String>,
    ) {
        self.changes
            .push(FileChange::from_disk(path, new_content, rationale));
    }

    /// Wendet alle noch ausstehenden Änderungen an. Bei einem I/O-Fehler werden
    /// bereits angewendete Dateien dieses Durchlaufs automatisch zurückgerollt.
    pub fn apply_all(&mut self) -> std::io::Result<usize> {
        let mut applied_indices: Vec<usize> = Vec::new();
        for (idx, change) in self.changes.iter_mut().enumerate() {
            if change.status == ChangeStatus::Applied {
                continue;
            }
            if let Err(err) = change.apply() {
                for prev_idx in applied_indices.into_iter().rev() {
                    let _ = self.changes[prev_idx].rollback();
                }
                return Err(err);
            }
            applied_indices.push(idx);
        }
        Ok(applied_indices.len())
    }

    /// Wendet alle ausgewählten, noch ausstehenden Änderungen atomar an.
    pub fn apply_selected(&mut self) -> std::io::Result<usize> {
        let mut applied_indices: Vec<usize> = Vec::new();
        for (idx, change) in self.changes.iter_mut().enumerate() {
            if !change.selected || change.status == ChangeStatus::Applied {
                continue;
            }
            if let Err(err) = change.apply() {
                for prev_idx in applied_indices.into_iter().rev() {
                    let _ = self.changes[prev_idx].rollback();
                }
                return Err(err);
            }
            applied_indices.push(idx);
        }
        Ok(applied_indices.len())
    }

    /// Rollt nur abgewählte, bereits angewendete Dateien zurück und liefert (Pfad, Originalinhalt).
    pub fn rollback_unselected(&mut self) -> std::io::Result<Vec<(PathBuf, Option<String>)>> {
        let mut reverted = Vec::new();
        for change in self.changes.iter_mut().rev() {
            if !change.selected && change.status == ChangeStatus::Applied {
                change.rollback()?;
                reverted.push((change.path.clone(), change.original_content.clone()));
            }
        }
        Ok(reverted)
    }

    /// Rollt alle angewendeten Änderungen dieses ChangeSets sauber zurück.
    pub fn rollback_all(&mut self) -> std::io::Result<usize> {
        let mut reverted = 0;
        for change in self.changes.iter_mut().rev() {
            if change.status == ChangeStatus::Applied {
                change.rollback()?;
                reverted += 1;
            }
        }
        Ok(reverted)
    }

    pub fn stats(&self) -> (usize, usize, usize) {
        let files = self.changes.len();
        let added: usize = self.changes.iter().map(|c| c.added_lines).sum();
        let removed: usize = self.changes.iter().map(|c| c.removed_lines).sum();
        (files, added, removed)
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    pub fn display_paths<'a>(&'a self, workspace: &'a Path) -> Vec<String> {
        self.changes
            .iter()
            .map(|c| {
                c.path
                    .strip_prefix(workspace)
                    .unwrap_or(&c.path)
                    .display()
                    .to_string()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_test_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("codecraft_diff_{}_{}", tag, nanos));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn changeset_apply_and_rollback_restores_existing_and_removes_new() {
        let dir = temp_test_dir("rollback");
        let existing = dir.join("lib.rs");
        let created = dir.join("nested").join("new_mod.rs");
        std::fs::write(&existing, "pub fn old() {}\n").unwrap();

        let mut cs = ChangeSet::new("Refactor demo");
        cs.add_file_change(
            existing.clone(),
            "pub fn new_fn() {}\n".to_string(),
            Some("Umbenennung für Klarheit".to_string()),
        );
        cs.add_file_change(created.clone(), "pub const X: i32 = 1;\n".to_string(), None);

        let (files, added, removed) = cs.stats();
        assert_eq!(files, 2);
        assert_eq!(added, 2);
        assert_eq!(removed, 1);

        assert_eq!(cs.apply_all().unwrap(), 2);
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "pub fn new_fn() {}\n");
        assert_eq!(std::fs::read_to_string(&created).unwrap(), "pub const X: i32 = 1;\n");

        assert_eq!(cs.rollback_all().unwrap(), 2);
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "pub fn old() {}\n");
        assert!(!created.exists());

        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod selective_tests {
    use super::*;

    #[test]
    fn selective_apply_and_rollback_unselected_work() {
        let dir = std::env::temp_dir().join(format!("codecraft_sel_diff_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("a.txt");
        let b = dir.join("b.txt");
        std::fs::write(&a, "old_a").unwrap();
        std::fs::write(&b, "old_b").unwrap();

        let mut cs = ChangeSet::new("selective");
        cs.add_file_change(a.clone(), "new_a".into(), None);
        cs.add_file_change(b.clone(), "new_b".into(), None);
        cs.changes[1].selected = false;

        assert_eq!(cs.apply_selected().unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "new_a");
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "old_b");

        cs.changes[1].selected = true;
        assert_eq!(cs.apply_selected().unwrap(), 1);
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "new_b");

        cs.changes[0].selected = false;
        let reverted = cs.rollback_unselected().unwrap();
        assert_eq!(reverted.len(), 1);
        assert_eq!(std::fs::read_to_string(&a).unwrap(), "old_a");
        assert_eq!(std::fs::read_to_string(&b).unwrap(), "new_b");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
