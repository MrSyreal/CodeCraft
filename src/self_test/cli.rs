use super::{run_full_self_test, TestStatus};

/// CLI-Einstiegspunkt für `cargo run -- --self-test`.
pub fn run_cli_self_test() -> bool {
    println!("=== CodeCraft Vollständiger Self-Test & Parity-Audit ===");
    let report = run_full_self_test();
    for c in &report.cases {
        let icon = match c.status {
            TestStatus::Pass => "✓ PASS",
            TestStatus::Warn => "⚠ WARN",
            TestStatus::Fail => "✗ FAIL",
        };
        println!("{} | {:<16} | {:<48} | {:>4} ms | {}", icon, c.category, c.name, c.duration_ms, c.detail);
    }
    println!(
        "----------------------------------------------------------------\n\
         Gesamt: {} PASS, {} WARN, {} FAIL in {} ms | Parity Audit: {} %",
        report.passed(),
        report.warned(),
        report.failed(),
        report.total_ms,
        report.parity_score_pct
    );
    if !report.missing_ide_features.is_empty() {
        println!("Offene IDE-Features ({}): {}", report.missing_ide_features.len(), report.missing_ide_features.join(", "));
    }
    if !report.missing_settings.is_empty() {
        println!("Offene Einstellungen ({}): {}", report.missing_settings.len(), report.missing_settings.join(", "));
    }
    if !report.agent_chat_findings.is_empty() {
        println!("Offene KI-Chat-Features ({}): {}", report.agent_chat_findings.len(), report.agent_chat_findings.join(", "));
    }
    report.failed() == 0
}



/// Führt den Self-Test aus und gibt den vollständigen Report als JSON aus (für CI & Regressions-Tracking).
pub fn run_cli_self_test_json() -> bool {
    let rep = run_full_self_test();
    match serde_json::to_string_pretty(&rep) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("JSON-Serialisierung fehlgeschlagen: {}", e),
    }
    rep.failed() == 0
}
