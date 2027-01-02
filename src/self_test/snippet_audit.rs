use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CodeSnippet {
    pub file: String,
    pub hunk_header: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SnippetFinding {
    pub file: String,
    pub severity: String, // "info" | "warn" | "block"
    pub summary: String,
}

pub fn extract_diff_snippets(unified_diff: &str, max_snippets: usize) -> Vec<CodeSnippet> {
    let mut out = Vec::new();
    let mut current_file = String::new();
    let mut current: Option<CodeSnippet> = None;

    for line in unified_diff.lines() {
        if let Some(rest) = line.strip_prefix("+++ b/") {
            if let Some(s) = current.take() {
                out.push(s);
                if out.len() >= max_snippets {
                    break;
                }
            }
            current_file = rest.to_string();
        } else if line.starts_with("@@ ") {
            if let Some(s) = current.take() {
                out.push(s);
                if out.len() >= max_snippets {
                    break;
                }
            }
            current = Some(CodeSnippet {
                file: current_file.clone(),
                hunk_header: line.to_string(),
                lines: Vec::new(),
            });
        } else if line.starts_with('+') || line.starts_with('-') || line.starts_with(' ') {
            if let Some(s) = current.as_mut() {
                s.lines.push(line.to_string());
            }
        }
    }

    if out.len() < max_snippets {
        if let Some(s) = current {
            out.push(s);
        }
    }
    out
}

pub fn redact_snippet(snippet: &CodeSnippet) -> CodeSnippet {
    let lines = snippet
        .lines
        .iter()
        .map(|l| {
            let lower = l.to_ascii_lowercase();
            if lower.contains("api_key")
                || lower.contains("secret")
                || lower.contains("token")
                || lower.contains("bearer ")
            {
                "[REDACTED_SECRET]".to_string()
            } else {
                l.clone()
            }
        })
        .collect();
    CodeSnippet {
        file: snippet.file.clone(),
        hunk_header: snippet.hunk_header.clone(),
        lines,
    }
}

pub fn build_audit_prompt(snippet: &CodeSnippet) -> String {
    let safe = redact_snippet(snippet);
    let body = safe.lines.join("\n");
    format!(
        "Audit this diff hunk. Return ONLY JSON array of {{\"severity\":\"info|warn|block\",\"summary\":\"...\"}}.\nFile: {}\nHunk: {}\n```diff\n{}\n```",
        safe.file, safe.hunk_header, body
    )
}

pub fn parse_audit_response(file: &str, raw: &str) -> Vec<SnippetFinding> {
    if let (Some(start), Some(end)) = (raw.find('['), raw.rfind(']')) {
        if start < end {
            if let Ok(items) = serde_json::from_str::<Vec<AuditItem>>(&raw[start..=end]) {
                return items
                    .into_iter()
                    .map(|it| SnippetFinding {
                        file: file.to_string(),
                        severity: normalize_severity(&it.severity),
                        summary: it.summary.trim().to_string(),
                    })
                    .collect();
            }
        }
    }

    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    vec![SnippetFinding {
        file: file.to_string(),
        severity: "info".to_string(),
        summary: trimmed.chars().take(240).collect(),
    }]
}

#[derive(Deserialize)]
struct AuditItem {
    #[serde(default)]
    file: Option<String>,
    severity: String,
    summary: String,
}

pub fn parse_agent_audit_response(fallback_file: &str, raw: &str) -> Vec<SnippetFinding> {
    if let (Some(start), Some(end)) = (raw.find('['), raw.rfind(']')) {
        if start < end {
            if let Ok(items) = serde_json::from_str::<Vec<AuditItem>>(&raw[start..=end]) {
                return items
                    .into_iter()
                    .map(|it| {
                        let file = it
                            .file
                            .as_deref()
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .unwrap_or(fallback_file)
                            .to_string();
                        SnippetFinding {
                            file,
                            severity: normalize_severity(&it.severity),
                            summary: it.summary.trim().to_string(),
                        }
                    })
                    .collect();
            }
        }
    }
    parse_audit_response(fallback_file, raw)
}

fn normalize_severity(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "block" | "critical" | "high" | "error" => "block".to_string(),
        "warn" | "warning" | "medium" => "warn".to_string(),
        _ => "info".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_snippets_and_redacts_secrets() {
        let diff = "\
diff --git a/src/app.rs b/src/app.rs
--- a/src/app.rs
+++ b/src/app.rs
@@ -1,3 +1,4 @@
 fn main() {
+    let api_key = \"secret-123\";
 }
";
        let snips = extract_diff_snippets(diff, 5);
        assert_eq!(snips.len(), 1);
        assert_eq!(snips[0].file, "src/app.rs");

        let prompt = build_audit_prompt(&snips[0]);
        assert!(prompt.contains("[REDACTED_SECRET]"));
        assert!(!prompt.contains("secret-123"));
    }

    #[test]
    fn parses_json_and_fallback_findings() {
        let parsed = parse_audit_response(
            "src/app.rs",
            "noise [{\"severity\":\"high\",\"summary\":\"Check unwrap\"}] tail",
        );
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].severity, "block");
        assert_eq!(parsed[0].summary, "Check unwrap");

        let fallback = parse_audit_response("src/app.rs", "Plain model note");
        assert_eq!(fallback.len(), 1);
        assert_eq!(fallback[0].severity, "info");
    }

    #[test]
    fn parses_agent_audit_response_with_file_override() {
        let raw = r#"```json
[{"file":"src/custom.rs","severity":"warn","summary":"Check unwrap"}]
```"#;
        let findings = parse_agent_audit_response("src/fallback.rs", raw);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].file, "src/custom.rs");
        assert_eq!(findings[0].severity, "warn");
        assert_eq!(findings[0].summary, "Check unwrap");
    }
}
