use super::{escape_quoted, sanitize_ident};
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

pub(super) fn generate_flutter(root: &GuiNode) -> String {
    let mut out = String::from("Widget buildGeneratedView(BuildContext context) {\n  return ");
    emit_flutter(root, &mut out, 1);
    out.push_str(";\n}\n");
    out
}

fn emit_flutter(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "  ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let w = if matches!(node.kind, GuiWidgetKind::Vertical) { "Column" } else { "Row" };
            out.push_str(&format!("{w}(children: [\n"));
            for c in &node.children {
                out.push_str(&format!("{pad}  "));
                emit_flutter(c, out, depth + 1);
                out.push_str(",\n");
            }
            out.push_str(&format!("{pad}])"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("Text(\"{lbl}\", style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold))")),
        GuiWidgetKind::Label => out.push_str(&format!("Text(\"{lbl}\")")),
        GuiWidgetKind::Button => out.push_str(&format!("ElevatedButton(onPressed: () {{}}, child: const Text(\"{lbl}\"))")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("TextField(decoration: const InputDecoration(hintText: \"{lbl}\"))")),
        GuiWidgetKind::Checkbox => out.push_str("Checkbox(value: false, onChanged: (_) {})"),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("Slider(value: {value}, min: {min}, max: {max}, onChanged: (_) {{}})")),
        GuiWidgetKind::Table { .. } => out.push_str("DataTable(columns: const [], rows: const [])"),
        GuiWidgetKind::Separator => out.push_str("const Divider()"),
        GuiWidgetKind::Image { src } => out.push_str(&format!("Image.asset(\"{}\")", escape_quoted(src))),
    }
}

pub(super) fn generate_swiftui(root: &GuiNode) -> String {
    let mut out = String::from("struct GeneratedView: View {\n    var body: some View {\n");
    emit_swiftui(root, &mut out, 2);
    out.push_str("    }\n}\n");
    out
}

fn emit_swiftui(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let stack = if matches!(node.kind, GuiWidgetKind::Vertical) { "VStack" } else { "HStack" };
            out.push_str(&format!("{pad}{stack} {{\n"));
            for c in &node.children { emit_swiftui(c, out, depth + 1); }
            out.push_str(&format!("{pad}}}\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}Text(\"{lbl}\").font(.headline)\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}Text(\"{lbl}\")\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}Button(\"{lbl}\") {{}}\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}TextField(\"{lbl}\", text: .constant(\"\"))\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}Toggle(\"{lbl}\", isOn: .constant(false))\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}Slider(value: .constant({value}), in: {min}...{max})\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}List {{ Text(\"{lbl}\") }}\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}Divider()\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}Image(\"{}\")\n", escape_quoted(src))),
    }
}

pub(super) fn generate_kotlin_compose(root: &GuiNode) -> String {
    let mut out = String::from("@Composable\nfun GeneratedView() {\n");
    emit_compose(root, &mut out, 1);
    out.push_str("}\n");
    out
}

fn emit_compose(node: &GuiNode, out: &mut String, depth: usize) {
    let pad = "    ".repeat(depth);
    let lbl = escape_quoted(&node.label);
    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let w = if matches!(node.kind, GuiWidgetKind::Vertical) { "Column" } else { "Row" };
            out.push_str(&format!("{pad}{w} {{\n"));
            for c in &node.children { emit_compose(c, out, depth + 1); }
            out.push_str(&format!("{pad}}}\n"));
        }
        GuiWidgetKind::Heading => out.push_str(&format!("{pad}Text(\"{lbl}\", style = MaterialTheme.typography.titleMedium)\n")),
        GuiWidgetKind::Label => out.push_str(&format!("{pad}Text(\"{lbl}\")\n")),
        GuiWidgetKind::Button => out.push_str(&format!("{pad}Button(onClick = {{}}) {{ Text(\"{lbl}\") }}\n")),
        GuiWidgetKind::TextEdit => out.push_str(&format!("{pad}OutlinedTextField(value = \"\", onValueChange = {{}}, label = {{ Text(\"{lbl}\") }})\n")),
        GuiWidgetKind::Checkbox => out.push_str(&format!("{pad}Checkbox(checked = false, onCheckedChange = {{}})\n")),
        GuiWidgetKind::Slider { min, max, value } => out.push_str(&format!("{pad}Slider(value = {value}f, onValueChange = {{}}, valueRange = {min}f..{max}f)\n")),
        GuiWidgetKind::Table { .. } => out.push_str(&format!("{pad}Text(\"Table: {lbl}\")\n")),
        GuiWidgetKind::Separator => out.push_str(&format!("{pad}HorizontalDivider()\n")),
        GuiWidgetKind::Image { src } => out.push_str(&format!("{pad}Text(\"Image: {}\")\n", escape_quoted(src))),
    }
}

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
