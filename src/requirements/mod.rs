use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequirementKind {
    Functional,
    NonFunctional,
    Constraint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RequirementStatus {
    Draft,
    Approved,
    Implemented,
    Verified,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RequirementItem {
    pub id: String,
    pub kind: RequirementKind,
    pub title: String,
    pub acceptance_criteria: String,
    pub priority: u8,
    pub status: RequirementStatus,
    pub linked_files: Vec<String>,
    pub linked_tests: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct RequirementAnalysis {
    pub total: usize,
    pub coverage_pct: u8,
    pub gaps: Vec<String>,
    pub conflicts: Vec<String>,
}

#[derive(Default)]
pub struct RequirementsStore {
    pub items: Vec<RequirementItem>,
    pub draft_title: String,
    pub draft_criteria: String,
    pub last_analysis: RequirementAnalysis,
}

impl RequirementsStore {
    pub fn add_requirement(&mut self, kind: RequirementKind, title: &str, criteria: &str) -> String {
        let idx = self.items.len() + 1;
        let prefix = match kind {
            RequirementKind::Functional => "FR",
            RequirementKind::NonFunctional => "NFR",
            RequirementKind::Constraint => "CON",
        };
        let id = format!("{prefix}-{idx:03}");
        self.items.push(RequirementItem {
            id: id.clone(),
            kind,
            title: title.trim().to_string(),
            acceptance_criteria: criteria.trim().to_string(),
            priority: 2,
            status: RequirementStatus::Draft,
            linked_files: Vec::new(),
            linked_tests: Vec::new(),
        });
        self.analyze();
        id
    }

    pub fn analyze(&mut self) -> RequirementAnalysis {
        let total = self.items.len();
        let mut covered = 0usize;
        let mut gaps = Vec::new();
        let mut conflicts = Vec::new();

        for item in &self.items {
            let has_link = !item.linked_files.is_empty() || !item.linked_tests.is_empty();
            if has_link && !item.acceptance_criteria.trim().is_empty() {
                covered += 1;
            }
            if item.acceptance_criteria.trim().is_empty() {
                gaps.push(format!("{}: missing acceptance criteria", item.id));
            }
            if item.linked_tests.is_empty() {
                gaps.push(format!("{}: no linked verification test", item.id));
            }
            let low = item.title.to_ascii_lowercase();
            if low.contains("instant") && low.contains("offline-only") {
                conflicts.push(format!("{}: conflicting latency/offline constraint", item.id));
            }
        }

        let coverage_pct = covered
            .saturating_mul(100)
            .checked_div(total)
            .unwrap_or(100)
            .min(100) as u8;
        let report = RequirementAnalysis {
            total,
            coverage_pct,
            gaps,
            conflicts,
        };
        self.last_analysis = report.clone();
        report
    }

    pub fn export_markdown(&self, path: &Path) -> Result<(), String> {
        let mut out = String::from("# Requirements & Traceability\n\n");
        for r in &self.items {
            out.push_str(&format!(
                "- **{}** ({:?}, {:?}): {} — *AC:* {}\n",
                r.id, r.kind, r.status, r.title, r.acceptance_criteria
            ));
        }
        std::fs::write(path, out).map_err(|e| e.to_string())
    }
}
