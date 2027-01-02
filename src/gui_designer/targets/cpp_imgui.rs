use super::{escape_quoted, sanitize_ident};
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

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
            out.push_str(&format!("{pad}if (ImGui::Button(\"{lbl}\")) {{ {}(); }}\n", node.click_handler()));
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
