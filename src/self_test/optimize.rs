use std::path::Path;
use std::process::Command;

use crate::model::{ChatMessage, CodeCraftModel};
use crate::self_test::{run_full_self_test, SelfTestReport, TestStatus};

#[derive(Clone, Debug)]
pub struct OptimizationSnapshot {
    pub clippy_warnings: Vec<String>,
    pub large_files: Vec<(String, usize)>,
    pub slow_checks: Vec<(String, u128)>,
    pub issues: Vec<String>,
    pub code_smells: Vec<String>,
}

fn extract_fn_name(trimmed: &str) -> Option<String> {
    let rest = trimmed
        .strip_prefix("pub(crate) fn ")
        .or_else(|| trimmed.strip_prefix("pub(super) fn "))
        .or_else(|| trimmed.strip_prefix("pub fn "))
        .or_else(|| trimmed.strip_prefix("fn "))?;
    let name: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

fn scan_file_smells(
    rel_path: &str,
    txt: &str,
    unwrap_hits: &mut Vec<String>,
    allow_hits: &mut Vec<String>,
    todo_hits: &mut Vec<String>,
    long_fns: &mut Vec<(usize, String)>,
) {
    if rel_path.starts_with("src/self_test")
        || rel_path.ends_with("_tests.rs")
        || rel_path.ends_with("_test.rs")
    {
        return;
    }
    let mut in_test_mod = false;
    let mut brace_depth: i32 = 0;
    let mut pending_fn: Option<(usize, String)> = None;
    let mut active_fn: Option<(usize, String, i32)> = None;

    for (idx, line) in txt.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.starts_with("#[cfg(test)]") {
            in_test_mod = true;
        }
        if !in_test_mod {
            let comment_body = trimmed.strip_prefix("//").map(str::trim_start);
            if let Some(c) = comment_body {
                if c.starts_with("TODO") || c.starts_with("FIXME") {
                    todo_hits.push(format!("{}:{} — {}", rel_path, line_no, trimmed));
                }
            } else {
                if trimmed.contains(".unwrap()") || trimmed.contains(".expect(") {
                    unwrap_hits.push(format!(
                        "{}:{} — .unwrap()/.expect() im Produktivcode (erst mit read_file ±15 Zeilen prüfen)",
                        rel_path, line_no
                    ));
                }
                if trimmed.starts_with("#[allow(") {
                    allow_hits.push(format!("{}:{} — {}", rel_path, line_no, trimmed));
                }
                if active_fn.is_none() && pending_fn.is_none() {
                    if let Some(name) = extract_fn_name(trimmed) {
                        pending_fn = Some((line_no, name));
                    }
                }
            }

            let opens = line.bytes().filter(|&b| b == b'{').count() as i32;
            let closes = line.bytes().filter(|&b| b == b'}').count() as i32;
            if let Some((start_ln, name)) = pending_fn.as_ref() {
                if opens > 0 {
                    active_fn = Some((*start_ln, name.clone(), brace_depth));
                    pending_fn = None;
                } else if trimmed.ends_with(';') {
                    pending_fn = None;
                }
            }
            brace_depth += opens - closes;
            if let Some((start_ln, name, base_depth)) = active_fn.as_ref() {
                if brace_depth <= *base_depth {
                    let span = line_no.saturating_sub(*start_ln) + 1;
                    if span >= 120 {
                        long_fns.push((
                            span,
                            format!(
                                "{}:{}..{} ({} Zeilen) — Funktion `{}` (> 120 Zeilen)",
                                rel_path, start_ln, line_no, span, name
                            ),
                        ));
                    }
                    active_fn = None;
                }
            }
        }
    }
}

