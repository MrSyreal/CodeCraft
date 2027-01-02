use std::path::Path;



use super::*;

/// Rendert das In-App QA-, Parity- & KI-Audit-Fenster (Shortcut: Strg+Alt+T oder Button '🧪 QA').
#[derive(Debug, Clone)]
pub struct QaFileEntry {
    pub rel_path: String,
    pub area_label: &'static str,
    pub lines: usize,
    pub approx_tokens: usize,
    pub findings: Vec<String>,
    pub has_leak_hint: bool,
}

pub(super) struct QaFilePickerState {
    pub(super) root: std::path::PathBuf,
    pub(super) files: Vec<QaFileEntry>,
    pub(super) selected: std::collections::BTreeSet<String>,
    pub(super) filter: String,
    pub(super) include_content: bool,
    pub(super) initialized: bool,
}

impl Default for QaFilePickerState {
    fn default() -> Self {
        Self {
            root: std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            files: Vec::new(),
            selected: std::collections::BTreeSet::new(),
            filter: String::new(),
            include_content: true,
            initialized: false,
        }
    }
}

static QA_PICKER: std::sync::OnceLock<std::sync::Mutex<QaFilePickerState>> =
    std::sync::OnceLock::new();

pub(super) fn qa_picker() -> &'static std::sync::Mutex<QaFilePickerState> {
    QA_PICKER.get_or_init(|| std::sync::Mutex::new(QaFilePickerState::default()))
}

pub fn area_for_path(rel: &str) -> &'static str {
    match rel {
        "src/ui/settings.rs" => "Einstellungen",
        "src/agent.rs" => "Agent-Rollen / Tools / Prompts",
        "src/controller/agent.rs" => "Controller / KI-Routing & Pipeline",
        "src/controller/terminal.rs" => "Controller / Terminal & Debug",
        "src/controller/workspace.rs" => "Controller / Workspace & Dateien",
        "src/controller/extensions.rs" => "Controller / Erweiterungen",
        "src/controller/editor_ops.rs" => "Controller / Editor-Aktionen",
        "src/controller/navigation.rs" => "Controller / Navigation",
        "src/controller/commands.rs" => "Controller / Befehle & Shortcuts",
        "src/controller/help.rs" => "Controller / Hilfe & DevTools",
        "src/model.rs" => "App-Zustand & Structs",
        "src/llm.rs" => "LLM-Client & Profile",
        "src/lsp.rs" => "LSP-Client",
        "src/diff.rs" => "Diff-Ansicht",
        "src/main.rs" | "src/app.rs" => "Start & Fenster-Rahmen",
        "src/editor_actions" => "Editor-Aktionen / Error-Lens",
        "src/workspace_tools.rs" => "Workspace-Tools",
        _ if rel.starts_with("src/ui/sidebar/") => "Sidebar / Explorer & Panels",
        _ if rel.starts_with("src/ui/chat/") => "Chat / Composer / QA-Dropdown",
        _ if rel.starts_with("src/ui/dialogs/") => "Dialoge / Provider",
        _ if rel.starts_with("src/ui/status_bar/") => "Statusleiste",
        _ if rel.starts_with("src/ui/editor/") => "Editor-Ansicht",
        _ if rel.starts_with("src/ui/bottom_panel/") => "Bottom-Panel / Terminal",
        _ if rel.starts_with("src/completions/") => "Autovervollständigung / Sprachen",
        _ if rel.starts_with("src/terminal/") => "PTY-Terminal",
        _ if rel.starts_with("src/ui/menus/") => "Menüleiste",
        _ if rel.starts_with("src/controller/") => "Controller",
        _ if rel.starts_with("src/self_test/") => "Self-Test & QA-Audit",
        _ if rel.starts_with("src/ui/") => "UI-Komponente",
        _ => "Core / Sonstiges",
    }
}

fn count_potential_qa_leaks(rel: &str, content: &str) -> usize {
    if rel.starts_with("src/self_test/") {
        return 0;
    }
    let lines: Vec<&str> = content.lines().collect();
    let needles = [
        "maintainer-qa",
        "self_test",
        "open_self_test",
        "AiAuditFocus",
        "PublicReadiness",
        "trigger_ai_audit",
    ];
    let mut in_strip = false;
    let mut hits = 0usize;
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.contains("BEGIN PUBLIC-STRIP") {
            in_strip = true;
            continue;
        }
        if trimmed.contains("END PUBLIC-STRIP") {
            in_strip = false;
            continue;
        }
        if in_strip || trimmed.starts_with("//") {
            continue;
        }
        if trimmed.contains("cfg(feature = \"maintainer-qa\")")
            || trimmed.contains("cfg(not(feature = \"maintainer-qa\"))")
        {
            continue;
        }
        if !needles.iter().any(|n| line.contains(n)) {
            continue;
        }
        let prev_start = i.saturating_sub(3);
        let guarded = lines[prev_start..i].iter().any(|prev| {
            prev.contains("cfg(feature = \"maintainer-qa\")")
                || prev.contains("cfg(not(feature = \"maintainer-qa\"))")
        });
        if !guarded {
            hits += 1;
        }
    }
    hits
}

