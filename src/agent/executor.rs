use std::fs;
use std::path::Path;
use walkdir::WalkDir;
use super::edit::{apply_unique_edit, resolve_workspace_path};
use super::ToolCall;

fn is_ignored_workspace_entry(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return false;
    }
    let name = entry.file_name().to_string_lossy();
    matches!(
        name.as_ref(),
        "target" | ".git" | "node_modules" | ".venv" | "venv" | "dist" | "build" | "__pycache__"
    )
}

/// Führt ein Tool innerhalb des Workspace-Verzeichnisses aus.
pub fn execute_tool(workspace: &Path, call: &ToolCall) -> Result<String, String> {
    execute_tool_with_options(workspace, call, true)
}

pub fn execute_tool_with_options(workspace: &Path, call: &ToolCall, shell_safety_filter: bool) -> Result<String, String> {
    let perm = if shell_safety_filter {
        crate::events::agent_caps::AgentPermission::ExecWithConfirm
    } else {
        crate::events::agent_caps::AgentPermission::DestructiveConfirm
    };
    crate::events::agent_caps::check_tool_call_policy(&call.tool, perm, true)?;
    match call.tool.as_str() {
        "workspace_qa" => {
            let opts = crate::diagnostics::workspace_qa::WorkspaceQaOptions::from_live_settings();
            let rep = crate::diagnostics::workspace_qa::run_workspace_qa(workspace, &opts);
            Ok(crate::diagnostics::workspace_qa::format_markdown_report(&rep))
        }
        "list_dir" => {
            let rel = call.args["path"].as_str().unwrap_or(".");
            let target = resolve_workspace_path(workspace, rel)?;
            let mut out = Vec::new();
            for entry in WalkDir::new(&target)
                .max_depth(2)
                .into_iter()
                .filter_entry(|e| !is_ignored_workspace_entry(e))
                .filter_map(|e| e.ok())
            {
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
            let raw = fs::read_to_string(&target)
                .map_err(|e| format!("Fehler beim Lesen von {}: {}", rel, e))?;
            let all_lines: Vec<&str> = raw.lines().collect();
            let total_lines = all_lines.len();
            let start = call.args["start_line"]
                .as_u64()
                .map(|n| (n as usize).max(1))
                .unwrap_or(1);
            let end = call.args["end_line"]
                .as_u64()
                .map(|n| (n as usize).min(total_lines))
                .unwrap_or(total_lines);
            let slice = if start <= end && start <= total_lines {
                all_lines[start - 1..end].join("\n")
            } else {
                String::new()
            };
            let import_header = if start > 1 {
                let imports: Vec<String> = all_lines
                    .iter()
                    .take(25.min(start - 1))
                    .enumerate()
                    .filter(|(_, l)| {
                        let t = l.trim_start();
                        t.starts_with("use ") || t.starts_with("pub use ") || t.starts_with("mod ")
                    })
                    .take(12)
                    .map(|(i, l)| format!("{}: {}", i + 1, l))
                    .collect();
                if imports.is_empty() {
                    String::new()
                } else {
                    format!("[Datei-Imports]\n{}\n\n", imports.join("\n"))
                }
            } else {
                String::new()
            };
            let max_chars = 12_000usize;
            if slice.chars().count() > max_chars {
                let truncated: String = slice.chars().take(max_chars).collect();
                let shown_lines = truncated.lines().count();
                Ok(format!(
                    "{}{}\n\n[HINWEIS: Ausgabe gekürzt bei Zeichen {} (ca. Zeilen {}..{} von {}). Nutze read_file mit start_line/end_line für weitere Abschnitte und ändere bestehende Dateien IMMER gezielt mit edit_file statt write_file.]",
                    import_header,
                    truncated,
                    max_chars,
                    start,
                    (start + shown_lines).saturating_sub(1).min(total_lines),
                    total_lines
                ))
            } else if start > 1 || end < total_lines {
                Ok(format!(
                    "{}[Zeilen {}..{} von {}]\n{}",
                    import_header, start, end, total_lines, slice
                ))
            } else {
                Ok(slice)
            }
        }
        "edit_file" => {
            let rel = call.args["path"].as_str().ok_or("Parameter 'path' fehlt")?;
            let old_text = call.args["old_text"].as_str().ok_or("Parameter 'old_text' fehlt")?;
            let new_text = call.args["new_text"].as_str().ok_or("Parameter 'new_text' fehlt")?;
            if old_text.is_empty() {
                return Err("Parameter 'old_text' darf nicht leer sein.".into());
            }
            let target = resolve_workspace_path(workspace, rel)?;
            let orig = fs::read_to_string(&target)
                .map_err(|e| format!("Fehler beim Lesen von {}: {}", rel, e))?;
            let (updated, fuzzy_ws) = apply_unique_edit(&orig, old_text, new_text, rel)?;
            let note = if fuzzy_ws { " [Whitespace-Fallback]" } else { "" };
            fs::write(&target, &updated)
                .map(|_| format!("Datei gezielt bearbeitet{}: {} ({} Bytes)", note, rel, updated.len()))
                .map_err(|e| format!("Fehler beim Schreiben von {}: {}", rel, e))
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
            for entry in WalkDir::new(workspace)
                .max_depth(6)
                .into_iter()
                .filter_entry(|e| !is_ignored_workspace_entry(e))
                .filter_map(|e| e.ok())
            {
                if !entry.file_type().is_file() {
                    continue;
                }
                let rel = entry
                    .path()
                    .strip_prefix(workspace)
                    .unwrap_or(entry.path());
                let rel_str = rel.to_string_lossy();
                if rel_str.to_lowercase().contains(&q) {
                    hits.push(format!("{} (Dateipfad-Treffer)", rel_str));
                    if hits.len() >= 40 {
                        return Ok(hits.join("\n"));
                    }
                }
                if let Ok(text) = fs::read_to_string(entry.path()) {
                    for (idx, line) in text.lines().enumerate() {
                        if line.to_lowercase().contains(&q) {
                            let snippet: String = line.trim().chars().take(200).collect();
                            hits.push(format!("{}:{}: {}", rel_str, idx + 1, snippet));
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
            if shell_safety_filter {
                validate_shell_command(cmd)?;
            }
            let sb = crate::sandbox::run_shell_command(workspace, cmd, false)?;
            let stdout = String::from_utf8_lossy(&sb.output.stdout);
            let stderr = String::from_utf8_lossy(&sb.output.stderr);
            Ok(format!(
                "Sandbox: {} | Exit: {}\nSTDOUT:\n{}\nSTDERR:\n{}",
                sb.backend.label(),
                sb.output.status,
                stdout.chars().take(6_000).collect::<String>(),
                stderr.chars().take(6_000).collect::<String>()
            ))
        }
        other => Err(format!("Unbekanntes Tool: {}", other)),
    }
}


/// Blockiert offensichtlich destruktive Shell-Befehle vor der Ausführung via `run_command`.
pub fn validate_shell_command(cmd: &str) -> Result<(), String> {
    let lower = cmd.trim().to_lowercase();
    if lower.is_empty() {
        return Err("Leerer Shell-Befehl ist nicht erlaubt.".into());
    }
    let blocked = [
        ("rm -rf /", "rekursives Löschen ab Root"),
        ("rm -fr /", "rekursives Löschen ab Root"),
        ("rm -rf ~", "rekursives Löschen des Home-Verzeichnisses"),
        ("rm -rf $home", "rekursives Löschen des Home-Verzeichnisses"),
        ("sudo ", "privilegierte sudo-Ausführung"),
        ("mkfs", "Dateisystem-Formatierung"),
        ("dd if=", "direkter Blockgeräte-Zugriff (dd)"),
        (":(){", "Fork-Bomb-Muster"),
        ("git push --force", "erzwungener Git-Push"),
        ("git push -f", "erzwungener Git-Push"),
        ("chmod -r 777 /", "unsichere Root-Berechtigungen"),
    ];
    for (pat, reason) in blocked {
        if lower.contains(pat) {
            return Err(format!(
                "Sicherheits-Blockade in run_command ({}): Befehl '{}' wurde abgelehnt.",
                reason,
                cmd.trim()
            ));
        }
    }
    if (lower.contains("curl ") || lower.contains("wget "))
        && (lower.contains("| sh")
            || lower.contains("| bash")
            || lower.contains("|sh")
            || lower.contains("|bash"))
    {
        return Err(
            "Sicherheits-Blockade in run_command (Pipe-to-Shell): Remote-Skript-Ausführung abgelehnt."
                .into(),
        );
    }
    Ok(())
}

