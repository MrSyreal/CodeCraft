use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_latex(root: &GuiNode) -> String {
    let mut out = String::from("\\section*{Generated Layout}\n");
    emit_latex(root, &mut out);
    out
}

fn emit_latex(node: &GuiNode, out: &mut String) {
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            for c in &node.children { emit_latex(c, out); }
        }
        GuiWidgetKind::Heading => out.push_str(&format!("\\subsection*{{{}}}\n", node.label)),
        GuiWidgetKind::Label => out.push_str(&format!("{}\\\\\n", node.label)),
        GuiWidgetKind::Button => out.push_str(&format!("\\fbox{{\\textbf{{{}}}}}\\\\\n", node.label)),
        GuiWidgetKind::Separator => out.push_str("\\hrule\\medskip\n"),
        _ => out.push_str(&format!("\\item {}\n", node.label)),
    }
}
