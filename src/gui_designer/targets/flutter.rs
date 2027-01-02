use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_flutter(root: &GuiNode) -> String {
    let mut out = String::from("Widget buildGeneratedView(BuildContext context) {\n  return ");
    emit_flutter(root, &mut out, 1);
    out.push_str(";\n}\n");
    out
}

fn emit_flutter(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let w = if matches!(node.kind, GuiWidgetKind::Vertical) { "Column" } else { "Row" };
            out.push_str(&format!("{w}(children: [\n"));
            for c in &node.children {
                out.push_str(&format!("{pad}  "));
                emit_flutter(c, out, depth + 1);
                out.push_str(",\n");
            }
            out.push_str(&format!("{pad}])"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("Text(\"{lbl}\", style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold))")),
        GuiWidgetKind::Label => out.push_str(&format!("Text(\"{lbl}\")")),
        GuiWidgetKind::Button => out.push_str(&format!("ElevatedButton(onPressed: () {{ {}(); }}, child: const Text(\"{lbl}\"))", node.click_handler())),
        GuiWidgetKind::TextEdit => out.push_str(&format!("TextField(decoration: const InputDecoration(hintText: \"{lbl}\"))")),
        GuiWidgetKind::Checkbox => out.push_str("Checkbox(value: false, onChanged: (_) {})"),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("Slider(value: {value}, min: {min}, max: {max}, onChanged: (_) {{}})")),
        GuiWidgetKind::Table { .. } => out.push_str("DataTable(columns: const [], rows: const [])"),
        GuiWidgetKind::Separator => out.push_str("const Divider()"),
        GuiWidgetKind::Image { src } => out.push_str(&format!("Image.asset(\"{}\")", escape_quoted(src))),
    }
}
