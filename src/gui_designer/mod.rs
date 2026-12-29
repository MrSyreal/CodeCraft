pub mod model;
pub mod targets;
pub mod templates;

pub use model::{parse_hex_color, GuiNode, GuiTarget, GuiWidgetKind};
pub use targets::{apply_marked_block, generate_marked_block};
pub use templates::{suggest_improvements, GuiTemplate};

pub struct GuiDesignerState {
    pub root: GuiNode,
    pub selected_id: u64,
    pub next_id: u64,
    pub target: GuiTarget,
    pub toolbox_detached: bool,
    pub inspector_detached: bool,
    pub inspector_tab: u8,
    pub show_json: bool,
    pub json_draft: String,
    pub status_hint: String,
}

impl Default for GuiDesignerState {
    fn default() -> Self {
        let root = templates::starter_layout();
        let next_id = root.max_id() + 1;
        Self {
            selected_id: root.id,
            next_id,
            root,
            target: GuiTarget::RustEgui,
            toolbox_detached: false,
            inspector_detached: false,
            inspector_tab: 0,
            show_json: false,
            json_draft: String::new(),
            status_hint: String::new(),
        }
    }
}

impl GuiDesignerState {
    pub fn add_widget(&mut self, kind: GuiWidgetKind) {
        let id = self.next_id;
        self.next_id += 1;
        let label = format!("{} {}", kind.display_name(), id);
        let var_name = format!("{}_{}", kind.display_name().to_ascii_lowercase(), id);
        let node = GuiNode::new(id, kind, label, var_name);

        let target_is_container = self
            .root
            .find(self.selected_id)
            .is_some_and(|n| n.kind.is_container());
        if target_is_container {
            if let Some(parent) = self.root.find_mut(self.selected_id) {
                parent.children.push(node);
            }
        } else {
            self.root.children.push(node);
        }
        self.selected_id = id;
        self.sync_json_draft();
    }

    pub fn delete_selected(&mut self) {
        if self.selected_id == self.root.id {
            return;
        }
        if self.root.remove_child_recursive(self.selected_id) {
            self.selected_id = self.root.id;
            self.sync_json_draft();
        }
    }

    pub fn move_selected(&mut self, delta: isize) {
        if self.selected_id != self.root.id && self.root.move_child_recursive(self.selected_id, delta) {
            self.sync_json_draft();
        }
    }

    pub fn load_template(&mut self, tpl: GuiTemplate) {
        self.root = tpl.build();
        self.selected_id = self.root.id;
        self.next_id = self.root.max_id() + 1;
        self.sync_json_draft();
    }

    pub fn reset(&mut self) {
        let tgt = self.target;
        *self = Self::default();
        self.target = tgt;
    }

    pub fn sync_json_draft(&mut self) {
        self.json_draft = serde_json::to_string_pretty(&self.root).unwrap_or_default();
    }

    pub fn load_from_json(&mut self) -> Result<(), String> {
        let parsed: GuiNode = serde_json::from_str(&self.json_draft)
            .map_err(|e| format!("JSON-Fehler: {e}"))?;
        self.next_id = parsed.max_id() + 1;
        self.selected_id = parsed.id;
        self.root = parsed;
        Ok(())
    }

    pub fn generated_code(&self) -> String {
        let wrap = crate::ui::settings::live::gui_designer_wrap_fn();
        let tag = crate::ui::settings::live::gui_designer_marker_tag();
        generate_marked_block(&self.root, self.target, wrap, &tag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_all_six_language_targets() {
        let mut state = GuiDesignerState::default();
        state.load_template(GuiTemplate::DataTable);
        for target in GuiTarget::ALL {
            let code = generate_marked_block(&state.root, target, true, "CODECRAFT-GUI");
            assert!(!code.trim().is_empty(), "Leerer Output für {:?}", target);
        }
        let html = generate_marked_block(&state.root, GuiTarget::HtmlCss, true, "CODECRAFT-GUI");
        assert!(html.contains("<table") && html.contains("<!-- BEGIN CODECRAFT-GUI -->"));
        let php = generate_marked_block(&state.root, GuiTarget::PhpCgi, true, "CODECRAFT-GUI");
        assert!(php.contains("<?php") && php.contains("<form method=\"post\""));
        let py = generate_marked_block(&state.root, GuiTarget::PythonTk, true, "CODECRAFT-GUI");
        assert!(py.contains("import tkinter as tk") && py.contains("# BEGIN CODECRAFT-GUI"));
        let cpp = generate_marked_block(&state.root, GuiTarget::CppImGui, true, "CODECRAFT-GUI");
        assert!(cpp.contains("ImGui::BeginTable"));
        let rtf = generate_marked_block(&state.root, GuiTarget::DocRtf, true, "CODECRAFT-GUI");
        assert!(rtf.starts_with("{\\rtf1"));
    }

    #[test]
    fn replaces_existing_marked_block_in_place() {
        let initial = "fn before() {}\n\n// BEGIN CODECRAFT-GUI\n// old\n// END CODECRAFT-GUI\n\nfn after() {}\n";
        let state = GuiDesignerState::default();
        let block = generate_marked_block(&state.root, GuiTarget::RustEgui, true, "CODECRAFT-GUI");
        let updated = apply_marked_block(initial, &block, GuiTarget::RustEgui, "CODECRAFT-GUI");
        assert!(updated.contains("fn before() {}") && updated.contains("fn after() {}"));
        assert!(!updated.contains("// old"));
        assert_eq!(updated.matches("// BEGIN CODECRAFT-GUI").count(), 1);
    }

    #[test]
    fn templates_and_suggestions_work() {
        let mut state = GuiDesignerState::default();
        for tpl in GuiTemplate::ALL {
            state.load_template(tpl);
            assert!(!state.root.children.is_empty());
        }
        let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Form", "f");
        root.children.push(GuiNode::new(2, GuiWidgetKind::TextEdit, "Mail", "same_var"));
        root.children.push(GuiNode::new(3, GuiWidgetKind::Label, "Info", "same_var"));
        let tips = suggest_improvements(&root, GuiTarget::PhpCgi, true);
        assert!(tips.len() >= 3);
    }

    #[test]
    fn add_move_delete_and_json_roundtrip() {
        let mut state = GuiDesignerState::default();
        let root_id = state.root.id;
        state.selected_id = root_id;
        state.delete_selected();
        assert_eq!(state.root.id, root_id);

        state.add_widget(GuiWidgetKind::Button);
        state.move_selected(-1);
        state.sync_json_draft();
        let expected = state.root.clone();
        state.reset();
        state.json_draft = serde_json::to_string_pretty(&expected).unwrap();
        state.load_from_json().unwrap();
        assert_eq!(state.root, expected);
    }

    #[test]
    fn invalid_json_and_hex_color_parser() {
        let mut state = GuiDesignerState::default();
        let snap = state.root.clone();
        state.json_draft = "{ broken".into();
        assert!(state.load_from_json().is_err());
        assert_eq!(state.root, snap);
        assert_eq!(parse_hex_color("#2563eb"), Some([37, 99, 235]));
        assert_eq!(parse_hex_color("invalid"), None);
    }
}
