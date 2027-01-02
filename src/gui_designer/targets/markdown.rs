use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
