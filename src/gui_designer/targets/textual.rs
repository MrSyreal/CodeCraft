use super::escape_quoted;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
