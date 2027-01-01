use super::escape_quoted;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
