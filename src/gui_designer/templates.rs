use std::collections::HashSet;
use super::model::{GuiNode, GuiStyle, GuiTarget, GuiWidgetKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiTemplate {
    Starter,
    LoginCard,
    DataTable,
    ContactForm,
    DocumentReport,
}

impl GuiTemplate {
    pub const ALL: [GuiTemplate; 5] = [
        GuiTemplate::Starter,
        GuiTemplate::LoginCard,
        GuiTemplate::DataTable,
        GuiTemplate::ContactForm,
        GuiTemplate::DocumentReport,
    ];

    pub fn locale_key(self) -> &'static str {
        match self {
            GuiTemplate::Starter => "gui_designer.tpl.starter",
            GuiTemplate::LoginCard => "gui_designer.tpl.login",
            GuiTemplate::DataTable => "gui_designer.tpl.table",
            GuiTemplate::ContactForm => "gui_designer.tpl.contact",
            GuiTemplate::DocumentReport => "gui_designer.tpl.document",
        }
    }

    pub fn build(self) -> GuiNode {
        match self {
            GuiTemplate::Starter => starter_layout(),
            GuiTemplate::LoginCard => login_layout(),
            GuiTemplate::DataTable => table_layout(),
            GuiTemplate::ContactForm => contact_layout(),
            GuiTemplate::DocumentReport => document_layout(),
        }
    }
}

pub fn starter_layout() -> GuiNode {
    let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Root Panel", "root");
    root.children.push(GuiNode::new(2, GuiWidgetKind::Heading, "CodeCraft GUI Designer", "lbl_title"));
    let mut row = GuiNode::new(3, GuiWidgetKind::Horizontal, "Action Row", "row_actions");
    row.children.push(GuiNode::new(4, GuiWidgetKind::TextEdit, "Type here...", "input_text"));
    row.children.push(GuiNode::new(5, GuiWidgetKind::Button, "Run Action", "btn_run"));
    root.children.push(row);
    root.children.push(GuiNode::new(6, GuiWidgetKind::Checkbox, "Enable feature", "chk_enabled"));
    root.children.push(GuiNode::new(
        7,
        GuiWidgetKind::Slider { min: 0.0, max: 100.0, value: 42.0 },
        "Threshold",
        "val_threshold",
    ));
    root
}

fn login_layout() -> GuiNode {
    let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Login Card", "login_root");
    root.style = GuiStyle { padding: 12.0, border_color: "#3b82f6".into(), ..Default::default() };
    let mut h = GuiNode::new(2, GuiWidgetKind::Heading, "Sign In", "hdr_login");
    h.style = GuiStyle { font_size: 20.0, bold: true, text_color: "#60a5fa".into(), ..Default::default() };
    root.children.push(h);
    root.children.push(GuiNode::new(3, GuiWidgetKind::TextEdit, "Username / E-Mail", "user_name"));
    root.children.push(GuiNode::new(4, GuiWidgetKind::TextEdit, "Password", "user_pass"));
    root.children.push(GuiNode::new(5, GuiWidgetKind::Checkbox, "Remember me", "chk_remember"));
    let mut btn = GuiNode::new(6, GuiWidgetKind::Button, "Login", "btn_login");
    btn.style = GuiStyle { bg_color: "#2563eb".into(), text_color: "#ffffff".into(), bold: true, ..Default::default() };
    root.children.push(btn);
    root
}

fn table_layout() -> GuiNode {
    let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Dashboard", "dash_root");
    root.children.push(GuiNode::new(2, GuiWidgetKind::Heading, "Project Overview", "hdr_dash"));
    let mut bar = GuiNode::new(3, GuiWidgetKind::Horizontal, "Toolbar", "row_filter");
    bar.children.push(GuiNode::new(4, GuiWidgetKind::TextEdit, "Filter items...", "filter_query"));
    bar.children.push(GuiNode::new(5, GuiWidgetKind::Button, "Export", "btn_export"));
    root.children.push(bar);
    root.children.push(GuiNode::new(6, GuiWidgetKind::Separator, "Divider", "sep_1"));
    root.children.push(GuiNode::new(
        7,
        GuiWidgetKind::Table {
            headers: vec!["ID".into(), "Name".into(), "Status".into()],
            rows: vec![
                vec!["101".into(), "Core Engine".into(), "Ready".into()],
                vec!["102".into(), "GUI Designer".into(), "Active".into()],
            ],
        },
        "Items Table",
        "tbl_items",
    ));
    root
}

