use super::escape_quoted;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub const EXTRA_LANGUAGES: &[(&str, &str, &str)] = &[
    ("Java (Swing)", "java", "//"),
    ("JavaScript (DOM)", "js", "//"),
    ("TypeScript (DOM)", "ts", "//"),
    ("Svelte", "svelte", "<!--"),
    ("Angular (HTML)", "html", "<!--"),
    ("Ruby (Tk)", "rb", "#"),
    ("Zig", "zig", "//"),
    ("C (GTK)", "c", "//"),
    ("Lua (LOVE2D)", "lua", "--"),
    ("Bash / Dialog", "sh", "#"),
    ("PowerShell (WinForms)", "ps1", "#"),
    ("Perl (Tk)", "pl", "#"),
    ("R (Shiny)", "R", "#"),
    ("Elixir (LiveView)", "ex", "#"),
    ("Scala (ScalaFX)", "scala", "//"),
    ("Haskell (Brick)", "hs", "--"),
    ("Nim (Nigui)", "nim", "#"),
    ("Julia (Gtk)", "jl", "#"),
    ("SQL (Schema/View)", "sql", "--"),
    ("JSON Schema", "json", "//"),
    ("YAML Spec", "yaml", "#"),
];

pub fn comment_prefix_for_custom(lang: &str) -> &'static str {
    EXTRA_LANGUAGES
        .iter()
        .find(|(name, ext, _)| name.eq_ignore_ascii_case(lang) || ext.eq_ignore_ascii_case(lang))
        .map(|(_, _, c)| *c)
        .unwrap_or("//")
}

pub fn extension_for_custom(lang: &str) -> &'static str {
    EXTRA_LANGUAGES
        .iter()
        .find(|(name, ext, _)| name.eq_ignore_ascii_case(lang) || ext.eq_ignore_ascii_case(lang))
        .map(|(_, ext, _)| *ext)
        .unwrap_or("txt")
}

pub(super) fn generate_rust_ratatui(root: &GuiNode) -> String {
    let mut out = String::from("pub fn render_tui(frame: &mut ratatui::Frame, area: ratatui::layout::Rect) {\n");
    emit_ratatui(root, &mut out, 1);
    out.push_str("}\n");
    out
}

fn emit_ratatui(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let dir = if matches!(node.kind, GuiWidgetKind::Vertical) { "Vertical" } else { "Horizontal" };
            out.push_str(&format!("{pad}// Layout::{dir} ({lbl})\n"));
            for c in &node.children { emit_ratatui(c, out, depth + 1); }
        }
        GuiWidgetKind::Heading | GuiWidgetKind::Label => {
            out.push_str(&format!("{pad}frame.render_widget(ratatui::widgets::Paragraph::new(\"{lbl}\"), area);\n"));
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("{pad}frame.render_widget(ratatui::widgets::Paragraph::new(\"[ {lbl} ]\"), area);\n"));
        }
        GuiWidgetKind::TextEdit => {
            out.push_str(&format!("{pad}// Input: {lbl}\n"));
        }
        GuiWidgetKind::Checkbox => {
            out.push_str(&format!("{pad}frame.render_widget(ratatui::widgets::Paragraph::new(\"[ ] {lbl}\"), area);\n"));
        }
        GuiWidgetKind::Slider { min, max, value } => {
            out.push_str(&format!("{pad}// Gauge/Slider {lbl}: {value} ({min}..{max})\n"));
        }
        GuiWidgetKind::Table { headers, .. } => {
            out.push_str(&format!("{pad}// Table: {:?}\n", headers));
        }
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}// --- Separator ---\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}// Image: {}\n", escape_quoted(src))),
    }
}

pub(super) fn generate_python_textual(root: &GuiNode) -> String {
    let mut out = String::from("from textual.app import ComposeResult\nfrom textual.containers import Vertical, Horizontal\nfrom textual.widgets import Static, Button, Input, Checkbox\n\ndef compose_generated() -> ComposeResult:\n");
    emit_textual(root, &mut out, 1);
    out
}

fn emit_textual(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let w = if matches!(node.kind, GuiWidgetKind::Vertical) { "Vertical" } else { "Horizontal" };
            out.push_str(&format!("{pad}with {w}():\n"));
            if node.children.is_empty() {
                out.push_str(&format!("{pad}    pass\n"));
            } else {
                for c in &node.children { emit_textual(c, out, depth + 1); }
            }
        }
        GuiWidgetKind::Heading | GuiWidgetKind::Label => out.push_str(&format!("{pad}yield Static(\"{lbl}\")\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}yield Button(\"{lbl}\")\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}yield Input(placeholder=\"{lbl}\")\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}yield Checkbox(\"{lbl}\")\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}yield Static(\"{lbl}: {value} ({min}..{max})\")\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}yield Static(\"[Table: {lbl}]\")\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}yield Static(\"---\")\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}yield Static(\"[Image: {}]\")\n", escape_quoted(src))),
    }
}

pub(super) fn generate_go_bubbletea(root: &GuiNode) -> String {
    let mut out = String::from("func renderGeneratedTui() string {\n\treturn lipgloss.JoinVertical(lipgloss.Left,\n");
    emit_bubbletea(root, &mut out);
    out.push_str("\t)\n}\n");
    out
}

