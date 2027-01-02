use crate::agent::execute_tool;
use crate::controller::{
    create_extension_scaffold, install_openvsx_extension, refresh_explorer, search_openvsx,
    send_agent_message,
};
use crate::model::{ChatMessage, CodeCraftModel, SidebarMode};
use std::path::PathBuf;

fn file_was_read_in_session(m: &CodeCraftModel, rel: &str) -> bool {
    let norm = rel.trim_start_matches("./");
    let marker = format!("[Datei: {}]", norm);
    let active_marker = format!("[Aktive Datei: {}", norm);
    m.chat_history.iter().any(|msg| {
        msg.text.contains(&marker)
            || msg.text.contains(&active_marker)
            || (msg.role == "Tool-Ergebnis" && msg.text.contains(norm) && msg.text.starts_with("Tool-Ergebnis für read_file:"))
    })
}

fn changed_fn_signature_name(old_text: &str, new_text: &str) -> Option<String> {
    let extract = |text: &str| -> Vec<(String, String)> {
        text.lines()
            .filter_map(|line| {
                let t = line.trim();
                let pos = t.find("fn ")?;
                let after = &t[pos + 3..];
                let name: String = after
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if name.is_empty() || !after[name.len()..].trim_start().starts_with(['(', '<']) {
                    return None;
                }
                Some((name, t.to_string()))
            })
            .collect()
    };
    let old_fns = extract(old_text);
    let new_fns = extract(new_text);
    for (name, old_line) in old_fns {
        let same = new_fns.iter().any(|(n, nl)| n == &name && nl == &old_line);
        if !same {
            return Some(name);
        }
    }
    None
}

fn run_cargo_check_short(ws: &std::path::Path) -> Result<(), String> {
    let output = std::process::Command::new("cargo")
        .args(["check", "--message-format=short", "--quiet"])
        .current_dir(ws)
        .output()
        .map_err(|e| format!("cargo check konnte nicht gestartet werden: {}", e))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let snippet: Vec<&str> = stderr
        .lines()
        .filter(|l| !l.trim().is_empty())
        .take(25)
        .collect();
    Err(snippet.join("\n"))
}

fn recent_repair_failures(m: &CodeCraftModel) -> usize {
    m.chat_history
        .iter()
        .rev()
        .take(6)
        .filter(|msg| msg.text.contains("[AUTO-CHECK FEHLGESCHLAGEN"))
        .count()
}

fn write_ops_in_current_turn(m: &CodeCraftModel) -> usize {
    let mut count = 0;
    for msg in m.chat_history.iter().rev() {
        if msg.role == "Du" {
            break;
        }
        if msg.role == "Tool-Ergebnis"
            && (msg.text.starts_with("Tool-Ergebnis für write_file:")
                || msg.text.starts_with("Tool-Ergebnis für edit_file:"))
        {
            count += 1;
        }
    }
    count
}

