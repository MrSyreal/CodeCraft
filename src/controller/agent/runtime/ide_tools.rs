use crate::model::SidebarMode;
use crate::gui_designer::{apply_marked_block, GuiTarget, GuiTemplate, GuiWidgetKind};
use crate::editor::EditorTab;
use crate::model::{BottomTab, CodeCraftModel};
use std::path::Path;

fn parse_target(name: &str) -> Option<GuiTarget> {
    match name.trim().to_ascii_lowercase().as_str() {
        "rust" | "egui" | "rust_egui" => Some(GuiTarget::RustEgui),
        "html" | "css" | "html_css" | "web" => Some(GuiTarget::HtmlCss),
        "react" | "tsx" | "jsx" | "react_tsx" => Some(GuiTarget::ReactTsx),
        "vue" | "sfc" | "vue_sfc" => Some(GuiTarget::VueSfc),
        "php" | "cgi" | "php_cgi" => Some(GuiTarget::PhpCgi),
        "python" | "py" | "tk" | "tkinter" => Some(GuiTarget::PythonTk),
        "cpp" | "c++" | "imgui" | "cpp_imgui" => Some(GuiTarget::CppImGui),
        "flutter" | "dart" => Some(GuiTarget::FlutterDart),
        "swift" | "swiftui" => Some(GuiTarget::SwiftUi),
        "kotlin" | "compose" | "jetpack" => Some(GuiTarget::KotlinCompose),
        "csharp" | "c#" | "wpf" | "xaml" => Some(GuiTarget::CSharpWpf),
        "qt" | "qml" => Some(GuiTarget::QtQml),
        "go" | "fyne" => Some(GuiTarget::GoFyne),
        "rtf" | "word" | "doc" => Some(GuiTarget::DocRtf),
        _ => None,
    }
}

fn parse_widget_kind(name: &str) -> Option<GuiWidgetKind> {
    match name.trim().to_ascii_lowercase().as_str() {
        "row" | "horizontal" => Some(GuiWidgetKind::Horizontal),
        "col" | "column" | "vertical" => Some(GuiWidgetKind::Vertical),
        "heading" | "h1" | "title" => Some(GuiWidgetKind::Heading),
        "label" | "text" => Some(GuiWidgetKind::Label),
        "button" | "btn" => Some(GuiWidgetKind::Button),
        "input" | "textedit" | "textfield" => Some(GuiWidgetKind::TextEdit),
        "checkbox" | "check" => Some(GuiWidgetKind::Checkbox),
        "slider" | "range" => Some(GuiWidgetKind::Slider { min: 0.0, max: 100.0, value: 50.0 }),
        "table" => Some(GuiWidgetKind::Table {
            headers: vec!["Col 1".into(), "Col 2".into()],
            rows: vec![vec!["A1".into(), "B1".into()]],
        }),
        "separator" | "divider" => Some(GuiWidgetKind::Separator),
        "image" | "img" => Some(GuiWidgetKind::Image { src: "logo.png".into() }),
        _ => None,
    }
}

pub(super) fn handle_gui_tree_mutate(m: &mut CodeCraftModel, args: &serde_json::Value) -> String {
    m.show_bottom_panel = true;
    m.bottom_tab = BottomTab::GuiDesigner;

    if let Some(tgt_name) = args["target"].as_str() {
        if let Some(tgt) = parse_target(tgt_name) {
            m.gui_designer.target = tgt;
        }
    }

    let op = args["op"].as_str().unwrap_or("add_widget");
    match op {
        "reset" | "clear" => {
            m.gui_designer.reset();
            "GUI-Designer auf leeres Fenster zurückgesetzt.".into()
        }
        "set_target" => format!("GUI-Designer Ziel auf {} gesetzt.", m.gui_designer.target.label()),
        "load_template" => {
            let tpl = match args["template"].as_str().unwrap_or("starter").to_ascii_lowercase().as_str() {
                "login" | "login_card" => GuiTemplate::LoginCard,
                "table" | "data_table" => GuiTemplate::DataTable,
                "contact" | "contact_form" => GuiTemplate::ContactForm,
                "doc" | "document" | "report" => GuiTemplate::DocumentReport,
                _ => GuiTemplate::Starter,
            };
            m.gui_designer.load_template(tpl);
            format!("Vorlage {:?} im GUI-Designer geladen (Target: {}).", tpl, m.gui_designer.target.label())
        }
        "set_json" => {
            let json_str = if let Some(s) = args["json"].as_str() {
                s.to_string()
            } else if !args["json"].is_null() {
                serde_json::to_string_pretty(&args["json"]).unwrap_or_default()
            } else {
                return "FEHLER: Parameter 'json' fehlt für gui_tree_mutate(set_json).".into();
            };
            m.gui_designer.json_draft = json_str;
            match m.gui_designer.load_from_json() {
                Ok(()) => format!("GUI-Layout aus JSON geladen (Target: {}).", m.gui_designer.target.label()),
                Err(e) => format!("FEHLER beim Laden des GUI-JSON: {e}"),
            }
        }
        "add_widget" => {
            let kind_str = args["kind"].as_str().unwrap_or("button");
            if kind_str.eq_ignore_ascii_case("card") {
                m.gui_designer.add_card_preset();
            } else if let Some(kind) = parse_widget_kind(kind_str) {
                m.gui_designer.add_widget(kind);
            } else {
                return format!("FEHLER: Unbekannter Widget-Typ '{kind_str}'.");
            }
            if let Some(lbl) = args["label"].as_str() {
                let sel = m.gui_designer.selected_id;
                if let Some(node) = m.gui_designer.root.find_mut(sel) {
                    node.label = lbl.to_string();
                }
            }
            m.gui_designer.sync_json_draft();
            format!("Widget '{}' hinzugefügt (ID #{}).", kind_str, m.gui_designer.selected_id)
        }
        "insert_into_active_tab" => {
            let tag = crate::ui::settings::live::gui_designer_marker_tag();
            let block = m.gui_designer.generated_code();
            let tgt = m.gui_designer.target;
            if let Some(tab) = m.tabs.get_mut(m.active_tab) {
                tab.content = apply_marked_block(&tab.content, &block, tgt, &tag);
                tab.sync_rope();
                tab.dirty = true;
                format!("GUI-Code ({}) in aktiven Tab '{}' eingefügt.", tgt.label(), tab.title)
            } else {
                "FEHLER: Kein aktiver Editor-Tab geöffnet.".into()
            }
        }
        _ => format!("FEHLER: Unbekannte gui_tree_mutate-Operation '{op}'."),
    }
}

