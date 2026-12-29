use super::{escape_quoted, sanitize_ident};
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

fn emit_py(node: &GuiNode, parent: &str, out: &mut String) {
    let lbl = escape_quoted(&node.label);
    let ident = sanitize_ident(&node.var_name, "widget");

    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let side = if matches!(node.kind, GuiWidgetKind::Horizontal) { "left" } else { "top" };
            out.push_str(&format!("    {ident} = tk.Frame({parent})\n    {ident}.pack(fill='x', pady=4)\n"));
            for c in &node.children {
                emit_py(c, &ident, out);
                if side == "left" {
                    out.push_str("    # horizontal child\n");
                }
            }
        }
        GuiWidgetKind::Heading => {
            let sz = if node.style.font_size > 0.0 { node.style.font_size as i32 } else { 16 };
            out.push_str(&format!("    tk.Label({parent}, text=\"{lbl}\", font=('Sans', {sz}, 'bold')).pack(anchor='w')\n"));
        }
        GuiWidgetKind::Label => {
            out.push_str(&format!("    tk.Label({parent}, text=\"{lbl}\").pack(anchor='w')\n"));
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("    tk.Button({parent}, text=\"{lbl}\", command=lambda: print('{ident}')).pack(pady=2)\n"));
        }
        GuiWidgetKind::TextEdit => {
            out.push_str(&format!("    {ident} = tk.Entry({parent})\n    {ident}.insert(0, \"{lbl}\")\n    {ident}.pack(fill='x', pady=2)\n"));
        }
        GuiWidgetKind::Checkbox => {
            out.push_str(&format!("    {ident}_var = tk.BooleanVar()\n    tk.Checkbutton({parent}, text=\"{lbl}\", variable={ident}_var).pack(anchor='w')\n"));
        }
        GuiWidgetKind::Slider { min, max, value } => {
            out.push_str(&format!("    {ident} = tk.Scale({parent}, from_={min:.1}, to={max:.1}, orient='horizontal', label=\"{lbl}\")\n    {ident}.set({value:.1})\n    {ident}.pack(fill='x')\n"));
        }
        GuiWidgetKind::Table { headers, rows } => {
            let cols: Vec<String> = headers.iter().map(|h| format!("\"{}\"", escape_quoted(h))).collect();
            out.push_str(&format!("    {ident} = ttk.Treeview({parent}, columns=({}), show='headings')\n", cols.join(", ")));
            for h in headers {
                let eh = escape_quoted(h);
                out.push_str(&format!("    {ident}.heading(\"{eh}\", text=\"{eh}\")\n"));
            }
            for r in rows {
                let vals: Vec<String> = r.iter().map(|v| format!("\"{}\"", escape_quoted(v))).collect();
                out.push_str(&format!("    {ident}.insert('', 'end', values=({}))\n", vals.join(", ")));
            }
            out.push_str(&format!("    {ident}.pack(fill='x', pady=4)\n"));
        }
        GuiWidgetKind::Separator => {
            out.push_str(&format!("    ttk.Separator({parent}, orient='horizontal').pack(fill='x', pady=4)\n"));
        }
        GuiWidgetKind::Image { src } => {
            out.push_str(&format!("    tk.Label({parent}, text=\"[Image: {lbl} ({})]\").pack()\n", escape_quoted(src)));
        }
    }
}

pub fn generate_python_tk(root: &GuiNode) -> String {
    let mut out = String::from("import tkinter as tk\nfrom tkinter import ttk\n\ndef build_ui(root):\n");
    emit_py(root, "root", &mut out);
    out
}

fn emit_cpp(node: &GuiNode, indent: usize, out: &mut String) {
    let pad = " ".repeat(indent);
    let lbl = escape_quoted(&node.label);
    let ident = sanitize_ident(&node.var_name, "val");

    match &node.kind {
        GuiWidgetKind::Vertical => {
            out.push_str(&format!("{pad}ImGui::BeginGroup();\n"));
            for c in &node.children {
                emit_cpp(c, indent, out);
            }
            out.push_str(&format!("{pad}ImGui::EndGroup();\n"));
        }
        GuiWidgetKind::Horizontal => {
            for (i, c) in node.children.iter().enumerate() {
                if i > 0 {
                    out.push_str(&format!("{pad}ImGui::SameLine();\n"));
                }
                emit_cpp(c, indent, out);
            }
        }
        GuiWidgetKind::Heading => {
            out.push_str(&format!("{pad}ImGui::SeparatorText(\"{lbl}\");\n"));
        }
        GuiWidgetKind::Label => {
            out.push_str(&format!("{pad}ImGui::TextUnformatted(\"{lbl}\");\n"));
        }
        GuiWidgetKind::Button => {
            out.push_str(&format!("{pad}if (ImGui::Button(\"{lbl}\")) {{ /* TODO: {ident} */ }}\n"));
        }
        GuiWidgetKind::TextEdit => {
            out.push_str(&format!("{pad}ImGui::InputText(\"{lbl}\", {ident}, sizeof({ident}));\n"));
        }
        GuiWidgetKind::Checkbox => {
            out.push_str(&format!("{pad}ImGui::Checkbox(\"{lbl}\", &{ident});\n"));
        }
        GuiWidgetKind::Slider { min, max, .. } => {
            out.push_str(&format!("{pad}ImGui::SliderFloat(\"{lbl}\", &{ident}, {min:.1}f, {max:.1}f);\n"));
        }
        GuiWidgetKind::Table { headers, rows } => {
            let cols = headers.len().max(1);
            out.push_str(&format!("{pad}if (ImGui::BeginTable(\"{ident}\", {cols}, ImGuiTableFlags_Borders)) {{\n"));
            for h in headers {
                out.push_str(&format!("{pad}    ImGui::TableSetupColumn(\"{}\");\n", escape_quoted(h)));
            }
            out.push_str(&format!("{pad}    ImGui::TableHeadersRow();\n"));
            for r in rows {
                out.push_str(&format!("{pad}    ImGui::TableNextRow();\n"));
                for (ci, cell) in r.iter().enumerate() {
                    out.push_str(&format!("{pad}    ImGui::TableSetColumnIndex({ci}); ImGui::TextUnformatted(\"{}\");\n", escape_quoted(cell)));
                }
            }
            out.push_str(&format!("{pad}    ImGui::EndTable();\n{pad}}}\n"));
        }
        GuiWidgetKind::Separator => {
            out.push_str(&format!("{pad}ImGui::Separator();\n"));
        }
        GuiWidgetKind::Image { src } => {
            out.push_str(&format!("{pad}// Image: {lbl} ({})\n", escape_quoted(src)));
        }
    }
}

pub fn generate_cpp_imgui(root: &GuiNode) -> String {
    let mut out = String::from("void RenderGeneratedUi() {\n");
    emit_cpp(root, 4, &mut out);
    out.push_str("}\n");
    out
}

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
