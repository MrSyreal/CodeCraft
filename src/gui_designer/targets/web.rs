use super::sanitize_ident;
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn inline_style(node: &GuiNode, extra: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if !extra.is_empty() {
        parts.push(extra.to_string());
    }
    if node.style.font_size > 0.0 {
        parts.push(format!("font-size:{:.0}px", node.style.font_size));
    }
    if node.style.bold {
        parts.push("font-weight:700".into());
    }
    if !node.style.text_color.trim().is_empty() {
        parts.push(format!("color:{}", escape_html(node.style.text_color.trim())));
    }
    if !node.style.bg_color.trim().is_empty() {
        parts.push(format!("background:{}", escape_html(node.style.bg_color.trim())));
    }
    if !node.style.border_color.trim().is_empty() {
        parts.push(format!("border:1px solid {}", escape_html(node.style.border_color.trim())));
    }
    if node.style.padding > 0.0 {
        parts.push(format!("padding:{:.0}px", node.style.padding));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!(" style=\"{}\"", parts.join(";"))
    }
}

fn emit_html(node: &GuiNode, indent: usize, php_mode: bool, out: &mut String) {
    let pad = " ".repeat(indent);
    let lbl = escape_html(&node.label);
    let ident = sanitize_ident(&node.var_name, "field");

    match &node.kind {
        GuiWidgetKind::Vertical => {
            let st = inline_style(node, "display:flex;flex-direction:column;gap:8px");
            out.push_str(&format!("{pad}<div class=\"cc-col\"{st}>\n"));
            for c in &node.children {
                emit_html(c, indent + 2, php_mode, out);
            }
            out.push_str(&format!("{pad}</div>\n"));
        }
        GuiWidgetKind::Horizontal => {
            let st = inline_style(node, "display:flex;flex-direction:row;gap:8px;align-items:center");
            out.push_str(&format!("{pad}<div class=\"cc-row\"{st}>\n"));
            for c in &node.children {
                emit_html(c, indent + 2, php_mode, out);
            }
            out.push_str(&format!("{pad}</div>\n"));
        }
        GuiWidgetKind::Heading => {
            let st = inline_style(node, "");
            out.push_str(&format!("{pad}<h2{st}>{lbl}</h2>\n"));
        }
        GuiWidgetKind::Label => {
            let st = inline_style(node, "");
            out.push_str(&format!("{pad}<p{st}>{lbl}</p>\n"));
        }
        GuiWidgetKind::Button => {
            let st = inline_style(node, "padding:6px 12px;cursor:pointer");
            let btype = if php_mode { "submit" } else { "button" };
            out.push_str(&format!("{pad}<button type=\"{btype}\" name=\"{ident}\"{st}>{lbl}</button>\n"));
        }
        GuiWidgetKind::TextEdit => {
            let st = inline_style(node, "padding:6px");
            let val = if php_mode {
                format!(" value=\"<?= htmlspecialchars($_POST['{ident}'] ?? '') ?>\"")
            } else {
                String::new()
            };
            out.push_str(&format!("{pad}<input type=\"text\" name=\"{ident}\" placeholder=\"{lbl}\"{val}{st} />\n"));
        }
        GuiWidgetKind::Checkbox => {
            let st = inline_style(node, "");
            out.push_str(&format!("{pad}<label{st}><input type=\"checkbox\" name=\"{ident}\" /> {lbl}</label>\n"));
        }
        GuiWidgetKind::Slider { min, max, value } => {
            out.push_str(&format!(
                "{pad}<label>{lbl}: <input type=\"range\" name=\"{ident}\" min=\"{min:.1}\" max=\"{max:.1}\" value=\"{value:.1}\" /></label>\n"
            ));
        }
        GuiWidgetKind::Table { headers, rows } => {
            let st = inline_style(node, "border-collapse:collapse;width:100%");
            out.push_str(&format!("{pad}<table{st}>\n{pad}  <thead><tr>"));
            for h in headers {
                out.push_str(&format!("<th>{}</th>", escape_html(h)));
            }
            out.push_str("</tr></thead>\n");
            out.push_str(&format!("{pad}  <tbody>\n"));
            for r in rows {
                out.push_str(&format!("{pad}    <tr>"));
                for cell in r {
                    out.push_str(&format!("<td>{}</td>", escape_html(cell)));
                }
                out.push_str("</tr>\n");
            }
            out.push_str(&format!("{pad}  </tbody>\n{pad}</table>\n"));
        }
        GuiWidgetKind::Separator => {
            out.push_str(&format!("{pad}<hr />\n"));
        }
        GuiWidgetKind::Image { src } => {
            let src_esc = if src.trim().is_empty() { "image.png".to_string() } else { escape_html(src) };
            out.push_str(&format!("{pad}<img src=\"{src_esc}\" alt=\"{lbl}\" />\n"));
        }
    }
}

pub fn generate_html(root: &GuiNode) -> String {
    let mut out = String::from("<section class=\"codecraft-gui\">\n");
    emit_html(root, 2, false, &mut out);
    out.push_str("</section>\n");
    out
}

pub fn generate_php_cgi(root: &GuiNode) -> String {
    let action = if root.extra_attr.trim().is_empty() {
        "".to_string()
    } else {
        escape_html(root.extra_attr.trim())
    };
    let mut out = String::new();
    out.push_str("<?php\n// CodeCraft PHP/CGI Handler\n$fields = [];\nif ($_SERVER['REQUEST_METHOD'] === 'POST') {\n    foreach ($_POST as $name => $value) {\n        $fields[htmlspecialchars((string)$name, ENT_QUOTES, 'UTF-8')] = is_array($value)\n            ? array_map(fn($v) => htmlspecialchars((string)$v, ENT_QUOTES, 'UTF-8'), $value)\n            : htmlspecialchars((string)$value, ENT_QUOTES, 'UTF-8');\n    }\n}\n?>\n");
    out.push_str(&format!("<form method=\"post\" action=\"{action}\" class=\"codecraft-gui\">\n"));
    emit_html(root, 2, true, &mut out);
    out.push_str("</form>\n");
    out
}
