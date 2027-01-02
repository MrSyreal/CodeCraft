use super::*;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

pub(super) fn generate_qt_qml(root: &GuiNode) -> String {
    let mut out = String::from("import QtQuick\nimport QtQuick.Controls\nimport QtQuick.Layouts\n\n");
    emit_qml(root, &mut out, 0);
    out
}

fn emit_qml(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let lay = if matches!(node.kind, GuiWidgetKind::Vertical) { "ColumnLayout" } else { "RowLayout" };
            out.push_str(&format!("{pad}{lay} {{\n"));
            for c in &node.children { emit_qml(c, out, depth + 1); }
            out.push_str(&format!("{pad}}}\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}Label {{ text: \"{lbl}\"; font.bold: true; font.pixelSize: 18 }}\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}Label {{ text: \"{lbl}\" }}\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}Button {{ text: \"{lbl}\" }}\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}TextField {{ placeholderText: \"{lbl}\" }}\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}CheckBox {{ text: \"{lbl}\" }}\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}Slider {{ from: {min}; to: {max}; value: {value} }}\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}TableView {{}}\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}Rectangle {{ height: 1; Layout.fillWidth: true }}\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}Image {{ source: \"{}\" }}\n", escape_quoted(src))),
    }
}