fn contact_layout() -> GuiNode {
    let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Contact Form", "contact_form");
    root.extra_attr = "/submit.php".into();
    root.children.push(GuiNode::new(2, GuiWidgetKind::Heading, "Contact Us", "hdr_contact"));
    root.children.push(GuiNode::new(3, GuiWidgetKind::TextEdit, "Your Name", "field_name"));
    root.children.push(GuiNode::new(4, GuiWidgetKind::TextEdit, "E-Mail Address", "field_email"));
    root.children.push(GuiNode::new(5, GuiWidgetKind::TextEdit, "Message", "field_message"));
    root.children.push(GuiNode::new(6, GuiWidgetKind::Checkbox, "Accept privacy policy", "chk_privacy"));
    root.children.push(GuiNode::new(7, GuiWidgetKind::Button, "Send Message", "btn_send"));
    root
}

fn document_layout() -> GuiNode {
    let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Report Document", "doc_root");
    let mut title = GuiNode::new(2, GuiWidgetKind::Heading, "Monthly Status Report", "doc_title");
    title.style = GuiStyle { font_size: 22.0, bold: true, text_color: "#1e3a8a".into(), ..Default::default() };
    root.children.push(title);
    root.children.push(GuiNode::new(
        3,
        GuiWidgetKind::Label,
        "Summary of milestones, metrics and upcoming tasks.",
        "doc_intro",
    ));
    root.children.push(GuiNode::new(4, GuiWidgetKind::Separator, "Section Break", "sep_doc"));
    root.children.push(GuiNode::new(
        5,
        GuiWidgetKind::Table {
            headers: vec!["Milestone".into(), "Owner".into(), "Progress".into()],
            rows: vec![
                vec!["v0.2.6 GUI Designer".into(), "Team".into(), "90%".into()],
                vec!["v0.2.7 Two-Way Sync".into(), "Team".into(), "Planned".into()],
            ],
        },
        "Milestone Table",
        "tbl_milestones",
    ));
    root
}

fn collect_stats(
    node: &GuiNode,
    vars: &mut HashSet<String>,
    dup_vars: &mut bool,
    empty_container: &mut bool,
    has_input: &mut bool,
    has_button: &mut bool,
    empty_table: &mut bool,
) {
    if !node.var_name.trim().is_empty() && !vars.insert(node.var_name.trim().to_string()) {
        *dup_vars = true;
    }
    if node.kind.is_container() && node.children.is_empty() {
        *empty_container = true;
    }
    match &node.kind {
        GuiWidgetKind::TextEdit | GuiWidgetKind::Checkbox | GuiWidgetKind::Slider { .. } => *has_input = true,
        GuiWidgetKind::Button => *has_button = true,
        GuiWidgetKind::Table { headers, rows } if headers.is_empty() || rows.is_empty() => *empty_table = true,
        _ => {}
    }
    for c in &node.children {
        collect_stats(c, vars, dup_vars, empty_container, has_input, has_button, empty_table);
    }
}

pub fn suggest_improvements(root: &GuiNode, target: GuiTarget, is_de: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut vars = HashSet::new();
    let (mut dup_vars, mut empty_container, mut has_input, mut has_button, mut empty_table) =
        (false, false, false, false, false);
    collect_stats(root, &mut vars, &mut dup_vars, &mut empty_container, &mut has_input, &mut has_button, &mut empty_table);

    if has_input && !has_button && target != GuiTarget::DocRtf {
        out.push(if is_de {
            "Eingabefelder erkannt, aber noch kein Button zum Absenden/Ausführen."
        } else {
            "Input fields detected, but no submit/action button yet."
        }.into());
    }
    if dup_vars {
        out.push(if is_de {
            "Doppelte Variablennamen gefunden — eindeutige Namen vermeiden Code-Konflikte."
        } else {
            "Duplicate variable names found — unique names avoid code conflicts."
        }.into());
    }
    if empty_container {
        out.push(if is_de {
            "Leerer Zeilen-/Spalten-Container vorhanden — Widgets hinzufügen oder entfernen."
        } else {
            "Empty row/column container present — add widgets or remove it."
        }.into());
    }
    if empty_table {
        out.push(if is_de {
            "Tabelle hat leere Kopf- oder Datenzeilen."
        } else {
            "Table has empty headers or rows."
        }.into());
    }
    if target == GuiTarget::PhpCgi && root.extra_attr.trim().is_empty() {
        out.push(if is_de {
            "Tipp für PHP/CGI: Setze im Root-Knoten (Tab ⚡) einen action-Pfad (z. B. /submit.php)."
        } else {
            "Tip for PHP/CGI: Set an action path on the root node (⚡ tab), e.g. /submit.php."
        }.into());
    }
    if target == GuiTarget::DocRtf && has_button {
        out.push(if is_de {
            "Hinweis für Word/RTF: Buttons werden im Dokument als hervorgehobener Hinweis-Block exportiert."
        } else {
            "Note for Word/RTF: Buttons are exported as highlighted callout blocks in documents."
        }.into());
    }
    out
}
