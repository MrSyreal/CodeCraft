use super::{escape_quoted, sanitize_ident};
use crate::gui_designer::model::{GuiNode, GuiWidgetKind};

/// Erzeugt ein PowerShell-Skript mit WinForms: `New-CodeCraftForm` liefert ein Form mit allen Controls.
pub(super) fn generate_winforms(root: &GuiNode) -> String {
    let mut out = String::from(
        "# CodeCraft PowerShell (WinForms) GUI\nAdd-Type -AssemblyName System.Windows.Forms\nAdd-Type -AssemblyName System.Drawing\n\nfunction New-CodeCraftForm {\n    $form = New-Object System.Windows.Forms.Form\n    $form.Text = 'CodeCraft'\n    $form.AutoSize = $true\n    $flow = New-Object System.Windows.Forms.FlowLayoutPanel\n    $flow.FlowDirection = 'TopDown'\n    $flow.AutoSize = $true\n    $form.Controls.Add($flow)\n",
    );
    let mut counter = 0usize;
    emit(root, "$flow", &mut counter, &mut out);
    out.push_str("    return $form\n}\n");
    out
}

fn emit(node: &GuiNode, parent: &str, counter: &mut usize, out: &mut String) {
    *counter += 1;
    let var = format!("${}_{}", sanitize_ident(&node.var_name, "w"), counter);
    let label = escape_quoted(&node.label);
    let pad = "    ";

    match &node.kind {
        GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal => {
            let dir = if matches!(node.kind, GuiWidgetKind::Vertical) { "TopDown" } else { "LeftToRight" };
            out.push_str(&format!("{pad}{var} = New-Object System.Windows.Forms.FlowLayoutPanel\n"));
            out.push_str(&format!("{pad}{var}.FlowDirection = '{dir}'\n"));
            out.push_str(&format!("{pad}{var}.AutoSize = $true\n"));
            out.push_str(&format!("{pad}{parent}.Controls.Add({var})\n"));
            for c in &node.children {
                emit(c, var.as_str(), counter, out);
            }
        }
        other => {
            let (class, setup) = match other {
                GuiWidgetKind::Heading => ("Label", format!("{var}.Text = '{label}'; {var}.Font = New-Object System.Drawing.Font('Segoe UI', 14, [System.Drawing.FontStyle]::Bold)")),
                GuiWidgetKind::Label => ("Label", format!("{var}.Text = '{label}'")),
                GuiWidgetKind::Button => ("Button", format!("{var}.Text = '{label}'; {var}.AutoSize = $true")),
                GuiWidgetKind::TextEdit => ("TextBox", format!("{var}.Width = 240")),
                GuiWidgetKind::Checkbox => ("CheckBox", format!("{var}.Text = '{label}'; {var}.AutoSize = $true")),
                GuiWidgetKind::Slider { min, max, value } => (
                    "TrackBar",
                    format!("{var}.Minimum = {}; {var}.Maximum = {}; {var}.Value = {}", *min as i32, *max as i32, *value as i32),
                ),
                GuiWidgetKind::Separator => ("Label", format!("{var}.BorderStyle = 'Fixed3D'; {var}.Height = 2; {var}.Width = 300")),
                GuiWidgetKind::Image { src } => ("PictureBox", format!("{var}.ImageLocation = '{}'; {var}.SizeMode = 'Zoom'", escape_quoted(src))),
                GuiWidgetKind::Table { headers, rows } => {
                    let cols: Vec<String> = headers.iter().map(|h| format!("'{}'", escape_quoted(h))).collect();
                    let mut s = format!("{var}.View = 'Details'; {var}.FullRowSelect = $true; ");
                    for h in &cols {
                        s.push_str(&format!("[void]{var}.Columns.Add({h}); "));
                    }
                    for r in rows {
                        let cells: Vec<String> = r.iter().map(|c| format!("'{}'", escape_quoted(c))).collect();
                        s.push_str(&format!("[void]{var}.Items.Add((New-Object System.Windows.Forms.ListViewItem(@({})))); ", cells.join(", ")));
                    }
                    ("ListView", s)
                }
                _ => ("Panel", String::new()),
            };
            out.push_str(&format!("{pad}{var} = New-Object System.Windows.Forms.{class}\n"));
            if !setup.is_empty() {
                out.push_str(&format!("{pad}{setup}\n"));
            }
            out.push_str(&format!("{pad}{parent}.Controls.Add({var})\n"));
        }
    }
}
