use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command as SysCommand;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentRole {
    Planner,
    Coder,
    Reviewer,
    Debugger,
    Tester,
    Architect,
    Docs,
}

impl AgentRole {
    pub fn all() -> &'static [AgentRole] {
        &[
            AgentRole::Planner,
            AgentRole::Coder,
            AgentRole::Reviewer,
            AgentRole::Debugger,
            AgentRole::Tester,
            AgentRole::Architect,
            AgentRole::Docs,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            AgentRole::Planner => "Planner",
            AgentRole::Coder => "Coder",
            AgentRole::Reviewer => "Reviewer",
            AgentRole::Debugger => "Debugger",
            AgentRole::Tester => "Tester",
            AgentRole::Architect => "Architect",
            AgentRole::Docs => "Docs",
        }
    }

    pub fn short_desc(&self) -> &'static str {
        match self {
            AgentRole::Planner => "Aufgaben in Schritte & Dateien zerlegen",
            AgentRole::Coder => "Vollständigen Code schreiben & ändern",
            AgentRole::Reviewer => "Code-Qualität, Edge-Cases & Stil prüfen",
            AgentRole::Debugger => "Compiler-, Laufzeit- & LSP-Fehler analysieren",
            AgentRole::Tester => "Unit-/Integrations-Tests & Grenzfälle bauen",
            AgentRole::Architect => "Modulstruktur, Performance & Public/Privat",
            AgentRole::Docs => "Erklärungen, Kommentare & Doku schreiben",
        }
    }

    fn role_instruction(&self) -> &'static str {
        match self {
            AgentRole::Planner => {
                "Planner: Zerlege Aufgaben in klare, kleine Schritte und nenne konkrete Dateien, Prioritäten und Maßnahmen."
            }
            AgentRole::Coder => {
                "Coder: Schreibe vollständigen, lauffähigen, idiomatischen Code für die Zielsprache. Lies bestehende Dateien vor Änderungen mit read_file, wenn du direkt im Projekt editierst."
            }
            AgentRole::Reviewer => {
                "Reviewer: Prüfe Code kritisch auf Bugs, Sicherheitslücken, Edge-Cases, Borrow-Checker-/Typprobleme und Lesbarkeit."
            }
            AgentRole::Debugger => {
                "Debugger: Analysiere Fehlermeldungen, Stacktraces und LSP-Diagnosen systematisch bis zur Grundursache und liefere den minimalen, sicheren Fix."
            }
            AgentRole::Tester => {
                "Tester: Entwirf aussagekräftige Unit-, Integrations- und Regressionstests inklusive Randfällen und Verifikationsschritten."
            }
            AgentRole::Architect => {
                "Architect: Bewerte Modulstruktur, Schnittstellen, Performance, egui-Layout und die saubere Trennung zwischen Endnutzer-Build und privatem maintainer-qa."
            }
            AgentRole::Docs => {
                "Docs: Erkläre komplexe Zusammenhänge klar und verständlich auf Deutsch und ergänze präzise Doc-Kommentare oder kurze Nutzungsbeispiele."
            }
        }
    }

    #[allow(dead_code)]
    pub fn system_prompt(&self) -> String {
        combined_system_prompt(&[*self])
    }
}

pub fn combined_label(roles: &[AgentRole]) -> String {
    if roles.is_empty() {
        return AgentRole::Coder.label().to_string();
    }
    roles.iter().map(|r| r.label()).collect::<Vec<_>>().join(" + ")
}