pub fn collect_optimization_snapshot(report: &SelfTestReport) -> OptimizationSnapshot {
    // 1. Echte Clippy-Hinweise (kurz & begrenzt)
    let mut clippy_warnings = Vec::new();
    if let Ok(out) = Command::new("cargo")
        .args(["clippy", "--quiet", "--message-format=short"])
        .output()
    {
        let stderr = String::from_utf8_lossy(&out.stderr);
        for line in stderr.lines() {
            let trimmed = line.trim();
            if trimmed.contains(": warning:") {
                clippy_warnings.push(trimmed.to_string());
                if clippy_warnings.len() >= 12 {
                    break;
                }
            }
        }
    }

    // 2. Größte Rust-Dateien & konkrete Code-Smells in src/
    let mut large_files: Vec<(String, usize)> = Vec::new();
    let mut unwrap_hits: Vec<String> = Vec::new();
    let mut allow_hits: Vec<String> = Vec::new();
    let mut todo_hits: Vec<String> = Vec::new();
    let mut long_fns: Vec<(usize, String)> = Vec::new();
    for entry in walkdir::WalkDir::new(Path::new("src"))
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        if let Ok(txt) = std::fs::read_to_string(entry.path()) {
            let rel = entry.path().to_string_lossy().replace('\\', "/");
            let lines = txt.lines().count();
            if lines >= 220 {
                large_files.push((rel.clone(), lines));
            }
            scan_file_smells(
                &rel,
                &txt,
                &mut unwrap_hits,
                &mut allow_hits,
                &mut todo_hits,
                &mut long_fns,
            );
        }
    }
    large_files.sort_by_key(|item| std::cmp::Reverse(item.1));
    large_files.truncate(5);
    long_fns.sort_by_key(|item| std::cmp::Reverse(item.0));
    let mut code_smells = Vec::new();
    code_smells.extend(unwrap_hits.into_iter().take(4));
    code_smells.extend(todo_hits.into_iter().take(3));
    code_smells.extend(allow_hits.into_iter().take(3));
    code_smells.extend(long_fns.into_iter().take(4).map(|(_, s)| s));

    // 3. Langsamste lokale Checks (ohne Netzwerk-Discovery/Link-Check)
    let mut slow_checks: Vec<(String, u128)> = report
        .cases
        .iter()
        .filter(|c| !c.category.contains("KI") && !c.category.contains("Links"))
        .map(|c| (format!("{} / {}", c.category, c.name), c.duration_ms))
        .collect();
    slow_checks.sort_by_key(|item| std::cmp::Reverse(item.1));
    slow_checks.truncate(5);

    // 4. Offene WARN/FAIL-Befunde
    let issues: Vec<String> = report
        .cases
        .iter()
        .filter(|c| c.status != TestStatus::Pass)
        .map(|c| format!("[{:?}] {} — {}", c.status, c.name, c.detail))
        .collect();

    OptimizationSnapshot {
        clippy_warnings,
        large_files,
        slow_checks,
        issues,
        code_smells,
    }
}

pub fn build_self_optimize_prompt(report: &SelfTestReport) -> String {
    build_self_optimize_prompt_with_lang(report, false)
}

