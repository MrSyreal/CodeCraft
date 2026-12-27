mod agent_checks;
mod build_checks;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::self_test::TestCaseResult;

pub(super) fn temp_workflow_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("codecraft_st_{}_{}", tag, nanos));
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub(super) fn run_workflow_checks(cases: &mut Vec<TestCaseResult>) {
    build_checks::run_build_workflow_checks(cases);
    agent_checks::run_agent_workflow_checks(cases);
}
