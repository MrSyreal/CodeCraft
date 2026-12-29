use std::time::Instant;
use super::{SimResult, SimStage};

pub fn is_structural_lang(lang: &str) -> bool {
    matches!(
        lang,
        "json" | "jsonc" | "html" | "htm" | "svg" | "xml" | "css" | "scss" | "yaml" | "yml" | "toml" | "markdown" | "md"
    )
}

pub fn run_structural(lang: &str, code: &str) -> SimResult {
    let t0 = Instant::now();
    let lines = code.lines().count();
    let chars = code.chars().count();

    match lang {
        "json" | "jsonc" => {
            let cleaned = if lang == "jsonc" {
                code.lines()
                    .map(|l| l.split("//").next().unwrap_or(l))
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                code.to_string()
            };
            match serde_json::from_str::<serde_json::Value>(&cleaned) {
                Ok(val) => {
                    let kind = match &val {
                        serde_json::Value::Object(m) => format!("JSON Object ({} Keys)", m.len()),
                        serde_json::Value::Array(a) => format!("JSON Array ({} Elemente)", a.len()),
                        _ => "JSON Primitivwert".to_string(),
                    };
                    let pretty = serde_json::to_string_pretty(&val).unwrap_or_default();
                    let preview: String = pretty.lines().take(24).collect::<Vec<_>>().join("\n");
                    SimResult {
                        stage: SimStage::Structural,
                        language: lang.to_string(),
                        runner_label: "Struktur-Validator (JSON)".into(),
                        exit_code: Some(0),
                        duration_ms: t0.elapsed().as_millis() as u64,
                        stdout: format!("✓ Valides {}\nZeilen: {} | Zeichen: {}\n\n{}", kind, lines, chars, preview),
                        stderr: String::new(),
                        install_hint: None,
                        ai_prompt: None,
                    }
                }
                Err(e) => SimResult {
                    stage: SimStage::Structural,
                    language: lang.to_string(),
                    runner_label: "Struktur-Validator (JSON)".into(),
                    exit_code: Some(1),
                    duration_ms: t0.elapsed().as_millis() as u64,
                    stdout: String::new(),
                    stderr: format!("JSON-Syntaxfehler: {}", e),
                    install_hint: None,
                    ai_prompt: None,
                },
            }
        }
        "html" | "htm" | "svg" | "xml" => {
            let open_lt = code.matches('<').count();
            let close_gt = code.matches('>').count();
            let scripts = code.to_ascii_lowercase().matches("<script").count();
            let styles = code.to_ascii_lowercase().matches("<style").count();
            let warn = if open_lt != close_gt {
                format!("Warnung: Ungleiche Tag-Klammern ('<' = {}, '>' = {})", open_lt, close_gt)
            } else {
                String::new()
            };
            let ok = warn.is_empty();
            SimResult {
                stage: SimStage::Structural,
                language: lang.to_string(),
                runner_label: format!("Markup-Validator ({})", lang.to_ascii_uppercase()),
                exit_code: Some(if ok { 0 } else { 1 }),
                duration_ms: t0.elapsed().as_millis() as u64,
                stdout: format!(
                    "✓ {} analysiert ({} Zeilen, {} Tags, {} <script>, {} <style>)\nTipp: Für Live-Rendering die eingebaute Web-Vorschau nutzen.",
                    lang.to_ascii_uppercase(),
                    lines,
                    open_lt,
                    scripts,
                    styles
                ),
                stderr: warn,
                install_hint: None,
                ai_prompt: None,
            }
        }
        "css" | "scss" => {
            let open_b = code.matches('{').count();
            let close_b = code.matches('}').count();
            let rules = open_b.min(close_b);
            let err = if open_b != close_b {
                format!("Ungleiche geschweifte Klammern: '{{' = {}, '}}' = {}", open_b, close_b)
            } else {
                String::new()
            };
            SimResult {
                stage: SimStage::Structural,
                language: lang.to_string(),
                runner_label: "Stylesheet-Validator".into(),
                exit_code: Some(if err.is_empty() { 0 } else { 1 }),
                duration_ms: t0.elapsed().as_millis() as u64,
                stdout: format!("✓ {} Regelblöcke erkannt ({} Zeilen)", rules, lines),
                stderr: err,
                install_hint: None,
                ai_prompt: None,
            }
        }
        "yaml" | "yml" | "toml" => {
            let mut warnings = Vec::new();
            let mut keys = 0usize;
            for (idx, line) in code.lines().enumerate() {
                let t = line.trim();
                if t.is_empty() || t.starts_with('#') {
                    continue;
                }
                if (lang == "yaml" || lang == "yml") && line.starts_with('\t') {
                    warnings.push(format!("Zeile {}: Tab-Einrückung in YAML unzulässig", idx + 1));
                }
                if t.contains(':') || t.contains('=') {
                    keys += 1;
                }
            }
            SimResult {
                stage: SimStage::Structural,
                language: lang.to_string(),
                runner_label: format!("Konfig-Validator ({})", lang.to_ascii_uppercase()),
                exit_code: Some(if warnings.is_empty() { 0 } else { 1 }),
                duration_ms: t0.elapsed().as_millis() as u64,
                stdout: format!("✓ {} Schlüssel/Einträge in {} Zeilen geprüft.", keys, lines),
                stderr: warnings.join("\n"),
                install_hint: None,
                ai_prompt: None,
            }
        }
        _ => {
            let headings = code.lines().filter(|l| l.trim_start().starts_with('#')).count();
            let code_fences = code.lines().filter(|l| l.trim_start().starts_with("```")).count() / 2;
            SimResult {
                stage: SimStage::Structural,
                language: lang.to_string(),
                runner_label: "Dokument-Struktur-Check".into(),
                exit_code: Some(0),
                duration_ms: t0.elapsed().as_millis() as u64,
                stdout: format!(
                    "✓ Markdown/Dokument analysiert: {} Zeilen, {} Überschriften, {} Code-Blöcke.",
                    lines, headings, code_fences
                ),
                stderr: String::new(),
                install_hint: None,
                ai_prompt: None,
            }
        }
    }
}
