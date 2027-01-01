use super::{escape_quoted, sanitize_ident};
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

/// Erzeugt eine DOM-Funktion `buildUi(parent)`, die das Layout in ein Element einhängt.
/// `typescript = true` ergänzt Typannotationen.
pub(super) fn generate_dom(root: &GuiNode, typescript: bool) -> String {
    let sig = if typescript {
        "export function buildUi(parent: HTMLElement): HTMLElement {\n"
    } else {
        "export function buildUi(parent) {\n"
    };
    let mut out = String::from("// CodeCraft DOM GUI\n");
    out.push_str(concat!(
        "function buildTable(el, headers, rows) {\n",
        "  const t = document.createElement('table');\n",
        "  const head = t.insertRow();\n",
        "  headers.forEach(h => { const c = document.createElement('th'); c.textContent = h; head.appendChild(c); });\n",
        "  rows.forEach(r => { const row = t.insertRow(); r.forEach(v => { row.insertCell().textContent = v; }); });\n",
        "  el.appendChild(t);\n}\n\n",
    ));
    out.push_str(sig);
    let mut counter = 0usize;
    emit(root, "parent", &mut counter, 1, typescript, &mut out);
    out.push_str("  return parent;\n}\n");
    out
}

fn emit(node: &GuiNode, parent: &str, counter: &mut usize, depth: usize, ts: bool, out: &mut String) {
    let pad = "  ".repeat(depth);
    *counter += 1;
    let var = format!("{}_{}", sanitize_ident(&node.var_name, "w"), counter);
    let label = escape_quoted(&node.label);
    let ty = |t: &str| if ts { format!(": {t}") } else { String::new() };

    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let dir = if matches!(node.kind, GuiWidgetKind::Vertical) { "column" } else { "row" };
            out.push_str(&format!("{pad}const {var}{} = document.createElement('div');\n", ty("HTMLElement")));
            out.push_str(&format!("{pad}{var}.style.display = 'flex';\n"));
            out.push_str(&format!("{pad}{var}.style.flexDirection = '{dir}';\n"));
            out.push_str(&format!("{pad}{parent}.appendChild({var});\n"));
            for c in &node.children {
                emit(c, &var, counter, depth, ts, out);
            }
        }
        other => {
            let (tag, setup) = match other {
                GuiWidgetKind::Heading => ("h2", format!("{var}.textContent = '{label}';")),
                GuiWidgetKind::Label => ("span", format!("{var}.textContent = '{label}';")),
                GuiWidgetKind::Button => ("button", format!("{var}.textContent = '{label}';")),
                GuiWidgetKind::TextEdit => ("input", format!("{var}.type = 'text'; {var}.placeholder = '{label}';")),
                GuiWidgetKind::Checkbox => ("input", format!("{var}.type = 'checkbox'; {var}.title = '{label}';")),
                GuiWidgetKind::Slider { min, max, value } => (
                    "input",
                    format!(
                        "{var}.type = 'range'; {var}.min = '{}'; {var}.max = '{}'; {var}.value = '{}';",
                        *min as i32, *max as i32, *value as i32
                    ),
                ),
                GuiWidgetKind::Separator => ("hr", String::new()),
                GuiWidgetKind::Image { src } => ("img", format!("{var}.src = '{}';", escape_quoted(src))),
                GuiWidgetKind::Table { headers, rows } => {
                    let hdr: Vec<String> = headers.iter().map(|h| format!("'{}'", escape_quoted(h))).collect();
                    let data: Vec<String> = rows
                        .iter()
                        .map(|r| {
                            let cells: Vec<String> = r.iter().map(|c| format!("'{}'", escape_quoted(c))).collect();
                            format!("[{}]", cells.join(", "))
                        })
                        .collect();
                    (
                        "table",
                        format!(
                            "buildTable({var}, [{}], [{}]);",
                            hdr.join(", "),
                            data.join(", ")
                        ),
                    )
                }
                _ => ("div", String::new()),
            };
            out.push_str(&format!("{pad}const {var}{} = document.createElement('{tag}');\n", ty("HTMLElement")));
            if !setup.is_empty() {
                out.push_str(&format!("{pad}{setup}\n"));
            }
            out.push_str(&format!("{pad}{parent}.appendChild({var});\n"));
        }
    }
}
