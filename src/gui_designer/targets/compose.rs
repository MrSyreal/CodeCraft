use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_kotlin_compose(root: &GuiNode) -> String {
    let mut out = String::from("@Composable\nfun GeneratedView() {\n");
    emit_compose(root, &mut out, 1);
    out.push_str("}\n");
    out
}

fn emit_compose(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let w = if matches!(node.kind, GuiWidgetKind::Vertical) { "Column" } else { "Row" };
            out.push_str(&format!("{pad}{w} {{\n"));
            for c in &node.children { emit_compose(c, out, depth + 1); }
            out.push_str(&format!("{pad}}}\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}Text(\"{lbl}\", style = MaterialTheme.typography.titleMedium)\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}Text(\"{lbl}\")\n")),
        GuiWidgetKind::Button => {
            let h = node.click_handler();
            let mut c = h.split('_').filter(|w| !w.is_empty()).enumerate().map(|(i, w)| if i == 0 { w.to_string() } else { let mut x = w.chars(); x.next().map(|f| f.to_uppercase().collect::<String>() + x.as_str()).unwrap_or_default() }).collect::<String>();
            if c.is_empty() { c = "onClick".into(); }
            out.push_str(&format!("{pad}Button(onClick = {{ {c}() }}) {{ Text(\"{lbl}\") }}\n"));
        }
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}OutlinedTextField(value = \"\", onValueChange = {{}}, label = {{ Text(\"{lbl}\") }})\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}Checkbox(checked = false, onCheckedChange = {{}})\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}Slider(value = {value}f, onValueChange = {{}}, valueRange = {min}f..{max}f)\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}Text(\"Table: {lbl}\")\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}HorizontalDivider()\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}Text(\"Image: {}\")\n", escape_quoted(src))),
    }
}
