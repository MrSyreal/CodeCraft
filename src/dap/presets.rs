use serde_json::{json, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DapAdapterPreset {
    pub id: &'static str,
    pub binary: &'static str,
    pub args: &'static [&'static str],
}

pub fn preset_for_extension(ext: &str) -> Option<DapAdapterPreset> {
    match ext.to_ascii_lowercase().as_str() {
        "rs" | "c" | "cpp" | "cc" | "h" | "hpp" => Some(DapAdapterPreset {
            id: "codelldb",
            binary: "codelldb",
            args: &[],
        }),
        "py" => Some(DapAdapterPreset {
            id: "debugpy",
            binary: "python3",
            args: &["-m", "debugpy.adapter"],
        }),
        "go" => Some(DapAdapterPreset {
            id: "delve",
            binary: "dlv",
            args: &["dap"],
        }),
        _ => None,
    }
}

/// Baut einen DAP-`SourceBreakpoint`-Eintrag inkl. optionaler Bedingung (`condition`)
/// und Treffer-Bedingung (`hitCondition`).
pub fn build_breakpoint_payload(
    line: usize,
    condition: Option<&str>,
    hit_condition: Option<&str>,
) -> Value {
    let mut obj = json!({ "line": line });
    if let Some(cond) = condition.map(str::trim).filter(|s| !s.is_empty()) {
        obj["condition"] = json!(cond);
    }
    if let Some(hit) = hit_condition.map(str::trim).filter(|s| !s.is_empty()) {
        obj["hitCondition"] = json!(hit);
    }
    obj
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_language_presets() {
        assert_eq!(preset_for_extension("rs").unwrap().id, "codelldb");
        assert_eq!(preset_for_extension("py").unwrap().binary, "python3");
        assert_eq!(preset_for_extension("go").unwrap().binary, "dlv");
        assert!(preset_for_extension("txt").is_none());
    }

    #[test]
    fn builds_plain_and_conditional_breakpoints() {
        let plain = build_breakpoint_payload(42, None, None);
        assert_eq!(plain, json!({ "line": 42 }));

        let cond = build_breakpoint_payload(15, Some("i > 10"), Some("== 3"));
        assert_eq!(
            cond,
            json!({ "line": 15, "condition": "i > 10", "hitCondition": "== 3" })
        );
    }
}