pub fn scan_qa_files(root: &Path) -> Vec<QaFileEntry> {
    let mut out = Vec::new();
    let src_dir = root.join("src");
    if !src_dir.is_dir() {
        return out;
    }
    for entry in walkdir::WalkDir::new(&src_dir)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("rs"))
    {
        let Ok(rel) = entry.path().strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let Ok(content) = std::fs::read_to_string(entry.path()) else {
            continue;
        };

        let lines = content.lines().count();
        let approx_tokens = content.len() / 4;
        let mut findings = Vec::new();

        let is_test_file = rel_str.ends_with("_tests.rs") || rel_str.ends_with("_test.rs");
        let prod_content = if is_test_file {
            ""
        } else {
            content.split("#[cfg(test)]").next().unwrap_or(&content)
        };
        let unwraps = prod_content.matches(".unwrap()").count();
        if unwraps > 0 {
            findings.push(format!("{unwraps}× .unwrap()"));
        }
        let todos = content.matches("TODO").count() + content.matches("FIXME").count();
        if todos > 0 {
            findings.push(format!("{todos}× TODO/FIXME"));
        }
        if lines > 600 {
            findings.push(format!("groß ({lines} Z.)"));
        }
        let leak_hits = count_potential_qa_leaks(&rel_str, &content);
        if leak_hits > 0 {
            findings.push(format!("{leak_hits}× ggf. ungeschützt (QA)"));
        }

        out.push(QaFileEntry {
            area_label: area_for_path(&rel_str),
            rel_path: rel_str,
            lines,
            approx_tokens,
            findings,
            has_leak_hint: leak_hits > 0,
        });
    }
    out.sort_by(|a, b| {
        b.has_leak_hint
            .cmp(&a.has_leak_hint)
            .then(b.findings.len().cmp(&a.findings.len()))
            .then(a.rel_path.cmp(&b.rel_path))
    });
    out
}

pub(super) fn focus_matches_file(focus: AiAuditFocus, entry: &QaFileEntry) -> bool {
    let rel = entry.rel_path.as_str();
    match focus {
        AiAuditFocus::Layout => {
            rel.starts_with("src/ui/sidebar/")
                || rel.starts_with("src/ui/menus/")
                || rel.starts_with("src/ui/status_bar/")
                || rel.starts_with("src/ui/chat/")
                || rel.starts_with("src/model/")
                || rel.starts_with("src/ui/editor/")
                || rel.starts_with("src/ui/bottom_panel/")
                || rel.starts_with("src/ui/chat/")
                || rel == "src/app.rs"
        }
        AiAuditFocus::SettingsAndGaps => {
            rel.starts_with("src/ui/settings/")
                || rel.starts_with("src/ui/dialogs/")
                || rel.starts_with("src/completions/")
                || rel.starts_with("src/ui/menus/")
                || rel.starts_with("src/model/")
        }
        AiAuditFocus::AgentChat => {
            rel.starts_with("src/ui/chat/")
                || rel.starts_with("src/controller/agent/")
                || matches!(rel, "src/agent.rs" | "src/llm.rs")
        }
        AiAuditFocus::Security => {
            rel.starts_with("src/controller/agent/")
                || matches!(rel, "src/agent.rs" | "src/llm.rs" | "src/diff.rs")
        }
        AiAuditFocus::Performance => {
            rel.starts_with("src/ui/")
                || rel.starts_with("src/editor/")
                || rel.starts_with("src/completions/")
                || rel == "src/app.rs"
        }
        AiAuditFocus::Refactoring => entry.lines >= 300 || !entry.findings.is_empty(),
        AiAuditFocus::EditorLsp => {
            rel.starts_with("src/editor/")
                || rel.starts_with("src/ui/editor/")
                || rel.starts_with("src/completions/")
                || matches!(rel, "src/lsp.rs" | "src/editor_actions.rs" | "src/dap.rs")
        }
        AiAuditFocus::UxI18n => {
            rel.starts_with("src/ui/menus/")
                || rel.starts_with("src/ui/settings/")
                || rel.starts_with("src/ui/status_bar/")
                || matches!(rel, "src/i18n.rs" | "src/commands.rs" | "src/ui/theme.rs")
        }
        AiAuditFocus::GitDiffSync => {
            false
                || matches!(rel, "src/git.rs" | "src/diff.rs" | "src/ui/sidebar/git.rs")
        }
        AiAuditFocus::BuildTerminalDebug => {
            rel.starts_with("src/ui/bottom_panel/")
                || matches!(
                    rel,
                    "src/dap.rs" | "src/diagnostics.rs" | "src/terminal.rs" | "src/ui/sidebar/debug.rs"
                )
        }
        AiAuditFocus::TestCoverage => {
            rel.starts_with("src/self_test/") || rel.starts_with("src/controller/")
        }
        AiAuditFocus::ErrorStability => {
            entry.findings.iter().any(|f| f.contains("unwrap") || f.contains("groß"))
                || matches!(rel, "src/llm.rs" | "src/agent.rs" | "src/lsp.rs")
        }
        AiAuditFocus::PublicReadiness => {
            entry.has_leak_hint
                || rel.starts_with("src/controller/")
                || rel.starts_with("src/ui/status_bar/")
                || matches!(
                    rel,
                    "src/main.rs"
                        | "src/app.rs"
                        | "src/agent.rs"
                        | "src/ui/settings.rs"
                )
        }
        AiAuditFocus::Full => !entry.findings.is_empty() && !rel.starts_with("src/self_test/"),
    }
}

