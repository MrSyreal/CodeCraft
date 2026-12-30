use std::fs;
use std::path::Path;
use std::process::Command;
use walkdir::WalkDir;

pub(super) fn handle_arch_audit(ws: &Path, args: &serde_json::Value) -> String {
    let rel = args["path"].as_str().unwrap_or("src");
    let max_lines = args["max_lines"].as_u64().unwrap_or(400) as usize;
    let root = ws.join(rel);
    if !root.exists() {
        return format!("FEHLER: Pfad '{}' existiert nicht.", rel);
    }

    let mut oversized = Vec::new();
    let mut unwrap_hotspots = Vec::new();
    let mut todo_count = 0usize;
    let mut files_checked = 0usize;

    for entry in WalkDir::new(&root)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let p = entry.path();
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        if !matches!(ext, "rs" | "ts" | "tsx" | "js" | "py" | "go" | "cpp" | "c" | "h") {
            continue;
        }
        let Ok(text) = fs::read_to_string(p) else { continue };
        files_checked += 1;
        let lines = text.lines().count();
        let display = p.strip_prefix(ws).unwrap_or(p).display().to_string();
        if lines > max_lines {
            oversized.push((lines, display.clone()));
        }
        let unwraps = text.matches(".unwrap()").count();
        if unwraps >= 5 {
            unwrap_hotspots.push((unwraps, display));
        }
        todo_count += text.matches("TODO").count() + text.matches("FIXME").count();
    }

    oversized.sort_by_key(|a| std::cmp::Reverse(a.0));
    unwrap_hotspots.sort_by_key(|a| std::cmp::Reverse(a.0));

    let mut out = format!(
        "Architektur-Audit ({files_checked} Dateien unter '{rel}', Limit: {max_lines} Zeilen, TODO/FIXME: {todo_count}):\n"
    );
    if oversized.is_empty() {
        out.push_str("- Alle Dateien liegen innerhalb des Zeilenlimits.\n");
    } else {
        out.push_str("- Dateien über dem Limit:\n");
        for (l, f) in oversized.iter().take(15) {
            out.push_str(&format!("  * {f}: {l} Zeilen\n"));
        }
    }
    if !unwrap_hotspots.is_empty() {
        out.push_str("- .unwrap()-Hotspots (>= 5 Vorkommen):\n");
        for (n, f) in unwrap_hotspots.iter().take(10) {
            out.push_str(&format!("  * {f}: {n}x .unwrap()\n"));
        }
    }
    out
}

pub(super) fn handle_git_inspect(ws: &Path, args: &serde_json::Value) -> String {
    let mode = args["mode"].as_str().unwrap_or("status");
    let git_args: &[&str] = match mode {
        "diff" => &["diff", "--unified=2"],
        "diff_stat" => &["diff", "--stat"],
        "log" => &["log", "-n", "8", "--oneline"],
        "conflicts" => &["diff", "--name-only", "--diff-filter=U"],
        _ => &["status", "-s", "-b"],
    };
    match Command::new("git").args(git_args).current_dir(ws).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).to_string();
            let err = String::from_utf8_lossy(&out.stderr);
            if text.trim().is_empty() && !err.trim().is_empty() {
                text = err.to_string();
            }
            if text.trim().is_empty() {
                return format!("git {mode}: keine Änderungen/Ausgabe.");
            }
            if text.chars().count() > 6000 {
                let cut: String = text.chars().take(6000).collect();
                format!("{cut}\n\n[gekürzt bei 6000 Zeichen]")
            } else {
                text
            }
        }
        Err(e) => format!("FEHLER beim Ausführen von git: {e}"),
    }
}
