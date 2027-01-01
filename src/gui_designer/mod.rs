pub mod model;
pub mod sync;
pub mod targets;
pub mod templates;

pub use model::{parse_hex_color, GuiNode, GuiStyle, GuiTarget, GuiWidgetKind};
pub use targets::{apply_marked_block, generate_marked_block};
pub use templates::{suggest_improvements, GuiTemplate};

const MAX_HISTORY: usize = 40;

pub struct GuiDesignerState {
    pub root: GuiNode,
    pub selected_id: u64,
    pub next_id: u64,
    pub target: GuiTarget,
    pub custom_lang: String,
    pub toolbox_groups: u8,
    pub toolbox_vertical: bool,
    pub toolbox_detached: bool,
    pub preview_detached: bool,
    pub auto_sync_editor: bool,
    pub last_editor_tab_key: String,
    pub last_synced_fingerprint: String,
    pub inspector_detached: bool,
    pub inspector_hidden: bool,
    pub inspector_width: f32,
    pub tree_detached: bool,
    pub tree_hidden: bool,
    pub tree_width: f32,
    pub tree_filter: String,
    pub viewport_preset: u8,
    pub live_edit: bool,
    pub editing_id: Option<u64>,
    pub drag_source_id: Option<u64>,
    pub auto_reload_browser: bool,
    pub inspector_tab: u8,
    pub show_json: bool,
    pub json_draft: String,
    pub status_hint: String,
    undo_stack: Vec<GuiNode>,
    redo_stack: Vec<GuiNode>,
}

