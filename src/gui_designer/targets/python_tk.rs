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

