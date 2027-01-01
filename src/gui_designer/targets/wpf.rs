use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_csharp_wpf(root: &GuiNode) -> String {
    let mut out = String::new();
    emit_wpf(root, &mut out, 0);
    out
}

fn emit_wpf(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let orient = if matches!(node.kind, GuiWidgetKind::Vertical) { "Vertical" } else { "Horizontal" };
            out.push_str(&format!("{pad}<StackPanel Orientation=\"{orient}\">\n"));
            for c in &node.children { emit_wpf(c, out, depth + 1); }
            out.push_str(&format!("{pad}</StackPanel>\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}<TextBlock Text=\"{lbl}\" FontSize=\"18\" FontWeight=\"Bold\" />\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}<TextBlock Text=\"{lbl}\" />\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}<Button Content=\"{lbl}\" />\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}<TextBox Text=\"{lbl}\" />\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}<CheckBox Content=\"{lbl}\" />\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}<Slider Minimum=\"{min}\" Maximum=\"{max}\" Value=\"{value}\" />\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}<DataGrid />\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}<Separator />\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}<Image Source=\"{}\" />\n", escape_quoted(src))),
    }
}