impl Default for GuiDesignerState {
    fn default() -> Self {
        let root = GuiNode::new(1, GuiWidgetKind::Vertical, "Root Panel", "root_panel");
        let next_id = root.max_id() + 1;
        Self {
            selected_id: root.id,
            next_id,
            root,
            target: GuiTarget::RustEgui,
            custom_lang: "Java (Swing)".into(),
            toolbox_groups: 0b1111,
            toolbox_vertical: false,
            toolbox_detached: false,
            preview_detached: false,
            auto_sync_editor: crate::ui::settings::live::gui_designer_auto_sync(),
            last_editor_tab_key: String::new(),
            last_synced_fingerprint: String::new(),
            inspector_detached: false,
            inspector_hidden: false,
            inspector_width: 260.0,
            tree_detached: false,
            tree_hidden: false,
            tree_width: 195.0,
            tree_filter: String::new(),
            viewport_preset: 0,
            live_edit: crate::ui::settings::live::gui_designer_live_edit(),
            editing_id: None,
            drag_source_id: None,
            auto_reload_browser: crate::ui::settings::live::gui_designer_hot_reload(),
            inspector_tab: 0,
            show_json: false,
            json_draft: String::new(),
            status_hint: String::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
}

impl GuiDesignerState {
    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.root.clone());
        if self.undo_stack.len() > MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            self.redo_stack.push(self.root.clone());
            self.root = prev;
            if self.root.find(self.selected_id).is_none() {
                self.selected_id = self.root.id;
            }
            self.next_id = self.root.max_id() + 1;
            self.sync_json_draft();
        }
    }

    pub fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            self.undo_stack.push(self.root.clone());
            self.root = next;
            if self.root.find(self.selected_id).is_none() {
                self.selected_id = self.root.id;
            }
            self.next_id = self.root.max_id() + 1;
            self.sync_json_draft();
        }
    }

    pub fn add_widget(&mut self, kind: GuiWidgetKind) {
        self.push_undo();
        let id = self.next_id;
        self.next_id += 1;
        let label = format!("{} {}", kind.display_name(), id);
        let var_name = format!("{}_{}", kind.display_name().to_ascii_lowercase(), id);
        let node = GuiNode::new(id, kind, label, var_name);
        self.insert_node(node);
    }

    pub fn add_card_preset(&mut self) {
        self.push_undo();
        let id = self.next_id;
        self.next_id += 1;
        let mut node = GuiNode::new(id, GuiWidgetKind::Vertical, format!("Card {id}"), format!("card_{id}"));
        node.style = GuiStyle {
            bg_color: "#1e293b".into(),
            border_color: "#334155".into(),
            padding: 10.0,
            ..Default::default()
        };
        self.insert_node(node);
    }

    fn insert_node(&mut self, node: GuiNode) {
        let id = node.id;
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

    pub fn duplicate_selected(&mut self) {
        if self.selected_id == self.root.id {
            return;
        }
        let Some(orig) = self.root.find(self.selected_id).cloned() else {
            return;
        };
        self.push_undo();
        let mut cloned = orig;
        self.reassign_ids(&mut cloned);
        cloned.label = format!("{} (Copy)", cloned.label);
        let new_id = cloned.id;
        self.root.children.push(cloned);
        self.selected_id = new_id;
        self.sync_json_draft();
    }

    fn reassign_ids(&mut self, node: &mut GuiNode) {
        node.id = self.next_id;
        self.next_id += 1;
        node.var_name = format!("{}_{}", node.kind.display_name().to_ascii_lowercase(), node.id);
        for child in &mut node.children {
            self.reassign_ids(child);
        }
    }

    pub fn delete_selected(&mut self) {
        if self.selected_id == self.root.id {
            return;
        }
        self.push_undo();
        if self.root.remove_child_recursive(self.selected_id) {
            self.selected_id = self.root.id;
            self.sync_json_draft();
        }
    }

    pub fn move_selected(&mut self, delta: isize) {
        if self.selected_id == self.root.id {
            return;
        }
        self.push_undo();
        if self.root.move_child_recursive(self.selected_id, delta) {
            self.sync_json_draft();
        } else {
            self.undo_stack.pop();
        }
    }

    pub fn move_node_drag(&mut self, source_id: u64, target_id: u64) {
        if source_id == self.root.id || source_id == target_id {
            return;
        }
        if self.root.find(source_id).is_some_and(|n| n.contains_id(target_id)) {
            return;
        }
        self.push_undo();
        if let Some(node) = self.root.extract_child_recursive(source_id) {
            if !self.root.insert_near_target(target_id, node) {
                self.undo();
                return;
            }
            self.selected_id = source_id;
            self.sync_json_draft();
        } else {
            self.undo_stack.pop();
        }
    }

    pub fn load_template(&mut self, tpl: GuiTemplate) {
        self.push_undo();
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
        self.push_undo();
        self.next_id = parsed.max_id() + 1;
        self.selected_id = parsed.id;
        self.root = parsed;
        Ok(())
    }


    pub fn state_fingerprint(&self) -> String {
        let json = serde_json::to_string(&self.root).unwrap_or_default();
        format!("{:?}|{}", self.target, json)
    }

    pub fn try_load_from_editor_content(&mut self, filename: &str, content: &str) -> bool {
        if let Some(tgt) = GuiTarget::from_filename(filename) {
            self.target = tgt;
        }
        if let Some(parsed) = sync::extract_state_from_source(content) {
            self.next_id = parsed.max_id() + 1;
            self.selected_id = parsed.id;
            self.root = parsed;
            self.sync_json_draft();
            self.last_synced_fingerprint = self.state_fingerprint();
            return true;
        }
        false
    }

    pub fn generated_code(&self) -> String {
        let wrap = crate::ui::settings::live::gui_designer_wrap_fn();
        let tag = crate::ui::settings::live::gui_designer_marker_tag();
        targets::generate_marked_block_for_lang(&self.root, self.target, &self.custom_lang, wrap, &tag)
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
        let tips = suggest_improvements(&root, GuiTarget::PhpCgi, &crate::i18n::Strings::default());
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
    fn undo_redo_and_duplicate_work() {
        let mut state = GuiDesignerState::default();
        let initial_count = state.root.children.len();
        state.add_widget(GuiWidgetKind::Button);
        assert_eq!(state.root.children.len(), initial_count + 1);
        state.duplicate_selected();
        assert_eq!(state.root.children.len(), initial_count + 2);
        state.undo();
        assert_eq!(state.root.children.len(), initial_count + 1);
        state.redo();
        assert_eq!(state.root.children.len(), initial_count + 2);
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
