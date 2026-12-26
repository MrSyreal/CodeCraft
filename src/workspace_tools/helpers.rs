
use crate::controller;
use crate::model::CodeCraftModel;


/// Erkennt automatisch den passenden Run-Befehl für das Projekt oder die aktive Datei.
pub fn detect_run_command(m: &CodeCraftModel) -> Option<(&'static str, String)> {
    if let Some(ws) = m.workspace_root.as_deref() {
        if ws.join("Cargo.toml").exists() {
            return Some(("cargo run", "cargo run".to_string()));
        }
        if ws.join("package.json").exists() {
            if let Ok(txt) = std::fs::read_to_string(ws.join("package.json")) {
                if txt.contains("\"dev\"") {
                    return Some(("npm run dev", "npm run dev".to_string()));
                }
            }
            return Some(("npm start", "npm start".to_string()));
        }
        if ws.join("go.mod").exists() {
            return Some(("go run .", "go run .".to_string()));
        }
        if ws.join("Makefile").exists() {
            return Some(("make", "make".to_string()));
        }
    }

    if let Some(tab) = m.tabs.get(m.active_tab) {
        if let Some(path) = tab.path.as_deref() {
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
            let p_str = path.to_string_lossy();
            return match ext.as_str() {
                "py" => Some(("python3", format!("python3 \"{}\"", p_str))),
                "js" | "mjs" => Some(("node", format!("node \"{}\"", p_str))),
                "sh" | "bash" => Some(("bash", format!("bash \"{}\"", p_str))),
                "rb" => Some(("ruby", format!("ruby \"{}\"", p_str))),
                "php" => Some(("php", format!("php \"{}\"", p_str))),
                "lua" => Some(("lua", format!("lua \"{}\"", p_str))),
                "go" => Some(("go run", format!("go run \"{}\"", p_str))),
                _ => None,
            };
        }
    }
    None
}

/// Übergibt aktuelle LSP-Diagnosen + aktiven Dateikontext direkt an den KI-Agenten.
pub fn send_errors_to_agent(m: &mut CodeCraftModel) {
    if m.lsp.diagnostics.is_empty() {
        return;
    }
    let active_file = m
        .tabs
        .get(m.active_tab)
        .and_then(|t| t.path.as_ref())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Unbenannte Datei".to_string());
    let diags = m
        .lsp
        .diagnostics
        .iter()
        .take(15)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "Bitte analysiere und behebe folgende aktuelle LSP-Diagnosen in {}:\n\n{}\n\nGib mir einen kurzen, konkreten Fix.",
        active_file, diags
    );
    controller::send_agent_message(m, Some(prompt));
}

/// Berechnet den Zeichenindex für (1-basierte Zeile, 1-basierte Spalte) in `content`.
pub fn line_col_to_char_idx(content: &str, target_line: usize, target_col: usize) -> usize {
    let mut cur_line = 1usize;
    let mut char_idx = 0usize;
    for ch in content.chars() {
        if cur_line == target_line {
            let byte_start = content
                .char_indices()
                .nth(char_idx)
                .map(|(b, _)| b)
                .unwrap_or(content.len());
            for (col, c2) in (1usize..).zip(content[byte_start..].chars()) {
                if col >= target_col || c2 == '\n' {
                    break;
                }
                char_idx += 1;
            }
            return char_idx;
        }
        char_idx += 1;
        if ch == '\n' {
            cur_line += 1;
        }
    }
    char_idx
}

