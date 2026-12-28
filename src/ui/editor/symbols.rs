use std::path::Path;

use eframe::egui;

use crate::lsp::LspDocumentSymbol;
use crate::model::CodeCraftModel;

fn extract_ident(s: &str) -> String {
    let name: String = s
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':' || *c == '<' || *c == '>')
        .collect();
    name.trim_end_matches([':', '<', '>']).to_string()
}

fn parse_symbol_line(trimmed: &str, ext: &str) -> Option<(&'static str, String)> {
    let rust_like = matches!(ext, "rs" | "go" | "c" | "h" | "cc" | "cpp" | "hpp" | "java" | "cs");
    if ext == "md" {
        if let Some(rest) = trimmed.strip_prefix("# ") {
            return Some(("h1", rest.trim().chars().take(42).collect()));
        }
        if let Some(rest) = trimmed.strip_prefix("## ") {
            return Some(("h2", rest.trim().chars().take(42).collect()));
        }
        if let Some(rest) = trimmed.strip_prefix("### ") {
            return Some(("h3", rest.trim().chars().take(42).collect()));
        }
        return None;
    }
    if ext == "py" {
        for (prefix, kind) in [("async def ", "fn"), ("def ", "fn"), ("class ", "cls")] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                let id = extract_ident(rest);
                if !id.is_empty() {
                    return Some((kind, id));
                }
            }
        }
        return None;
    }
    if matches!(ext, "js" | "jsx" | "ts" | "tsx" | "mjs") {
        for (prefix, kind) in [
            ("export default function ", "fn"),
            ("export async function ", "fn"),
            ("export function ", "fn"),
            ("async function ", "fn"),
            ("function ", "fn"),
            ("export class ", "cls"),
            ("class ", "cls"),
            ("export interface ", "iface"),
            ("interface ", "iface"),
            ("export type ", "type"),
            ("type ", "type"),
        ] {
            if let Some(rest) = trimmed.strip_prefix(prefix) {
                let id = extract_ident(rest);
                if !id.is_empty() {
                    return Some((kind, id));
                }
            }
        }
        return None;
    }
    let clean = trimmed
        .strip_prefix("pub(crate) ")
        .or_else(|| trimmed.strip_prefix("pub(super) "))
        .or_else(|| trimmed.strip_prefix("pub "))
        .unwrap_or(trimmed);
    let clean = clean.strip_prefix("async ").unwrap_or(clean);
    let prefixes: &[(&str, &str)] = if rust_like || ext.is_empty() {
        &[
            ("fn ", "fn"),
            ("func ", "fn"),
            ("struct ", "struct"),
            ("enum ", "enum"),
            ("trait ", "iface"),
            ("impl ", "impl"),
            ("mod ", "mod"),
            ("const ", "const"),
            ("type ", "type"),
            ("class ", "cls"),
        ]
    } else {
        &[("fn ", "fn"), ("def ", "fn"), ("function ", "fn"), ("class ", "cls"), ("struct ", "struct")]
    };
    for &(prefix, kind) in prefixes {
        if let Some(rest) = clean.strip_prefix(prefix) {
            let id = if prefix == "impl " {
                rest.split('{').next().unwrap_or(rest).trim().chars().take(42).collect()
            } else {
                extract_ident(rest)
            };
            if !id.is_empty() {
                return Some((kind, id));
            }
        }
    }
    None
}

pub fn extract_symbols(text: &str, path: Option<&Path>) -> Vec<LspDocumentSymbol> {
    let ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let mut out = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if let Some((kind, name)) = parse_symbol_line(trimmed, &ext) {
            let col_1based = line.chars().take_while(|c| c.is_whitespace()).count() + 1;
            out.push(LspDocumentSymbol {
                name,
                kind,
                line_1based: idx + 1,
                col_1based,
                depth: usize::from(line.starts_with("    ") || line.starts_with('\t')),
            });
        }
    }
    out
}

pub fn active_symbol(symbols: &[LspDocumentSymbol], cursor_line_1based: usize) -> Option<&LspDocumentSymbol> {
    symbols
        .iter()
        .filter(|s| s.line_1based <= cursor_line_1based.max(1))
        .max_by_key(|s| (s.line_1based, s.depth))
}

pub fn jump_to_symbol(
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    tab_idx: usize,
    line_1based: usize,
    col_1based: usize,
) {
    if let Some(path) = m.tabs.get(tab_idx).and_then(|t| t.path.clone()) {
        m.pending_jump = Some((path, line_1based.max(1), col_1based.max(1)));
        ctx.request_repaint();
    } else {
        crate::controller::jump_to_line_1based(m, ctx, line_1based.max(1));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rust_python_js_and_markdown_symbols() {
        let rs = "pub struct App {}
impl App {
    pub async fn run() {}
}
";
        let syms = extract_symbols(rs, Some(Path::new("main.rs")));
        assert_eq!(syms.len(), 3);
        assert_eq!(syms[0].kind, "struct");
        assert_eq!(syms[2].name, "run");
        assert_eq!(syms[2].depth, 1);

        let py = "class Worker:
    async def step(self):
        pass
";
        let psyms = extract_symbols(py, Some(Path::new("worker.py")));
        assert_eq!(psyms.len(), 2);
        assert_eq!(psyms[1].name, "step");

        let md = "# Title
## Section
";
        let msyms = extract_symbols(md, Some(Path::new("README.md")));
        assert_eq!(msyms.len(), 2);
        assert_eq!(msyms[1].kind, "h2");
    }

    #[test]
    fn active_symbol_picks_deepest_preceding_entry() {
        let rs = "struct A {}
impl A {
    fn inner() {}
}
";
        let syms = extract_symbols(rs, Some(Path::new("a.rs")));
        assert_eq!(active_symbol(&syms, 3).map(|s| s.name.as_str()), Some("inner"));
        assert_eq!(active_symbol(&syms, 1).map(|s| s.name.as_str()), Some("A"));
    }
}