pub fn run_pending_action(m: &mut CodeCraftModel, call: crate::agent::ToolCall) {
    let base_ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let is_isolated_tool = matches!(
        call.tool.as_str(),
        "write_file" | "edit_file" | "run_command" | "workspace_qa" | "patch_file" | "create_file" | "delete_file"
    );
    let ws = if is_isolated_tool && crate::ui::settings::live::qa_worktree_isolation() {
        let need_new = m
            .active_worktree
            .as_ref()
            .is_none_or(|s| s.original_workspace != base_ws || !s.sandbox_path.exists());
        if need_new {
            if let Ok(sess) = crate::sandbox::worktree::create_worktree_session(&base_ws, "agent") {
                m.status_message = format!(
                    "🛡 Worktree-Sandbox ({}): {}",
                    sess.backend.label(),
                    sess.sandbox_path.display()
                );
                m.active_worktree = Some(sess);
            }
        }
        m.active_worktree
            .as_ref()
            .map(|s| s.sandbox_path.clone())
            .unwrap_or_else(|| base_ws.clone())
    } else {
        base_ws.clone()
    };
    let gate_err = m.llm_profiles.get(m.active_llm_profile).and_then(|prof| {
        let caps = crate::llm::capabilities::classify_profile(prof);
        let gate = if crate::ui::settings::live::ai_capability_gates_live() {
            crate::llm::capabilities::check_tool_gate(&caps, &call.tool, write_ops_in_current_turn(m))
        } else {
            crate::llm::capabilities::GateDecision::Allow
        };
        match gate {
            crate::llm::capabilities::GateDecision::Allow => None,
            crate::llm::capabilities::GateDecision::BlockWriteLimit { max_writes } => Some(
                m.strings.tf(
                    "agent.cap.write_gate_blocked",
                    &[("tier", caps.tier.badge()), ("max", &max_writes.to_string())],
                ),
            ),
        }
    });
    let trust_err = (call.tool == "run_command" && !crate::sandbox::trust::is_workspace_trusted(&base_ws))
        .then(|| m.strings.get("sandbox.trust.blocked_run_command").to_string());
    let out = match call.tool.as_str() {
        _ if gate_err.is_some() => gate_err.unwrap_or_default(),
        _ if trust_err.is_some() => trust_err.unwrap_or_default(),
        "gui_tree_mutate" => super::ide_tools::handle_gui_tree_mutate(m, &call.args),
        "ide_action" => super::ide_tools::handle_ide_action(m, &ws, &call.args),
        "arch_audit" => super::code_assist::handle_arch_audit(&ws, &call.args),
        "git_inspect" => super::code_assist::handle_git_inspect(&ws, &call.args),
        "db_schema_read" => super::db_tools::handle_db_schema_read(m, &ws, &call.args),
        "db_query" => super::db_tools::handle_db_query(m, &ws, &call.args),
        "project_vars" => super::db_tools::handle_project_vars(m, &ws, &call.args),
        "write_file" => {
            let rel = call.args["path"].as_str().unwrap_or("");
            let content = call.args["content"].as_str().unwrap_or("");
            if rel.is_empty() {
                "FEHLER: Parameter 'path' fehlt.".to_string()
            } else {
                let target = ws.join(rel);
                let mut cs = crate::diff::ChangeSet::new(format!("Agent: {}", rel));
                cs.add_file_change(target.clone(), content.to_string(), None);
                let (_, added, removed) = cs.stats();
                match cs.apply_all() {
                    Ok(_) => {
                        for tab in &mut m.tabs {
                            if tab.path.as_deref() == Some(target.as_path()) {
                                tab.content = content.to_string();
                                tab.sync_rope();
                                tab.dirty = false;
                            }
                        }
                        m.last_agent_changeset = Some(cs);
                        refresh_explorer(m);
                        format!(
                            "Datei via ChangeSet geschrieben: {} (+{} / -{} Zeilen; Rollback verfügbar)",
                            rel, added, removed
                        )
                    }
                    Err(e) => format!("FEHLER beim Schreiben von {}: {}", rel, e),
                }
            }
        }
        "edit_file" => {
            let rel = call.args["path"].as_str().unwrap_or("");
            let old_text = call.args["old_text"].as_str().unwrap_or("");
            let new_text = call.args["new_text"].as_str().unwrap_or("");
            if rel.is_empty() || old_text.is_empty() {
                "FEHLER: Parameter 'path' und 'old_text' sind erforderlich.".to_string()
            } else if old_text.trim() == new_text.trim() {
                "FEHLER (No-Op): 'new_text' ist identisch mit 'old_text'. Brich mit \"action\": null ab, wenn keine echte Änderung nötig ist.".to_string()
            } else if (new_text.contains("// ...") && !old_text.contains("// ..."))
                || (new_text.contains("/* ... */") && !old_text.contains("/* ... */"))
                || (new_text.contains("todo!()") && !old_text.contains("todo!()"))
            {
                "FEHLER (Platzhalter-Guard): 'new_text' enthält unvollständige Platzhalter (`// ...`, `/* ... */` oder `todo!()`). Schreibe immer vollständigen, kompilierbaren Code.".to_string()
            } else if !file_was_read_in_session(m, rel) {
                format!(
                    "FEHLER (Read-Before-Edit): Du hast '{}' in dieser Sitzung noch nicht per read_file gelesen. Lies zuerst den relevanten Zeilenbereich per read_file, bevor du edit_file aufrufst.",
                    rel
                )
            } else if let Some(fn_name) = changed_fn_signature_name(old_text, new_text).filter(|name| {
                !m.chat_history.iter().any(|msg| {
                    msg.role == "Tool-Ergebnis"
                        && msg.text.starts_with("Tool-Ergebnis für search_workspace:")
                        && msg.text.contains(name.as_str())
                })
            }) {
                let search_call = crate::agent::ToolCall {
                    tool: "search_workspace".into(),
                    args: serde_json::json!({ "query": fn_name }),
                };
                let hits = execute_tool(&ws, &search_call).unwrap_or_default();
                format!(
                    "FEHLER (Signatur-Guard): Du änderst die Signatur von '{}', hast aber noch keine Aufrufer geprüft. Prüfe zuerst diese Fundstellen und passe ggf. alle Aufrufer mit an:\n{}",
                    fn_name, hits
                )
            } else {
                match crate::agent::resolve_workspace_path(&ws, rel) {
                    Err(e) => format!("FEHLER: {}", e),
                    Ok(target) => match std::fs::read_to_string(&target) {
                        Err(e) => format!("FEHLER beim Lesen von {}: {}", rel, e),
                        Ok(orig) => match crate::agent::apply_unique_edit(&orig, old_text, new_text, rel) {
                            Err(e) => format!("FEHLER: {}", e),
                            Ok((updated, fuzzy_ws)) => {
                                let mut cs =
                                    crate::diff::ChangeSet::new(format!("Agent edit: {}", rel));
                                cs.add_file_change(target.clone(), updated.clone(), None);
                                let (_, added, removed) = cs.stats();
                                match cs.apply_all() {
                                    Ok(_) => {
                                        for tab in &mut m.tabs {
                                            if tab.path.as_deref() == Some(target.as_path()) {
                                                tab.content = updated.clone();
                                                tab.sync_rope();
                                                tab.dirty = false;
                                            }
                                        }
                                        m.last_agent_changeset = Some(cs);
                                        refresh_explorer(m);
                                        let note = if fuzzy_ws { " [Whitespace-Fallback]" } else { "" };
                                        let mut summary = format!(
                                            "Datei via ChangeSet gezielt bearbeitet{}: {} (+{} / -{} Zeilen; Rollback verfügbar)",
                                            note, rel, added, removed
                                        );
                                        if rel.ends_with(".rs") && ws.join("Cargo.toml").exists() {
                                            match run_cargo_check_short(&ws) {
                                                Ok(()) => summary.push_str("\n[Auto-Check] cargo check OK."),
                                                Err(errs) => {
                                                    if recent_repair_failures(m) >= 2 {
                                                        rollback_last_agent_changeset(m);
                                                        summary.push_str(&format!(
                                                            "\n\n[AUTO-ROLLBACK] cargo check ist auch nach 2 Reparaturversuchen fehlgeschlagen. Änderung wurde zurückgerollt. Letzte Fehler:\n{}",
                                                            errs
                                                        ));
                                                    } else {
                                                        summary.push_str(&format!(
                                                            "\n\n[AUTO-CHECK FEHLGESCHLAGEN — BITTE DIREKT REPARIEREN]\n{}\nBehebe diese Compiler-Fehler jetzt gezielt mit edit_file (keine neuen Typen erfinden).",
                                                            errs
                                                        ));
                                                    }
                                                }
                                            }
                                        }
                                        summary
                                    }
                                    Err(e) => format!("FEHLER beim Schreiben von {}: {}", rel, e),
                                }
                            }
                        },
                    },
                }
            }
        }
        "suggest_extension" => {
            let query = call.args["query"]
                .as_str()
                .or_else(|| call.args["id"].as_str())
                .unwrap_or("@popular")
                .to_string();
            m.sidebar_mode = SidebarMode::Extensions;
            m.ext_search_query = query.clone();
            search_openvsx(m);
            format!("Erweiterungssuche geöffnet für: {}", query)
        }
        "install_extension" => {
            if let Some(id) = call.args["id"].as_str() {
                m.sidebar_mode = SidebarMode::Extensions;
                install_openvsx_extension(m, id);
                format!("Installation aus Open VSX gestartet: {}", id)
            } else {
                "FEHLER: Parameter 'id' (z. B. rust-lang.rust-analyzer) fehlt.".to_string()
            }
        }
        "create_extension" => {
            let id = call.args["id"].as_str().unwrap_or("agent-plugin");
            let name = call.args["name"].as_str().unwrap_or(id);
            let kind = call.args["kind"].as_str().unwrap_or("snippet");
            let desc = call.args["description"]
                .as_str()
                .unwrap_or("Vom CodeCraft-Agenten erstellt");
            match create_extension_scaffold(m, id, name, kind, desc) {
                Ok(dir) => {
                    m.sidebar_mode = SidebarMode::Extensions;
                    m.ext_search_query = "@installed".to_string();
                    format!("Erweiterung '{}' erstellt in {}", name, dir.display())
                }
                Err(e) => format!("FEHLER: {}", e),
            }
        }
        "fetch_docs" => {
            if !m.web_docs_enabled {
                "FEHLER: Web-Doku-Zugriff ('🌐 Docs') ist deaktiviert. Bitte zuerst im Chat-Header aktivieren.".to_string()
            } else if let Some(url) = call.args["url"].as_str() {
                m.web_tainted_session = true;
                match crate::agent::fetch_docs_url(url) {
                    Ok(s) => s,
                    Err(e) => format!("FEHLER: {}", e),
                }
            } else {
                "FEHLER: Parameter 'url' fehlt für fetch_docs.".to_string()
            }
        }
        _ => match crate::agent::execute_tool_with_options(&ws, &call, m.shell_safety_filter) {
            Ok(s) => {
                if call.tool == "read_file" {
                    let rel = call.args["path"]
                        .as_str()
                        .unwrap_or("")
                        .trim_start_matches("./");
                    format!("[Datei: {}]\n{}", rel, s)
                } else {
                    s
                }
            }
            Err(e) => format!("FEHLER: {}", e),
        },
    };
    if let Some(sug) = crate::installer::detect_missing_package(&out) {
        m.install_suggestion = Some(sug);
    }
    m.terminal_lines.push(format!("[Agent-Tool {}] -> {}", call.tool, out.lines().next().unwrap_or("ok")));
    // Loop automatisch fortsetzen (send_agent_message legt genau einen 'Tool-Ergebnis'-Eintrag an)
    send_agent_message(m, Some(format!("Tool-Ergebnis für {}:\n{}", call.tool, out)));
}

