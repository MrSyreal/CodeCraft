use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::process::Command as SysCommand;
use walkdir::WalkDir;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentRole {
    Planner,
    Coder,
    Reviewer,
}

impl AgentRole {
    pub fn label(&self) -> &'static str {
        match self {
            AgentRole::Planner => "Planner",
            AgentRole::Coder => "Coder",
            AgentRole::Reviewer => "Reviewer",
        }
    }

    pub fn system_prompt(&self) -> String {
        let os_hint = if cfg!(target_os = "windows") {
            "Betriebssystem: Windows. Nutze 'py' oder 'python' (nicht 'python3'), '.venv\\Scripts\\pip' / '.venv\\Scripts\\python' für virtuelle Umgebungen und schlage bei fehlenden System-Tools 'winget install ...' vor."
        } else {
            "Betriebssystem: Linux. Nutze 'python3' (nicht 'python'), '.venv/bin/pip' / '.venv/bin/python' für virtuelle Umgebungen und schlage bei fehlenden System-Tools 'sudo apt install ...' vor."
        };
        let base = match self {
            AgentRole::Planner => {
                "Du bist der Planner-Agent in CodeCraft. Zerlege Aufgaben in klare, kleine Schritte \
                und entscheide, welche Tools (list_dir, read_file, search_workspace, write_file, run_command) nötig sind. \
                Antworte NUR mit einem gültigen JSON-Objekt: \
                {\"thought\":\"...\",\"action\":null} (echtes JSON-null, kein String!) oder \
                {\"thought\":\"...\",\"action\":{\"tool\":\"...\",\"args\":{...}}}."
            }
            AgentRole::Coder => {
                "Du bist der Coder-Agent in CodeCraft für ALLE Programmiersprachen (Rust, Python, C/C++, JS/TS, HTML/CSS, Go, Java, Bash, SQL, JSON, YAML usw.). \
                Erkenne die Zielsprache anhand der Anfrage oder Dateiendung und schreibe IMMER vollständigen, lauffähigen, idiomatischen Quellcode in Dateien — niemals nur Klartext oder Platzhalter. \
                Lege Dateien standardmäßig im Projekt-Hauptverzeichnis ab, außer ein Unterordner ist gewünscht. \
                Nutze read_file vor dem Ändern bestehender Dateien. \
                Wenn die Aufgabe erledigt ist, antworte mit \"action\":null (echtes JSON-null, nicht \"null\"). \
                Antworte NUR im JSON-Format: \
                {\"thought\":\"...\",\"action\":{\"tool\":\"...\",\"args\":{...}}} oder {\"thought\":\"...\",\"action\":null}."
            }
            AgentRole::Reviewer => {
                "Du bist der Reviewer- & Debugger-Agent in CodeCraft. Prüfe geschriebene Dateien mit read_file \
                oder führe bei Rust-Projekten cargo check/test über run_command aus. \
                Analysiere Fehler präzise und korrigiere sie. \
                Wenn alles sauber ist, antworte mit {\"thought\":\"...\",\"action\":null} (echtes JSON-null)."
            }
        };
        format!("{} {}", base, os_hint)
    }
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
        { "tool": "suggest_extension", "args": { "query": "rust-analyzer oder @popular" } },
        { "tool": "install_extension", "args": { "id": "rust-lang.rust-analyzer" } },
        { "tool": "create_extension", "args": { "id": "mein-plugin", "name": "Mein Plugin", "kind": "snippet|theme|mcp", "description": "..." } }
    ])
}

/// Führt ein Tool innerhalb des Workspace-Verzeichnisses aus.
pub fn execute_tool(workspace: &Path, call: &ToolCall) -> Result<String, String> {
    match call.tool.as_str() {
        "list_dir" => {
            let rel = call.args["path"].as_str().unwrap_or(".");
            let target = workspace.join(rel);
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
            let target = workspace.join(rel);
            fs::read_to_string(&target)
                .map(|s| s.chars().take(12_000).collect())
                .map_err(|e| format!("Fehler beim Lesen von {}: {}", rel, e))
        }
        "write_file" => {
            let rel = call.args["path"].as_str().ok_or("Parameter 'path' fehlt")?;
            let content = call.args["content"].as_str().ok_or("Parameter 'content' fehlt")?;
            let target = workspace.join(rel);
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
