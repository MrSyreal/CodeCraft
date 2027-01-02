use super::escape_quoted;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
