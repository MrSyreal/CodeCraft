use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_go_fyne(root: &GuiNode) -> String {
    let mut out = String::from("func buildGeneratedView() fyne.CanvasObject {\n\treturn ");
    emit_fyne(root, &mut out, 1);
    out.push_str("\n}\n");
    out
}

fn emit_fyne(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "\t".repeat(depth);
    let lbl = escape_quoted(&node.label);
    let _var = sanitize_ident(&node.var_name, "widget");
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let box_fn = if matches!(node.kind, GuiWidgetKind::Vertical) { "container.NewVBox" } else { "container.NewHBox" };
            out.push_str(&format!("{box_fn}(\n"));
            for c in &node.children {
                out.push_str(&format!("{pad}\t"));
                emit_fyne(c, out, depth + 1);
                out.push_str(",\n");
            }
            out.push_str(&format!("{pad})"));
        }
        GuiWidgetKind::Heading | GuiWidgetKind::Label => out.push_str(&format!("widget.NewLabel(\"{lbl}\")")),
        GuiWidgetKind::Button => out.push_str(&format!("widget.NewButton(\"{lbl}\", func() {{}})")),
        GuiWidgetKind::TextEdit => out.push_str("widget.NewEntry()"),
        GuiWidgetKind::Checkbox => out.push_str(&format!("widget.NewCheck(\"{lbl}\", func(bool) {{}})")),
        GuiWidgetKind::Slider { min, max, .. } => out.push_str(&format!("widget.NewSlider({min}, {max})")),
        GuiWidgetKind::Table { .. } => out.push_str("widget.NewLabel(\"Table\")"),
        GuiWidgetKind::Separator => out.push_str("widget.NewSeparator()"),
        GuiWidgetKind::Image { src } => out.push_str(&format!("canvas.NewImageFromFile(\"{}\")", escape_quoted(src))),
    }
}
