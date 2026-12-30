use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::BTreeSet;
use std::path::Path;

use crate::self_test::{TestCaseResult, TestStatus};
use super::record;

static LIVE_LINK_CHECK_UI: AtomicBool = AtomicBool::new(false);

pub fn is_live_link_check_enabled() -> bool {
    LIVE_LINK_CHECK_UI.load(Ordering::Relaxed)
}

pub fn set_live_link_check(enabled: bool) {
    LIVE_LINK_CHECK_UI.store(enabled, Ordering::Relaxed);
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(pos) = rest.find("http://").or_else(|| rest.find("https://")) {
        let slice = &rest[pos..];
        let end = slice
            .find(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')' | '>' | ']' | '`' | ',' | ';' | '\\'))
            .unwrap_or(slice.len());
        let url = slice[..end].trim_end_matches('.');
        if !url.is_empty() && url != "http://" && url != "https://" {
            out.push(url.to_string());
        }
        rest = &slice[end..];
    }
    out
}

pub(super) fn run_integrity_checks(cases: &mut Vec<TestCaseResult>) {
    // 1. Doku- & Konfigurations-Ziele (open_doc_file + agents.json)
    record(
        cases,
        "Integrität / Doku",
        "Verlinkte Doku-Dateien & agents.json Validierung",
        || {
            let required = ["README.md", "ARCHITECTURE.md", "EXTENSIONS.md", "AGENTS.md", "agents.json"];
            let missing: Vec<&str> = required.iter().copied().filter(|f| !Path::new(f).exists()).collect();
            let agents_ok = std::fs::read_to_string("agents.json")
                .ok()
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .is_some();

            if missing.is_empty() && agents_ok {
                (
                    TestStatus::Pass,
                    format!("Alle {} Doku-/Config-Ziele vorhanden & agents.json valides JSON", required.len()),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Fehlend: {:?}, agents.json OK: {}", missing, agents_ok),
                )
            }
        },
    );

    // 2. Alle HTTP/HTTPS-URLs im Repo (Syntax + optional Live-Check via CODECRAFT_CHECK_LINKS=1)
    record(
        cases,
        "Integrität / Links",
        "Alle HTTP/HTTPS-URLs in src/ & *.md (Syntax & optional Live-Check)",
        || {
            let mut urls = BTreeSet::new();
            for entry in walkdir::WalkDir::new("src")
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
            {
                if let Ok(txt) = std::fs::read_to_string(entry.path()) {
                    for u in extract_urls(&txt) {
                        urls.insert(u);
                    }
                }
            }
            if let Ok(entries) = std::fs::read_dir(".") {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|s| s.to_str()) == Some("md") {
                        if let Ok(txt) = std::fs::read_to_string(&p) {
                            for u in extract_urls(&txt) {
                                urls.insert(u);
                            }
                        }
                    }
                }
            }

            let malformed: Vec<String> = urls
                .iter()
                .filter(|u| {
                    !(u.starts_with("http://") || u.starts_with("https://"))
                        || u.len() < 12
                        || u.contains("..")
                })
                .cloned()
                .collect();

            let live_check = is_live_link_check_enabled() || std::env::var("CODECRAFT_CHECK_LINKS").ok().as_deref() == Some("1");
            let mut broken_live = Vec::new();
            let mut checked_live = 0usize;

            if live_check {
                let agent = ureq::AgentBuilder::new()
                    .timeout(std::time::Duration::from_secs(4))
                    .build();
                for u in &urls {
                    // Lokale / Template / Placeholder / API-Base-URLs beim Live-Web-Check überspringen
                    if u.contains("127.0.0.1")
                        || u.contains("localhost")
                        || u.contains("192.168.")
                        || u.contains("{}")
                        || u.contains("/user/repo.git")
                        || u.contains("/api/")
                        || u.ends_with("/v1")
                        || u.ends_with("/openai")
                        || u.ends_with("anthropic.com")
                    {
                        continue;
                    }
                    checked_live += 1;
                    let res = match agent.head(u).call() {
                        Ok(resp) => Ok(resp),
                        Err(_) => agent.get(u).call(),
                    };
                    match res {
                        Ok(resp) if resp.status() < 400 => {}
                        Ok(resp) => broken_live.push(format!("{} (HTTP {})", u, resp.status())),
                        Err(e) => broken_live.push(format!("{} ({})", u, e)),
                    }
                }
            }

            if !malformed.is_empty() {
                (
                    TestStatus::Fail,
                    format!("Ungültige URLs gefunden: {}", malformed.join(", ")),
                )
            } else if !broken_live.is_empty() {
                (
                    TestStatus::Warn,
                    format!(
                        "{} URLs geprüft, {} nicht erreichbar: {}",
                        checked_live,
                        broken_live.len(),
                        broken_live.join(" | ")
                    ),
                )
            } else if live_check {
                (
                    TestStatus::Pass,
                    format!(
                        "{} eindeutige URLs valide & {} externe Links live erreichbar",
                        urls.len(),
                        checked_live
                    ),
                )
            } else {
                (
                    TestStatus::Pass,
                    format!(
                        "{} eindeutige URLs syntaktisch valide (Live-Check via CODECRAFT_CHECK_LINKS=1)",
                        urls.len()
                    ),
                )
            }
        },
    );

    // 3. Relative Markdown-Links in *.md
    record(
        cases,
        "Integrität / Doku",
        "Interne Markdown-Links in *.md auf gültige Ziele prüfen",
        || {
            let mut checked = 0usize;
            let mut broken = Vec::new();

            if let Ok(entries) = std::fs::read_dir(".") {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.extension().and_then(|s| s.to_str()) != Some("md") {
                        continue;
                    }
                    let Ok(txt) = std::fs::read_to_string(&p) else { continue };
                    let mut rest = txt.as_str();
                    while let Some(idx) = rest.find("](") {
                        let after = &rest[idx + 2..];
                        if let Some(end) = after.find(')') {
                            let target = after[..end].trim();
                            if !target.is_empty()
                                && !target.starts_with("http://")
                                && !target.starts_with("https://")
                                && !target.starts_with('#')
                                && !target.starts_with("mailto:")
                            {
                                let clean = target.split('#').next().unwrap_or(target);
                                checked += 1;
                                if !Path::new(clean).exists() {
                                    broken.push(format!("{}: {}", p.display(), clean));
                                }
                            }
                            rest = &after[end + 1..];
                        } else {
                            break;
                        }
                    }
                }
            }

            if broken.is_empty() {
                (
                    TestStatus::Pass,
                    format!("Alle {} lokalen Markdown-Links verweisen auf existierende Ziele", checked),
                )
            } else {
                (
                    TestStatus::Fail,
                    format!("Defekte lokale Markdown-Links: {}", broken.join(", ")),
                )
            }
        },
    );

    // 4. Public-Export-Wächter: Keine privaten LAN-IPs / Secrets im Public-Code
    record(
        cases,
        "Integrität / Public-Export",
        "Public-Export-Wächter (keine LAN-IPs / Secrets außerhalb maintainer-qa)",
        || {
            let mut hits = Vec::new();
            for entry in walkdir::WalkDir::new("src")
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
            {
                let path_str = entry.path().to_string_lossy();
                if path_str.contains("self_test") {
                    continue;
                }
                if let Ok(txt) = std::fs::read_to_string(entry.path()) {
                    let mut prev_is_maintainer_cfg = false;
                    for (idx, line) in txt.lines().enumerate() {
                        let trimmed = line.trim();
                        let has_secret_or_lan = line.contains("http://192.168.")
                            || line.contains("https://192.168.")
                            || line.contains("sk-proj-")
                            || line.contains("ghp_");
                        if has_secret_or_lan && !prev_is_maintainer_cfg {
                            hits.push(format!("{}:{}", path_str, idx + 1));
                        }
                        prev_is_maintainer_cfg = trimmed == "#[cfg(feature = \"maintainer-qa\")]";
                    }
                }
            }

            if hits.is_empty() {
                (
                    TestStatus::Pass,
                    "Keine privaten LAN-IPs oder hardcoded Secrets im Public-Code gefunden".into(),
                )
            } else {
                (
                    TestStatus::Warn,
                    format!(
                        "{} potenzielle Privat-Daten im Public-Code gefunden: {}",
                        hits.len(),
                        hits.join(", ")
                    ),
                )
            }
        },
    );

    record(
        cases,
        "Integrität",
        "Modul-Größe (Richtwert 600 Zeilen pro .rs-Datei, Funktionen ≤ 100 via Clippy)",
        || {
            const MAX_LINES: usize = 600;
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
            let mut stack = vec![root.clone()];
            let mut total_files = 0usize;
            let mut max_lines = 0usize;
            let mut max_file = String::new();
            let mut violations: Vec<(usize, String)> = Vec::new();

            while let Some(dir) = stack.pop() {
                let Ok(entries) = std::fs::read_dir(&dir) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        stack.push(path);
                    } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                        total_files += 1;
                        let count = std::fs::read_to_string(&path)
                            .map(|txt| txt.lines().count())
                            .unwrap_or(0);
                        let rel = path
                            .strip_prefix(&root)
                            .map(|r| format!("src/{}", r.display()))
                            .unwrap_or_else(|_| path.display().to_string());
                        if count > max_lines {
                            max_lines = count;
                            max_file = rel.clone();
                        }
                        if count > MAX_LINES {
                            violations.push((count, rel));
                        }
                    }
                }
            }

            if violations.is_empty() {
                (
                    TestStatus::Pass,
                    format!(
                        "Alle {} .rs-Dateien unter src/ sind ≤ {} Zeilen (Maximum: {} mit {} Z.)",
                        total_files, MAX_LINES, max_file, max_lines
                    ),
                )
            } else {
                violations.sort_by_key(|a| std::cmp::Reverse(a.0));
                let summary: Vec<String> = violations
                    .iter()
                    .map(|(n, f)| format!("{} ({} Z.)", f, n))
                    .collect();
                (
                    TestStatus::Warn,
                    format!(
                        "{} Datei(en) über dem {}-Zeilen-Richtwert (nur Hinweis, kein Blocker): {}",
                        violations.len(),
                        MAX_LINES,
                        summary.join(", ")
                    ),
                )
            }
        },
    );
}
