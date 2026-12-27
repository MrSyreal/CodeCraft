use std::path::{Path, PathBuf};
use super::{DiagnosticItem, DiagnosticSeverity, DiagnosticSource};

fn resolve_path(raw: &str, workspace: &Path) -> PathBuf {
    let p = PathBuf::from(raw.trim());
    if p.is_absolute() {
        p
    } else {
        workspace.join(p)
    }
}

fn parse_rust_header(line: &str) -> Option<(DiagnosticSeverity, Option<String>, String)> {
    let trimmed = line.trim_start();
    let (sev, rest) = if let Some(r) = trimmed.strip_prefix("error") {
        (DiagnosticSeverity::Error, r)
    } else {
        (DiagnosticSeverity::Warning, trimmed.strip_prefix("warning")?)
    };

    if let Some(after_bracket) = rest.strip_prefix('[') {
        let (code, after_code) = after_bracket.split_once("]:")?;
        return Some((sev, Some(code.trim().to_string()), after_code.trim().to_string()));
    }
    if let Some(msg) = rest.strip_prefix(':') {
        let msg = msg.trim();
        if !msg.is_empty() && !msg.starts_with("could not compile") && !msg.starts_with("aborting due to") {
            return Some((sev, None, msg.to_string()));
        }
    }
    None
}

fn parse_location_triple(loc: &str) -> Option<(&str, usize, Option<usize>)> {
    let parts: Vec<&str> = loc.trim().rsplitn(3, ':').collect();
    if parts.len() == 3 {
        if let (Ok(col), Ok(line)) = (parts[0].parse::<usize>(), parts[1].parse::<usize>()) {
            return Some((parts[2], line, Some(col)));
        }
    }
    let parts2: Vec<&str> = loc.trim().rsplitn(2, ':').collect();
    if parts2.len() == 2 {
        if let Ok(line) = parts2[0].parse::<usize>() {
            return Some((parts2[1], line, None));
        }
    }
    None
}

/// Parst Compiler-Ausgaben (Rust/Cargo, GCC/Clang/Go/TS, Python) in strukturierte `DiagnosticItem`s.
pub fn parse_compiler_output(output: &str, workspace: &Path) -> Vec<DiagnosticItem> {
    let mut items: Vec<DiagnosticItem> = Vec::new();
    let mut pending_rust: Option<(DiagnosticSeverity, Option<String>, String)> = None;

    for raw_line in output.lines() {
        let trimmed = raw_line.trim();

        // 1. Rust/Cargo Header (`error[E0382]: ...` / `warning: ...`)
        if let Some(header) = parse_rust_header(raw_line) {
            pending_rust = Some(header);
            continue;
        }

        // 2. Rust/Cargo Span (`--> src/main.rs:12:5`)
        if let Some(loc) = trimmed.strip_prefix("-->").map(str::trim) {
            if let (Some((sev, code, msg)), Some((file, line, col))) =
                (pending_rust.take(), parse_location_triple(loc))
            {
                items.push(DiagnosticItem {
                    file: resolve_path(file, workspace),
                    line,
                    col,
                    severity: sev,
                    code,
                    message: msg,
                    source: DiagnosticSource::Build,
                    suggestion: None,
                    explanation: None,
                });
                continue;
            }
        }

        // 3. Rust `help:`-Zeile an letztes Item anhängen
        if let Some(help) = trimmed.strip_prefix("help:").or_else(|| trimmed.strip_prefix("= help:")).map(str::trim) {
            if let Some(last) = items.last_mut() {
                if last.suggestion.is_none() && !help.is_empty() {
                    last.suggestion = Some(help.to_string());
                    continue;
                }
            }
        }

        // 4. Python Traceback (`File "app.py", line 42, in main`)
        if let Some(rest) = trimmed.strip_prefix("File \"") {
            if let Some((file, after_file)) = rest.split_once("\", line ") {
                let line_digits: String = after_file
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(line) = line_digits.parse::<usize>() {
                    items.push(DiagnosticItem {
                        file: resolve_path(file, workspace),
                        line,
                        col: None,
                        severity: DiagnosticSeverity::Error,
                        code: None,
                        message: trimmed.to_string(),
                        source: DiagnosticSource::Build,
                        suggestion: None,
                        explanation: None,
                    });
                    continue;
                }
            }
        }

        // 5. Standard-Format `file:line:col: error|warning: message` (GCC, Clang, Go, tsc)
        for (needle, sev) in [
            (": error:", DiagnosticSeverity::Error),
            (": warning:", DiagnosticSeverity::Warning),
        ] {
            if let Some((loc_part, msg_part)) = trimmed.split_once(needle) {
                if let Some((file, line, col)) = parse_location_triple(loc_part) {
                    if !file.is_empty() && !file.contains(' ') {
                        items.push(DiagnosticItem {
                            file: resolve_path(file, workspace),
                            line,
                            col,
                            severity: sev,
                            code: None,
                            message: msg_part.trim().to_string(),
                            source: DiagnosticSource::Build,
                            suggestion: None,
                            explanation: None,
                        });
                        break;
                    }
                }
            }
        }
    }

    // Doppelte Einträge entfernen
    let mut deduped: Vec<DiagnosticItem> = Vec::with_capacity(items.len());
    for item in items {
        if !deduped.iter().any(|d| {
            d.file == item.file
                && d.line == item.line
                && d.col == item.col
                && d.message == item.message
        }) {
            deduped.push(item);
        }
    }
    deduped
}

