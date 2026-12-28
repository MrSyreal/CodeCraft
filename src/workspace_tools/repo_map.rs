use std::fs;
use std::path::Path;
use walkdir::WalkDir;

const MAX_FILE_BYTES: u64 = 256 * 1024;
const MAX_TYPES_PER_FILE: usize = 8;
const MAX_FUNCS_PER_FILE: usize = 10;

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git"
            | "target"
            | "node_modules"
            | "dist"
            | "build"
            | "out"
            | ".next"
            | ".nuxt"
            | ".venv"
            | "venv"
            | "__pycache__"
            | ".idea"
            | ".vscode"
            | ".cargo"
            | "vendor"
            | "coverage"
    )
}

fn is_supported_code_ext(ext: &str) -> bool {
    matches!(
        ext,
        "rs" | "ts"
            | "tsx"
            | "js"
            | "jsx"
            | "mjs"
            | "cjs"
            | "py"
            | "go"
            | "c"
            | "h"
            | "cpp"
            | "hpp"
            | "cc"
            | "hh"
            | "java"
            | "cs"
            | "kt"
            | "swift"
            | "php"
            | "rb"
    )
}

fn is_notable_project_file(name: &str) -> bool {
    matches!(
        name,
        "Cargo.toml"
            | "package.json"
            | "tsconfig.json"
            | "pyproject.toml"
            | "requirements.txt"
            | "go.mod"
            | "CMakeLists.txt"
            | "Makefile"
            | "Dockerfile"
            | "docker-compose.yml"
            | "docker-compose.yaml"
            | "index.html"
    )
}

fn extract_ident(s: &str) -> Option<&str> {
    let s = s.trim_start();
    let end = s
        .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    if end == 0 {
        None
    } else {
        Some(&s[..end])
    }
}

fn push_unique(list: &mut Vec<String>, ident: &str, limit: usize) {
    if list.len() < limit && !list.iter().any(|x| x == ident) {
        list.push(ident.to_string());
    }
}