fn emit_bubbletea(node: &GuiNode, out: &mut String) {
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children { emit_bubbletea(c, out); }
        }
        GuiWidgetKind::Heading => out.push_str(&format!("\t\t\"# {lbl}\",\n")),
        GuiWidgetKind::Label => out.push_str(&format!("\t\t\"{lbl}\",\n")),
        GuiWidgetKind::Button => out.push_str(&format!("\t\t\"[ {lbl} ]\",\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("\t\t\"{lbl}: [________]\",\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("\t\t\"[ ] {lbl}\",\n")),
        GuiWidgetKind::Slider { value, .. } => out.push_str(&format!("\t\t\"{lbl}: {value}\",\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("\t\t\"| {lbl} |\",\n")),
        GuiWidgetKind::Separator => out.push_str("\t\t\"----------------\",\n"),
        GuiWidgetKind::Image { src } => out.push_str(&format!("\t\t\"[IMG: {}]\",\n", escape_quoted(src))),
    }
}

pub(super) fn generate_markdown(root: &GuiNode) -> String {
    let mut out = String::new();
    emit_md(root, &mut out);
    out
}

fn emit_md(node: &GuiNode, out: &mut String) {
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children { emit_md(c, out); }
        }
        GuiWidgetKind::Heading => out.push_str(&format!("## {}\n\n", node.label)),
        GuiWidgetKind::Label => out.push_str(&format!("{}\n\n", node.label)),
        GuiWidgetKind::Button => out.push_str(&format!("**[{}]**\n\n", node.label)),
        GuiWidgetKind::TextEdit => out.push_str(&format!("- {}: `________`\n", node.label)),
        GuiWidgetKind::Checkbox => out.push_str(&format!("- [ ] {}\n", node.label)),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("- {}: `{value}` ({min}..{max})\n", node.label)),
        GuiWidgetKind::Table { headers, rows } => {
            if !headers.is_empty() {
                out.push_str(&format!("| {} |\n", headers.join(" | ")));
                out.push_str(&format!("| {} |\n", vec!["---"; headers.len()].join(" | ")));
                for r in rows {
                    out.push_str(&format!("| {} |\n", r.join(" | ")));
                }
                out.push('\n');
            }
        }
        GuiWidgetKind::Separator => out.push_str("---\n\n"),
        GuiWidgetKind::Image { src } => out.push_str(&format!("![{}]({src})\n\n", node.label)),
    }
}

pub(super) fn generate_svg(root: &GuiNode) -> String {
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"640\" height=\"420\" viewBox=\"0 0 640 420\">\n  <rect width=\"100%\" height=\"100%\" fill=\"#0f172a\" />\n");
    let mut y = 36;
    emit_svg(root, &mut out, &mut y);
    out.push_str("</svg>\n");
    out
}

fn emit_svg(node: &GuiNode, out: &mut String, y: &mut i32) {
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children { emit_svg(c, out, y); }
        }
        GuiWidgetKind::Heading => {
            out.push_str(&format!("  <text x=\"24\" y=\"{y}\" fill=\"#f8fafc\" font-size=\"20\" font-weight=\"bold\">{lbl}</text>\n"));
            *y += 32;
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("  <rect x=\"24\" y=\"{}\" width=\"140\" height=\"28\" rx=\"4\" fill=\"#2563eb\" />\n  <text x=\"36\" y=\"{}\" fill=\"#ffffff\" font-size=\"13\">{lbl}</text>\n", *y - 18, *y));
            *y += 36;
        }
        GuiWidgetKind::Separator => {
            out.push_str(&format!("  <line x1=\"24\" y1=\"{y}\" x2=\"616\" y2=\"{y}\" stroke=\"#334155\" />\n"));
            *y += 18;
        }
        _ => {
            out.push_str(&format!("  <text x=\"24\" y=\"{y}\" fill=\"#cbd5e1\" font-size=\"14\">{lbl}</text>\n"));
            *y += 26;
        }
    }
}

pub(super) fn generate_latex(root: &GuiNode) -> String {
    let mut out = String::from("\\section*{Generated Layout}\n");
    emit_latex(root, &mut out);
    out
}

fn emit_latex(node: &GuiNode, out: &mut String) {
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children { emit_latex(c, out); }
        }
        GuiWidgetKind::Heading => out.push_str(&format!("\\subsection*{{{}}}\n", node.label)),
        GuiWidgetKind::Label => out.push_str(&format!("{}\\\\\n", node.label)),
        GuiWidgetKind::Button => out.push_str(&format!("\\fbox{{\\textbf{{{}}}}}\\\\\n", node.label)),
        GuiWidgetKind::Separator => out.push_str("\\hrule\\medskip\n"),
        _ => out.push_str(&format!("\\item {}\n", node.label)),
    }
}

pub(super) fn generate_universal(root: &GuiNode, lang: &str) -> String {
    let c = comment_prefix_for_custom(lang);
    let mut out = format!("{c} CodeCraft Universal GUI Stub ({lang})\n");
    emit_universal(root, &mut out, c, 0);
    out
}

fn emit_universal(node: &GuiNode, out: &mut String, c: &str, depth: usize) {
    let pad = "  ".repeat(depth);
    out.push_str(&format!(
        "{c} {pad}[{}] label=\"{}\" var=\"{}\"\n",
        node.kind.display_name(),
        escape_quoted(&node.label),
        node.var_name
    ));
    for ch in &node.children {
        emit_universal(ch, out, c, depth + 1);
    }
}
