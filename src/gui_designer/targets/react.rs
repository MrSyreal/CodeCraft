use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_react_tsx(root: &GuiNode) -> String {
    let mut out = String::from("export function GeneratedView() {\n  return (\n");
    emit_jsx(root, &mut out, 2);
    out.push_str("  );\n}\n");
    out
}

fn emit_jsx(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical => {
            out.push_str(&format!("{pad}<div className=\"flex flex-col gap-2\">\n"));
            for c in &node.children { emit_jsx(c, out, depth + 1); }
            out.push_str(&format!("{pad}</div>\n"));
        }
        GuiWidgetKind::Horizontal => {
            out.push_str(&format!("{pad}<div className=\"flex flex-row gap-2 items-center\">\n"));
            for c in &node.children { emit_jsx(c, out, depth + 1); }
            out.push_str(&format!("{pad}</div>\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}<h2>{lbl}</h2>\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}<p>{lbl}</p>\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}<button type=\"button\">{lbl}</button>\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}<input type=\"text\" placeholder=\"{lbl}\" />\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}<label><input type=\"checkbox\" /> {lbl}</label>\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}<input type=\"range\" min={{{min}}} max={{{max}}} defaultValue={{{value}}} />\n")),
        GuiWidgetKind::Table { headers, rows } => {
            out.push_str(&format!("{pad}<table><thead><tr>"));
            for h in headers { out.push_str(&format!("<th>{}</th>", escape_quoted(h))); }
            out.push_str("</tr></thead><tbody>");
            for r in rows {
                out.push_str("<tr>");
                for cell in r { out.push_str(&format!("<td>{}</td>", escape_quoted(cell))); }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table>\n");
        }
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}<hr />\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}<img src=\"{}\" alt=\"{lbl}\" />\n", escape_quoted(src))),
    }
}

pub(super) fn generate_vue_sfc(root: &GuiNode) -> String {
    let mut out = String::from("<template>\n");
    emit_jsx(root, &mut out, 1);
    out.push_str("</template>\n");
    out
}