fn truncate_utf8(s: &str, max_chars: usize) -> (&str, bool) {
    match s.char_indices().nth(max_chars) {
        Some((byte_idx, _)) => (&s[..byte_idx], true),
        None => (s, false),
    }
}

pub fn build_selected_files_prompt_section() -> String {
    let (root, files, selected, include_content) = {
        let Ok(st) = qa_picker().lock() else {
            return String::new();
        };
        if !st.initialized || st.selected.is_empty() {
            return String::new();
        }
        (
            st.root.clone(),
            st.files.clone(),
            st.selected.clone(),
            st.include_content,
        )
    };

    const MAX_CHARS_PER_FILE: usize = 12_000;
    const MAX_TOTAL_CHARS: usize = 28_000;

    let mut out = String::from("\n\n=== AUSGEWÄHLTE QUELLDATEIEN FÜR DIESES AUDIT ===\n");
    out.push_str(&format!("Basisverzeichnis: {}\n", root.display()));
    let mut total_chars = 0usize;

    for entry in files.iter().filter(|e| selected.contains(&e.rel_path)) {
        let notes = if entry.findings.is_empty() {
            "keine Auffälligkeiten".to_string()
        } else {
            entry.findings.join(", ")
        };
        out.push_str(&format!(
            "\n--- {} [{}] ({} Zeilen | {}) ---\n",
            entry.rel_path, entry.area_label, entry.lines, notes
        ));

        if !include_content {
            continue;
        }
        if total_chars >= MAX_TOTAL_CHARS {
            out.push_str("[Inhalt ausgelassen: Gesamtbudget erreicht — nutze read_file bei Bedarf.]\n");
            continue;
        }
        let Ok(raw) = std::fs::read_to_string(root.join(&entry.rel_path)) else {
            out.push_str("[Datei konnte nicht gelesen werden.]\n");
            continue;
        };
        let remaining = (MAX_TOTAL_CHARS - total_chars).min(MAX_CHARS_PER_FILE);
        let (slice, cut) = truncate_utf8(&raw, remaining);
        total_chars += slice.chars().count();
        out.push_str("```rust\n");
        for (idx, line) in slice.lines().enumerate() {
            out.push_str(&format!("{:>4} | {}\n", idx + 1, line));
        }
        if cut {
            out.push_str("... [gekürzt — Rest bei Bedarf mit read_file prüfen]\n");
        }
        out.push_str("```\n");
    }
    out
}


pub fn build_focus_files_overview(focus: AiAuditFocus) -> String {
    let Ok(st) = qa_picker().lock() else {
        return String::new();
    };
    if !st.selected.is_empty() || st.files.is_empty() {
        return String::new();
    }
    let mut matches: Vec<&QaFileEntry> = st
        .files
        .iter()
        .filter(|e| matches!(focus, AiAuditFocus::Full) || focus_matches_file(focus, e))
        .collect();
    matches.sort_by(|a, b| {
        b.findings
            .len()
            .cmp(&a.findings.len())
            .then_with(|| b.lines.cmp(&a.lines))
    });
    matches.truncate(18);
    if matches.is_empty() {
        return String::new();
    }
    let mut out = String::from(
        "\n\n### Echte relevante Dateien im Projekt (nutze ausschließlich diese oder per `list_dir`/`read_file` verifizierte Pfade):\n",
    );
    for e in matches {
        if e.findings.is_empty() {
            out.push_str(&format!("- `{}` [{}] ({} Z.)\n", e.rel_path, e.area_label, e.lines));
        } else {
            out.push_str(&format!(
                "- `{}` [{}] ({} Z.) — {}\n",
                e.rel_path,
                e.area_label,
                e.lines,
                e.findings.join(" · ")
            ));
        }
    }
    out
}