pub fn combined_system_prompt(roles: &[AgentRole]) -> String {
    let active: Vec<AgentRole> = if roles.is_empty() {
        vec![AgentRole::Coder]
    } else {
        roles.to_vec()
    };
    let os_hint = if cfg!(target_os = "windows") {
        "Betriebssystem: Windows. Nutze 'py' oder 'python' (nicht 'python3'), '.venv\\Scripts\\pip' / '.venv\\Scripts\\python' für virtuelle Umgebungen und schlage bei fehlenden System-Tools 'winget install ...' vor."
    } else {
        "Betriebssystem: Linux. Nutze 'python3' (nicht 'python'), '.venv/bin/pip' / '.venv/bin/python' für virtuelle Umgebungen und schlage bei fehlenden System-Tools 'sudo apt install ...' vor."
    };
    let tool_rules = "WICHTIGE FORMATREGEL:         (1) Bei Fragen, Erklärungen, Code-Reviews, Architektur-Tipps oder QA-/Layout-Audits antworte DIREKT in klarem Markdown/Klartext auf Deutsch — OHNE JSON und OHNE Tool-Aufruf.         (2) Nur wenn du wirklich eine Datei lesen/schreiben, im Workspace suchen oder einen Befehl ausführen musst, antworte ausschließlich mit einem rohen JSON-Objekt (ohne ```json-Codeblock):         {\"thought\":\"...\",\"action\":{\"tool\":\"...\",\"args\":{...}}}.         (3) Rufe NIEMALS suggest_extension, install_extension oder create_extension auf, außer der Nutzer fragt ausdrücklich nach Extensions/Plugins. Kopiere niemals Beispiel-Argumente aus der Tool-Liste.";

    let role_lines = active
        .iter()
        .map(|r| format!("- {}", r.role_instruction()))
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "Du arbeitest in CodeCraft in folgender Rolle / Rollenkombination ({}):\n{}\n{} {}",
        combined_label(&active),
        role_lines,
        tool_rules,
        os_hint
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub tool: String,
    pub args: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentStep {
    pub thought: String,
    pub action: Option<ToolCall>,
}

/// Liefert eine kurze Übersicht über die verfügbaren Werkzeuge für den System-Prompt.
pub fn tool_schema_prompt() -> Value {
    json!([
        { "tool": "list_dir", "args": { "path": "relative/or/dot" } },
        { "tool": "read_file", "args": { "path": "src/main.rs" } },
        { "tool": "write_file", "args": { "path": "src/foo.rs", "content": "..." } },
        { "tool": "search_workspace", "args": { "query": "suchbegriff" } },
        { "tool": "run_command", "args": { "cmd": "cargo check" } },
        { "tool": "suggest_extension", "args": { "query": "<nur auf explizite Extension-Anfrage>" } },
        { "tool": "install_extension", "args": { "id": "rust-lang.rust-analyzer" } },
        { "tool": "create_extension", "args": { "id": "mein-plugin", "name": "Mein Plugin", "kind": "snippet|theme|mcp", "description": "..." } }
    ])
}

/// Löst einen relativen Pfad sicher innerhalb des Workspaces auf und blockiert Path-Traversal.
fn resolve_workspace_path(workspace: &Path, rel: &str) -> Result<std::path::PathBuf, String> {
    use std::path::Component;
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        let ws_canon = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
        if rel_path.starts_with(&ws_canon) || rel_path.starts_with(workspace) {
            return Ok(rel_path.to_path_buf());
        }
        return Err(format!("Zugriff außerhalb des Workspaces blockiert: {}", rel));
    }
    let mut normalized = std::path::PathBuf::new();
    for comp in rel_path.components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(part) => normalized.push(part),
            Component::ParentDir => {
                if !normalized.pop() {
                    return Err(format!("Path-Traversal außerhalb des Workspaces blockiert: {}", rel));
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!("Ungültiger Pfad außerhalb des Workspaces: {}", rel));
            }
        }
    }
    Ok(workspace.join(normalized))
}

/// Führt ein Tool innerhalb des Workspace-Verzeichnisses aus.
pub fn execute_tool(workspace: &Path, call: &ToolCall) -> Result<String, String> {
    match call.tool.as_str() {
        "list_dir" => {
            let rel = call.args["path"].as_str().unwrap_or(".");
            let target = resolve_workspace_path(workspace, rel)?;
            let mut out = Vec::new();
            for entry in WalkDir::new(&target).max_depth(2).into_iter().filter_map(|e| e.ok()) {
                if let Ok(p) = entry.path().strip_prefix(workspace) {
                    if !p.as_os_str().is_empty() {
                        out.push(p.to_string_lossy().to_string());
                    }
                }
            }
            Ok(out.join("\n"))
        }
        "read_file" => {
            let rel = call.args["path"].as_str().ok_or("Parameter 'path' fehlt")?;
            let target = resolve_workspace_path(workspace, rel)?;
            fs::read_to_string(&target)
                .map(|s| s.chars().take(12_000).collect())
                .map_err(|e| format!("Fehler beim Lesen von {}: {}", rel, e))
        }
        "write_file" => {
            let rel = call.args["path"].as_str().ok_or("Parameter 'path' fehlt")?;
            let content = call.args["content"].as_str().ok_or("Parameter 'content' fehlt")?;
            let target = resolve_workspace_path(workspace, rel)?;
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            fs::write(&target, content)
                .map(|_| format!("Datei geschrieben: {} ({} Bytes)", rel, content.len()))
                .map_err(|e| format!("Fehler beim Schreiben von {}: {}", rel, e))
        }
        "search_workspace" => {
            let q = call.args["query"]
                .as_str()
                .ok_or("Parameter 'query' fehlt")?
                .to_lowercase();
            let mut hits = Vec::new();
            for entry in WalkDir::new(workspace).max_depth(4).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file() {
                    continue;
                }
                if let Ok(text) = fs::read_to_string(entry.path()) {
                    for (idx, line) in text.lines().enumerate() {
                        if line.to_lowercase().contains(&q) {
                            let rel = entry
                                .path()
                                .strip_prefix(workspace)
                                .unwrap_or(entry.path());
                            hits.push(format!("{}:{}: {}", rel.display(), idx + 1, line.trim()));
                            if hits.len() >= 40 {
                                return Ok(hits.join("\n"));
                            }
                        }
                    }
                }
            }
            Ok(if hits.is_empty() {
                "Keine Treffer.".into()
            } else {
                hits.join("\n")
            })
        }
        "run_command" => {
            let cmd = call.args["cmd"].as_str().ok_or("Parameter 'cmd' fehlt")?;
            let output = SysCommand::new("sh")
                .arg("-c")
                .arg(cmd)
                .current_dir(workspace)
                .output()
                .map_err(|e| format!("Befehl fehlgeschlagen: {}", e))?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            Ok(format!(
                "Exit: {}\nSTDOUT:\n{}\nSTDERR:\n{}",
                output.status,
                stdout.chars().take(6_000).collect::<String>(),
                stderr.chars().take(6_000).collect::<String>()
            ))
        }
        other => Err(format!("Unbekanntes Tool: {}", other)),
    }
}