pub fn approve_pending_action(m: &mut CodeCraftModel) {
    if let Some(pa) = m.pending_action.take() {
        run_pending_action(m, pa.call);
    }
}

pub fn reject_pending_action(m: &mut CodeCraftModel) {
    if let Some(pa) = m.pending_action.take() {
        m.chat_history.push(ChatMessage {
            role: "System".into(),
            text: format!("Aktion '{}' vom Nutzer abgelehnt.", pa.call.tool),
        });
    }
}

pub fn rollback_last_agent_changeset(m: &mut CodeCraftModel) {
    let Some(mut cs) = m.last_agent_changeset.take() else {
        m.status_message = "Kein Agent-ChangeSet für Rollback vorhanden.".to_string();
        return;
    };
    match cs.rollback_all() {
        Ok(count) => {
            for change in &cs.changes {
                for tab in &mut m.tabs {
                    if tab.path.as_deref() == Some(change.path.as_path()) {
                        if let Some(old) = &change.original_content {
                            tab.content = old.clone();
                            tab.sync_rope();
                            tab.dirty = false;
                        }
                    }
                }
            }
            refresh_explorer(m);
            let msg = format!("Rollback erfolgreich: {} Datei(en) wiederhergestellt ({}).", count, cs.title);
            m.status_message = msg.clone();
            m.chat_history.push(ChatMessage {
                role: "System".into(),
                text: msg,
            });
        }
        Err(e) => {
            let msg = format!("Rollback fehlgeschlagen: {}", e);
            m.status_message = msg.clone();
            m.chat_history.push(ChatMessage {
                role: "Fehler".into(),
                text: msg,
            });
        }
    }
}

