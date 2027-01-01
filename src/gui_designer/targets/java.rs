use super::{escape_quoted, sanitize_ident};
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

/// Erzeugt eine Java-Swing-Methode `buildUi()`, die das Layout als JPanel aufbaut.
pub(super) fn generate_java_swing(root: &GuiNode) -> String {
    let mut out = String::from(
        "// CodeCraft Java (Swing) GUI\n// Einbinden: JPanel panel = CodeCraftGui.buildUi();\n",
    );
    out.push_str("public static javax.swing.JPanel buildUi() {\n");
    let mut counter = 0usize;
    emit_java(root, "root", &mut counter, 1, &mut out);
    out.push_str("    return root;\n}\n");
    out
}

fn emit_java(node: &GuiNode, parent: &str, counter: &mut usize, depth: usize, out: &mut String) {
    let pad = "    ".repeat(depth);
    *counter += 1;
    let base = sanitize_ident(&node.var_name, "w");
    let var = format!("{base}_{counter}");
    let label = escape_quoted(&node.label);

    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let axis = if matches!(node.kind, GuiWidgetKind::Vertical) { "Y_AXIS" } else { "X_AXIS" };
            out.push_str(&format!("{pad}javax.swing.JPanel {var} = new javax.swing.JPanel();\n"));
            out.push_str(&format!(
                "{pad}{var}.setLayout(new javax.swing.BoxLayout({var}, javax.swing.BoxLayout.{axis}));\n"
            ));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
            for c in &node.children {
                emit_java(c, &var, counter, depth, out);
            }
        }
        GuiWidgetKind::Heading => {
            out.push_str(&format!("{pad}javax.swing.JLabel {var} = new javax.swing.JLabel(\"{label}\");\n"));
            out.push_str(&format!(
                "{pad}{var}.setFont({var}.getFont().deriveFont(java.awt.Font.BOLD, 18f));\n"
            ));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Label => {
            out.push_str(&format!("{pad}javax.swing.JLabel {var} = new javax.swing.JLabel(\"{label}\");\n"));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("{pad}javax.swing.JButton {var} = new javax.swing.JButton(\"{label}\");\n"));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::TextEdit => {
            out.push_str(&format!("{pad}javax.swing.JTextField {var} = new javax.swing.JTextField(20);\n"));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Checkbox => {
            out.push_str(&format!("{pad}javax.swing.JCheckBox {var} = new javax.swing.JCheckBox(\"{label}\");\n"));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Slider { min, max, value } => {
            out.push_str(&format!(
                "{pad}javax.swing.JSlider {var} = new javax.swing.JSlider({}, {}, {});\n",
                *min as i32, *max as i32, *value as i32
            ));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Table { headers, rows } => {
            let hdr: Vec<String> = headers.iter().map(|h| format!("\"{}\"", escape_quoted(h))).collect();
            let data: Vec<String> = rows
                .iter()
                .map(|r| {
                    let cells: Vec<String> = r.iter().map(|c| format!("\"{}\"", escape_quoted(c))).collect();
                    format!("{{{}}}", cells.join(", "))
                })
                .collect();
            out.push_str(&format!(
                "{pad}javax.swing.JTable {var} = new javax.swing.JTable(new Object[][]{{{}}}, new Object[]{{{}}});\n",
                data.join(", "),
                hdr.join(", ")
            ));
            out.push_str(&format!("{pad}{parent}.add(new javax.swing.JScrollPane({var}));\n"));
        }
        GuiWidgetKind::Separator => {
            out.push_str(&format!("{pad}javax.swing.JSeparator {var} = new javax.swing.JSeparator();\n"));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
        GuiWidgetKind::Image { src } => {
            out.push_str(&format!(
                "{pad}javax.swing.JLabel {var} = new javax.swing.JLabel(new javax.swing.ImageIcon(\"{}\"));\n",
                escape_quoted(src)
            ));
            out.push_str(&format!("{pad}{parent}.add({var});\n"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::generate_java_swing;
    use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

    #[test]
    fn java_swing_emits_layout_and_widgets() {
        let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "", "root");
        root.children.push(GuiNode::new(2, GuiWidgetKind::Button, "OK \"now\"", "ok"));
        let code = generate_java_swing(&root);
        assert!(code.contains("public static javax.swing.JPanel buildUi()"));
        assert!(code.contains("new javax.swing.JButton(\"OK \\\"now\\\"\")"));
        assert!(code.contains("return root;"));
    }
}
