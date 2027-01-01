use super::escape_quoted;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