fn extract_symbols(ext: &str, content: &str) -> (Vec<String>, Vec<String>) {
    let mut types = Vec::new();
    let mut funcs = Vec::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') && ext != "rs" {
            continue;
        }
        if ext == "rs" && line == "#[cfg(test)]" {
            break;
        }

        match ext {
            "rs" => {
                for kw in [
                    "pub struct ",
                    "pub(crate) struct ",
                    "pub(super) struct ",
                    "pub enum ",
                    "pub(crate) enum ",
                    "pub(super) enum ",
                    "pub trait ",
                    "pub type ",
                ] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    }
                }
                for kw in [
                    "pub fn ",
                    "pub async fn ",
                    "pub(crate) fn ",
                    "pub(super) fn ",
                    "pub(super) async fn ",
                ] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                        }
                    }
                }
            }
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => {
                for kw in [
                    "export class ",
                    "export default class ",
                    "export interface ",
                    "export type ",
                    "export enum ",
                    "class ",
                    "interface ",
                ] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    }
                }
                for kw in [
                    "export function ",
                    "export async function ",
                    "export default function ",
                    "export const ",
                    "function ",
                    "async function ",
                ] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                        }
                    }
                }
            }
            "py" => {
                if !raw_line.starts_with(' ') && !raw_line.starts_with('\t') {
                    if let Some(rest) = line.strip_prefix("class ") {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    } else if let Some(rest) = line
                        .strip_prefix("def ")
                        .or_else(|| line.strip_prefix("async def "))
                    {
                        if let Some(id) = extract_ident(rest) {
                            if !id.starts_with('_') {
                                push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                            }
                        }
                    }
                }
            }
            "go" => {
                if let Some(rest) = line.strip_prefix("type ") {
                    if let Some(id) = extract_ident(rest) {
                        push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                    }
                } else if let Some(rest) = line.strip_prefix("func ") {
                    let target = if rest.starts_with('(') {
                        rest.split_once(')').map(|(_, after)| after).unwrap_or(rest)
                    } else {
                        rest
                    };
                    if let Some(id) = extract_ident(target) {
                        push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                    }
                }
            }
            "c" | "h" | "cpp" | "hpp" | "cc" | "hh" => {
                for kw in ["struct ", "class ", "enum ", "namespace "] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    }
                }
            }
            "java" | "cs" | "kt" | "swift" => {
                for kw in [
                    "public class ",
                    "public interface ",
                    "public enum ",
                    "public record ",
                    "public struct ",
                    "class ",
                    "interface ",
                    "enum ",
                    "struct ",
                ] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    }
                }
                for kw in ["public func ", "func ", "fun ", "public fun "] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                        }
                    }
                }
            }
            "php" | "rb" => {
                for kw in ["class ", "interface ", "trait ", "module "] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut types, id, MAX_TYPES_PER_FILE);
                        }
                    }
                }
                for kw in ["public function ", "function ", "def "] {
                    if let Some(rest) = line.strip_prefix(kw) {
                        if let Some(id) = extract_ident(rest) {
                            push_unique(&mut funcs, id, MAX_FUNCS_PER_FILE);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    (types, funcs)
}

/// Erzeugt eine kompakte Live-Landkarte aller relevanten Dateien und Symbole im Workspace.
pub fn build_repo_map(workspace: &Path, max_chars: usize) -> String {
    if !workspace.is_dir() || max_chars == 0 {
        return String::new();
    }

    let mut budget = super::ignore_budget::IgnoreBudget::new(workspace);
    let mut entries: Vec<(bool, String, std::path::PathBuf, String)> = Vec::new();
    for entry in WalkDir::new(workspace)
        .max_depth(6)
        .into_iter()
        .filter_entry(|e| {
            e.depth() == 0
                || !e.file_type().is_dir()
                || e.file_name().to_str().is_none_or(|n| !is_ignored_dir(n))
        })
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let Ok(rel) = path.strip_prefix(workspace) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if !budget.tick() { break; }
        if budget.is_ignored(&rel_str, false) { continue; }
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        if is_supported_code_ext(&ext) {
            entries.push((true, rel_str, path.to_path_buf(), ext));
        } else if is_notable_project_file(file_name) {
            entries.push((false, rel_str, path.to_path_buf(), ext));
        }
    }

    if entries.is_empty() {
        return String::new();
    }

    // Projekt-Konfigurationsdateien zuerst, dann Code-Dateien alphabetisch (KV-Cache-stabil)
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut out = String::from(
        "[WORKSPACE-LANDKARTE (Live-Scan)]\n\
         Nutze diese exakten Pfade und Symbole. Erfinde NIEMALS nicht vorhandene Dateien, Typen oder Methoden:\n",
    );
    let total = entries.len();
    for (shown, (is_code, rel_str, full_path, ext)) in entries.iter().enumerate() {
        let line = if *is_code {
            let too_big = fs::metadata(full_path)
                .map(|m| m.len() > MAX_FILE_BYTES)
                .unwrap_or(true);
            if too_big {
                format!("- {}\n", rel_str)
            } else if let Ok(content) = fs::read_to_string(full_path) {
                let (types, funcs) = extract_symbols(ext, &content);
                let mut parts = Vec::new();
                if !types.is_empty() {
                    parts.push(format!("T: {}", types.join(", ")));
                }
                if !funcs.is_empty() {
                    parts.push(format!("fn: {}", funcs.join(", ")));
                }
                if parts.is_empty() {
                    format!("- {}\n", rel_str)
                } else {
                    format!("- {} [{}]\n", rel_str, parts.join(" | "))
                }
            } else {
                format!("- {}\n", rel_str)
            }
        } else {
            format!("- {}\n", rel_str)
        };

        if out.len() + line.len() + 64 > max_chars {
            let remaining = total.saturating_sub(shown);
            out.push_str(&format!("... (+{} weitere Dateien im Workspace)\n", remaining));
            break;
        }
        out.push_str(&line);
    }

    if budget.was_truncated() && out.len() + 64 <= max_chars { out.push_str("... (Scan-Budget erreicht: großes Workspace-Limit aktiv)\n"); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_symbols_across_languages() {
        let (rt, rf) = extract_symbols("rs", "pub struct Foo {}\npub fn bar() {}\n#[cfg(test)]\npub fn hidden() {}");
        assert_eq!(rt, vec!["Foo"]);
        assert_eq!(rf, vec!["bar"]);

        let (tt, tf) = extract_symbols("ts", "export interface User {}\nexport async function loadUser() {}");
        assert_eq!(tt, vec!["User"]);
        assert_eq!(tf, vec!["loadUser"]);

        let (pt, pf) = extract_symbols("py", "class Engine:\n    pass\ndef run():\n    pass\ndef _priv():\n    pass");
        assert_eq!(pt, vec!["Engine"]);
        assert_eq!(pf, vec!["run"]);
    }

    #[test]
    fn live_repo_map_reflects_changes_and_ignores_build_dirs() {
        let dir = std::env::temp_dir().join(format!("cc_repo_map_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).expect("src dir");
        fs::create_dir_all(dir.join("target")).expect("target dir");
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\n").expect("cargo toml");
        fs::write(dir.join("src/lib.rs"), "pub struct Alpha {}\npub fn init() {}\n").expect("lib.rs");
        fs::write(dir.join("target/ignored.rs"), "pub fn should_not_appear() {}\n").expect("ignored");

        let map1 = build_repo_map(&dir, 4000);
        assert!(map1.contains("Cargo.toml"));
        assert!(map1.contains("src/lib.rs [T: Alpha | fn: init]"));
        assert!(!map1.contains("should_not_appear"));

        // Live-Änderung sofort sichtbar beim nächsten Scan
        fs::write(dir.join("src/app.py"), "class Worker:\n    pass\ndef start():\n    pass\n").expect("app.py");
        let map2 = build_repo_map(&dir, 4000);
        assert!(map2.contains("src/app.py [T: Worker | fn: start]"));

        let _ = fs::remove_dir_all(&dir);
    }
}
