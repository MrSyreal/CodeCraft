



#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum TestStatus {
    Pass,
    Warn,
    Fail,
}

#[cfg(feature = "maintainer-qa")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiAuditFocus {
    Full,
    Layout,
    SettingsAndGaps,
    AgentChat,
    PublicReadiness,
    Security,
    Performance,
    Refactoring,
    EditorLsp,
    UxI18n,
    GitDiffSync,
    BuildTerminalDebug,
    TestCoverage,
    ErrorStability,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct TestCaseResult {
    pub category: String,
    pub name: String,
    pub status: TestStatus,
    pub detail: String,
    pub duration_ms: u128,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct SelfTestReport {
    pub cases: Vec<TestCaseResult>,
    pub total_ms: u128,
    pub thin_languages: Vec<String>,
    #[allow(dead_code)]
    pub missing_lsp_servers: Vec<String>,
    pub parity_score_pct: usize,
    pub missing_ide_features: Vec<String>,
    pub missing_settings: Vec<String>,
    pub layout_findings: Vec<String>,
    pub agent_chat_findings: Vec<String>,
}

impl SelfTestReport {
    pub fn passed(&self) -> usize {
        self.cases.iter().filter(|c| c.status == TestStatus::Pass).count()
    }
    pub fn warned(&self) -> usize {
        self.cases.iter().filter(|c| c.status == TestStatus::Warn).count()
    }
    pub fn failed(&self) -> usize {
        self.cases.iter().filter(|c| c.status == TestStatus::Fail).count()
    }
}

/// Erzeugt eine anonymisierte Bug-Report-Diagnose (ohne Pfade, Nutzernamen oder API-Keys).
pub fn build_bug_report_markdown(report: &SelfTestReport) -> String {
    let mut out = String::new();
    out.push_str("### CodeCraft Bug-Report Diagnose\n");
    out.push_str(&format!(
        "- **Version:** v{}\n- **OS / Arch:** {} / {}\n- **Self-Test:** {} PASS, {} WARN, {} FAIL ({} ms)\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        report.passed(),
        report.warned(),
        report.failed(),
        report.total_ms,
    ));
    let problems: Vec<_> = report
        .cases
        .iter()
        .filter(|c| !matches!(c.status, TestStatus::Pass))
        .collect();
    if !problems.is_empty() {
        out.push_str("\n#### Auffälligkeiten (WARN / FAIL)\n");
        for c in problems {
            out.push_str(&format!("- `{:?}` [{}] {}\n", c.status, c.category, c.name));
        }
    }
    out
}
