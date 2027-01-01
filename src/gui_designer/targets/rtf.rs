use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

fn escape_rtf(s: &str) -> String {
    s.replace('\\', "\\\\").replace('{', "\\{").replace('}', "\\}")
}

fn emit_rtf(node: &GuiNode, out: &mut String) {
    let lbl = escape_rtf(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children {
                emit_rtf(c, out);
            }
        }
        GuiWidgetKind::Heading => {
            let sz = if node.style.font_size > 0.0 { (node.style.font_size * 2.0) as u32 } else { 36 };
            out.push_str(&format!("{{\\b\\fs{sz} {lbl}}}\\par\n"));
        }
        GuiWidgetKind::Label => {
            let sz = if node.style.font_size > 0.0 { (node.style.font_size * 2.0) as u32 } else { 22 };
            let b = if node.style.bold { "\\b" } else { "" };
            out.push_str(&format!("{{{b}\\fs{sz} {lbl}}}\\par\n"));
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("{{\\b [ {lbl} ]}}\\par\n"));
        }
        GuiWidgetKind::TextEdit => {
            out.push_str(&format!("{lbl}: ________________________\\par\n"));
        }
        GuiWidgetKind::Checkbox => {
            out.push_str(&format!("[ ] {lbl}\\par\n"));
        }
        GuiWidgetKind::Slider { min, max, value } => {
            out.push_str(&format!("{lbl}: {value:.1} ({min:.1}..{max:.1})\\par\n"));
        }
        GuiWidgetKind::Table { headers, rows } => {
            let hdr_line: Vec<String> = headers.iter().map(|h| escape_rtf(h)).collect();
            out.push_str(&format!("{{\\b {}}}\\par\n", hdr_line.join(" | ")));
            for r in rows {
                let row_line: Vec<String> = r.iter().map(|c| escape_rtf(c)).collect();
                out.push_str(&format!("{}\\par\n", row_line.join(" | ")));
            }
        }
        GuiWidgetKind::Separator => {
            out.push_str("----------------------------------------\\par\n");
        }
        GuiWidgetKind::Image { src } => {
            out.push_str(&format!("[Image: {lbl} ({})]\\par\n", escape_rtf(src)));
        }
    }
}

pub fn generate_doc_rtf(root: &GuiNode) -> String {
    let mut out = String::from("{\\rtf1\\ansi\\deff0\n");
    emit_rtf(root, &mut out);
    out.push_str("}\n");
    out
}