pub(super) fn handle_ide_action(m: &mut CodeCraftModel, ws: &Path, args: &serde_json::Value) -> String {
    let action = args["action"].as_str().unwrap_or("");
    match action {
        "open_file" => {
            let rel = args["path"].as_str().unwrap_or("");
            if rel.is_empty() {
                return "FEHLER: Parameter 'path' fehlt.".into();
            }
            let target = ws.join(rel);
            let line = args["line"].as_u64().map(|n| n.max(1) as usize).unwrap_or(1);
            if let Some(idx) = m.tabs.iter().position(|t| t.path.as_deref() == Some(target.as_path())) {
                m.active_tab = idx;
                m.editor_cursor_line = line;
                return format!("Zu geöffnetem Tab '{}' gewechselt (Zeile {}).", rel, line);
            }
            match EditorTab::from_file(target) {
                Ok(tab) => {
                    m.tabs.push(tab);
                    m.active_tab = m.tabs.len().saturating_sub(1);
                    m.editor_cursor_line = line;
                    format!("Datei '{}' im Editor geöffnet (Zeile {}).", rel, line)
                }
                Err(e) => format!("FEHLER beim Öffnen von '{}': {e}", rel),
            }
        }
        "switch_bottom_tab" => {
            let tab_name = args["tab"].as_str().unwrap_or("terminal");
            m.show_bottom_panel = true;
            m.bottom_tab = match tab_name.to_ascii_lowercase().as_str() {
                "problems" | "probleme" => BottomTab::Problems,
                "output" | "ausgabe" => BottomTab::Output,
                "debug" | "debug_console" => BottomTab::DebugConsole,
                "ports" => BottomTab::Ports,
                "references" | "referenzen" => BottomTab::References,
                "simulator" => BottomTab::Simulator,
                "gui" | "gui_designer" => BottomTab::GuiDesigner,
                "browser" => BottomTab::Browser,
                _ => BottomTab::Terminal,
            };
            format!("Bottom-Panel auf '{tab_name}' umgeschaltet.")
        }
        "preview_html" => {
            let html = args["html"].as_str().unwrap_or("");
            let url = args["url"].as_str().unwrap_or("preview://agent");
            m.browser.load_local_html(url, html);
            m.show_bottom_panel = true;
            m.bottom_tab = BottomTab::Browser;
            format!("HTML-Vorschau im integrierten Browser geladen ({url}).")
        }
        "switch_sidebar" => {
            let view = args["view"].as_str().unwrap_or("explorer");
            m.show_left_sidebar = true;
            m.sidebar_mode = match view.to_ascii_lowercase().as_str() {
                "search" | "suche" => SidebarMode::Search,
                "git" | "scm" => SidebarMode::Git,
                "debug" => SidebarMode::Debug,
                "testing" | "tests" => SidebarMode::Testing,
                "database" | "db" | "datenbank" => SidebarMode::Database,
                "extensions" | "plugins" => SidebarMode::Extensions,
                _ => SidebarMode::Explorer,
            };
            format!("Seitenleiste auf '{view}' umgeschaltet.")
        }
        "open_window" => {
            let win = args["window"].as_str().unwrap_or("qa");
            match win.to_ascii_lowercase().as_str() {
                "qa" | "workspace_qa" | "worktree" => {
                    m.show_workspace_qa = true;
                    "Projekt-QA & Worktree-Center geöffnet.".into()
                }
                "database" | "db" | "db_studio" => {
                    m.show_left_sidebar = true;
                    m.sidebar_mode = SidebarMode::Database;
                    m.db_state.detached = true;
                    "Datenbank-Studio als Fenster geöffnet.".into()
                }
                _ => format!("FEHLER: Unbekanntes Fenster '{win}' (erlaubt: qa, database)."),
            }
        }
        "toggle_learning_mode" => {
            let enabled = args["enabled"].as_bool().unwrap_or(!m.learning_mode);
            m.learning_mode = enabled;
            format!("Lern-Modus ist jetzt {}.", if enabled { "AKTIV" } else { "AUS" })
        }
        _ => format!("FEHLER: Unbekannte ide_action '{action}'."),
    }
}