pub fn build_self_optimize_prompt_with_lang(report: &SelfTestReport, is_en: bool) -> String {
    let snap = collect_optimization_snapshot(report);
    let mut out = String::new();
    if is_en {
        out.push_str(
            "You are the CodeCraft Read-Only Project Auditor. Analyze the diagnostic & performance data below and write a concise, actionable Markdown report (ready for a GitHub issue or PR comment). DO NOT modify any files.\n\n",
        );
    } else {
        out.push_str(
            "Du bist der CodeCraft Read-Only Projekt-Auditor. Analysiere die echten Diagnose- & Performance-Daten unten und erstelle einen klaren, priorisierten Markdown-Bericht (direkt nutzbar als GitHub-Issue- oder PR-Kommentar). Ändere KEINE Dateien eigenmächtig.\n\n",
        );
    }
    out.push_str("Regeln:\n");
    out.push_str("1. Strikt Read-Only: Nutze bei Bedarf nur `read_file` zum Prüfen, aber niemals `edit_file`, `write_file` oder `run_command`.\n");
    out.push_str("2. Priorisiere die Top-3-Punkte (WARN/FAIL -> Clippy-Warnungen -> Code-Smells -> Performance-Hotspots -> große Funktionen > 120 Zeilen).\n");
    out.push_str("3. Gib zu jedem Punkt `Datei:Zeile`, Ursache und einen konkreten Lösungsvorschlag im Klartext an, und beende mit `\"action\": null`.\n\n");

    out.push_str(&format!(
        "## Self-Test Status: {} PASS, {} WARN, {} FAIL ({} ms)\n",
        report.passed(),
        report.warned(),
        report.failed(),
        report.total_ms
    ));
    if !snap.issues.is_empty() {
        out.push_str("\n### Offene WARN/FAIL-Befunde:\n");
        for i in &snap.issues {
            out.push_str(&format!("- {}\n", i));
        }
    }

    out.push_str("\n### Clippy-Warnungen:\n");
    if snap.clippy_warnings.is_empty() {
        out.push_str("- Keine Clippy-Warnungen gefunden.\n");
    } else {
        for w in &snap.clippy_warnings {
            out.push_str(&format!("- {}\n", w));
        }
    }

    out.push_str("\n### Konkrete Code-Smells & Refactoring-Ziele (Datei:Zeile):\n");
    if snap.code_smells.is_empty() {
        out.push_str("- Keine akuten Code-Smells gefunden.\n");
    } else {
        for sm in &snap.code_smells {
            out.push_str(&format!("- {}\n", sm));
        }
    }

    out.push_str("\n### Größte Dateien in src/ (>= 220 Zeilen):\n");
    if snap.large_files.is_empty() {
        out.push_str("- Alle Dateien sind kompakt (< 220 Zeilen).\n");
    } else {
        for (path, lines) in &snap.large_files {
            out.push_str(&format!("- `{}`: {} Zeilen\n", path, lines));
        }
    }

    out.push_str("\n### Langsamste lokale Self-Test-Checks:\n");
    for (name, ms) in &snap.slow_checks {
        out.push_str(&format!("- {}: {} ms\n", name, ms));
    }

    out
}

/// Guardrail für KI-Selbst-Optimierungen:
/// Prüft das letzte Agent-ChangeSet mit `cargo check` + komplettem Self-Test.
/// Bei jedem Build- oder Testfehler wird automatisch atomar zurückgerollt.
pub fn verify_and_guard_last_changeset(m: &mut CodeCraftModel) {
    if m.last_agent_changeset.is_none() {
        m.status_message = "Kein aktives Agent-ChangeSet zum Prüfen vorhanden.".into();
        return;
    }

    let check_ok = Command::new("cargo")
        .args(["check", "--quiet"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !check_ok {
        crate::controller::rollback_last_agent_changeset(m);
        let msg = "🛡 Auto-Rollback ausgelöst: `cargo check` ist nach der Optimierung fehlgeschlagen. Vorheriger Zustand wurde atomar wiederhergestellt.".to_string();
        m.chat_history.push(ChatMessage {
            role: "System".into(),
            text: msg.clone(),
        });
        m.status_message = msg;
        return;
    }

    let report = run_full_self_test();
    let failed = report.failed();
    let passed = report.passed();
    let total = report.cases.len();

    if failed > 0 {
        crate::controller::rollback_last_agent_changeset(m);
        let msg = format!(
            "🛡 Auto-Rollback ausgelöst: Self-Test meldete {} FAIL ({}/{} PASS). Vorheriger Zustand wurde atomar wiederhergestellt.",
            failed, passed, total
        );
        m.self_test_report = Some(report);
        m.chat_history.push(ChatMessage {
            role: "System".into(),
            text: msg.clone(),
        });
        m.status_message = msg;
    } else {
        let msg = format!(
            "✓ Auto-Verify bestanden: `cargo check` OK & Self-Test {}/{} PASS (0 FAIL). Optimierung ist sicher!",
            passed, total
        );
        m.self_test_report = Some(report);
        m.chat_history.push(ChatMessage {
            role: "System".into(),
            text: msg.clone(),
        });
        m.status_message = msg;
    }
}
