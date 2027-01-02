use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_swiftui(root: &GuiNode) -> String {
    let mut out = String::from("struct GeneratedView: View {\n    var body: some View {\n");
    emit_swiftui(root, &mut out, 2);
    out.push_str("    }\n}\n");
    out
}

fn emit_swiftui(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let stack = if matches!(node.kind, GuiWidgetKind::Vertical) { "VStack" } else { "HStack" };
            out.push_str(&format!("{pad}{stack} {{\n"));
            for c in &node.children { emit_swiftui(c, out, depth + 1); }
            out.push_str(&format!("{pad}}}\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}Text(\"{lbl}\").font(.headline)\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}Text(\"{lbl}\")\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}Button(\"{lbl}\") {{}}\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}TextField(\"{lbl}\", text: .constant(\"\"))\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}Toggle(\"{lbl}\", isOn: .constant(false))\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}Slider(value: .constant({value}), in: {min}...{max})\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}List {{ Text(\"{lbl}\") }}\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}Divider()\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}Image(\"{}\")\n", escape_quoted(src))),
    }
}
