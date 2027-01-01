use super::escape_quoted;
use super::extended::comment_prefix_for_custom;
use crate::gui_designer::model::GuiNode;

pub(super) fn generate_universal(root: &GuiNode, lang: &str) -> String {
    let c = comment_prefix_for_custom(lang);
    let mut out = format!("{c} CodeCraft Universal GUI Stub ({lang})\n");
    emit_universal(root, &mut out, c, 0);
    out
}

fn emit_universal(node: &GuiNode, out: &mut String, c: &str, depth: usize) {
    let pad = "  ".repeat(depth);
    out.push_str(&format!(
        "{c} {pad}[{}] label=\"{}\" var=\"{}\"\n",
        node.kind.display_name(),
        escape_quoted(&node.label),
        node.var_name
    ));
    for ch in &node.children {
        emit_universal(ch, out, c, depth + 1);
    }
}
