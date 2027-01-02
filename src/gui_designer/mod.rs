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
    /// Weitere gewählte Knoten neben `selected_id` (Mehrfachauswahl).
    pub multi_selected: Vec<u64>,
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
    /// Hash des aktiven Editor-Inhalts beim letzten Sehen (für Editor→Designer-Sync).
    pub last_seen_content_hash: u64,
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
            multi_selected: Vec::new(),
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
            last_seen_content_hash: 0,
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

    /// Alle aktuell gewählten Knoten (ohne Root, nur existierende IDs, ohne Duplikate).
    pub fn selection_ids(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = Vec::new();
        for id in std::iter::once(self.selected_id).chain(self.multi_selected.iter().copied()) {
            if id != self.root.id && self.root.find(id).is_some() && !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Schaltet einen Knoten in die Mehrfachauswahl um (Strg+Klick).
    pub fn toggle_multi_select(&mut self, id: u64) {
        if id == self.root.id || self.root.find(id).is_none() {
            return;
        }
        if id == self.selected_id {
            // Primäre Auswahl aufheben: nächster gewählter Knoten wird primär
            if self.multi_selected.is_empty() {
                self.selected_id = self.root.id;
            } else {
                self.selected_id = self.multi_selected.remove(0);
            }
        } else if let Some(pos) = self.multi_selected.iter().position(|&x| x == id) {
            self.multi_selected.remove(pos);
        } else {
            self.multi_selected.push(id);
        }
    }

    pub fn clear_multi_select(&mut self) {
        self.multi_selected.clear();
    }

    /// Alle Knoten-IDs (ohne Root) in Baum-Reihenfolge (Tiefe zuerst, vor Geschwistern).
    fn ids_in_tree_order(&self) -> Vec<u64> {
        fn walk(node: &GuiNode, out: &mut Vec<u64>, root_id: u64) {
            if node.id != root_id {
                out.push(node.id);
            }
            for c in &node.children {
                walk(c, out, root_id);
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out, self.root.id);
        out
    }

    /// Verschiebt die Auswahl um `delta` Schritte in Baum-Reihenfolge (Pfeiltasten).
    /// Ohne Auswahl wird der erste bzw. letzte Knoten gewählt.
    pub fn select_neighbor(&mut self, delta: isize) {
        let ids = self.ids_in_tree_order();
        if ids.is_empty() {
            return;
        }
        let current = ids.iter().position(|&id| id == self.selected_id);
        let next = match current {
            Some(pos) => (pos as isize + delta).clamp(0, ids.len() as isize - 1) as usize,
            None if delta >= 0 => 0,
            None => ids.len() - 1,
        };
        self.selected_id = ids[next];
        self.multi_selected.clear();
    }

    /// Serialisiert die aktuelle Auswahl als JSON-Liste (für Strg+C).
    pub fn selection_as_json(&self) -> Option<String> {
        let nodes: Vec<GuiNode> = self
            .selection_ids()
            .into_iter()
            .filter_map(|id| self.root.find(id).cloned())
            .collect();
        if nodes.is_empty() {
            return None;
        }
        serde_json::to_string(&nodes).ok()
    }

    /// Fügt Knoten aus JSON (für Strg+V) als Kinder des Roots ein.
    /// Gibt `false` zurück, wenn der Text kein gültiges Knoten-Array ist.
    pub fn paste_from_json(&mut self, text: &str) -> bool {
        let Ok(mut nodes) = serde_json::from_str::<Vec<GuiNode>>(text) else {
            return false;
        };
        if nodes.is_empty() {
            return false;
        }
        self.push_undo();
        let mut new_ids = Vec::new();
        for node in &mut nodes {
            self.reassign_ids(node);
            new_ids.push(node.id);
            self.root.children.push(node.clone());
        }
        self.selected_id = new_ids[0];
        self.multi_selected = new_ids[1..].to_vec();
        self.sync_json_draft();
        true
    }

    pub fn duplicate_selected(&mut self) {
        let ids = self.selection_ids();
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        let mut new_ids: Vec<u64> = Vec::new();
        for id in ids {
            let Some(orig) = self.root.find(id).cloned() else { continue };
            let mut cloned = orig;
            self.reassign_ids(&mut cloned);
            cloned.label = format!("{} (Copy)", cloned.label);
            new_ids.push(cloned.id);
            self.root.children.push(cloned);
        }
        if let Some((first, rest)) = new_ids.split_first() {
            self.selected_id = *first;
            self.multi_selected = rest.to_vec();
        }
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
        let ids = self.selection_ids();
        if ids.is_empty() {
            return;
        }
        self.push_undo();
        let mut removed_any = false;
        for id in ids {
            removed_any |= self.root.remove_child_recursive(id);
        }
        self.selected_id = self.root.id;
        self.multi_selected.clear();
        if removed_any {
            self.sync_json_draft();
        } else {
            self.undo_stack.pop();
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
        assert!(php.contains("$_POST") && php.contains("htmlspecialchars") && !php.contains("TODO"));
        let py = generate_marked_block(&state.root, GuiTarget::PythonTk, true, "CODECRAFT-GUI");
        assert!(py.contains("import tkinter as tk") && py.contains("# BEGIN CODECRAFT-GUI"));
        let cpp = generate_marked_block(&state.root, GuiTarget::CppImGui, true, "CODECRAFT-GUI");
        assert!(cpp.contains("ImGui::BeginTable"));
        assert!(cpp.contains("on_") && cpp.contains("_clicked();") && !cpp.contains("TODO"));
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

    #[test]
    fn multi_select_delete_and_duplicate_cover_all_selected() {
        let mut state = GuiDesignerState::default();
        state.add_widget(GuiWidgetKind::Button);
        let a = state.selected_id;
        state.add_widget(GuiWidgetKind::Button);
        let b = state.selected_id;
        assert_eq!(state.root.children.len(), 2);

        // Beide gewählt: Duplizieren erzeugt zwei Kopien
        state.toggle_multi_select(a);
        assert_eq!(state.selection_ids().len(), 2);
        state.duplicate_selected();
        assert_eq!(state.root.children.len(), 4);
        assert_eq!(state.selection_ids().len(), 2);

        // Beide Kopien gewählt: Löschen entfernt genau diese
        state.delete_selected();
        assert_eq!(state.root.children.len(), 2);
        assert!(state.root.find(a).is_some());
        assert!(state.root.find(b).is_some());
        assert!(state.selection_ids().is_empty());
    }

    #[test]
    fn copy_then_paste_roundtrips_selection() {
        let mut state = GuiDesignerState::default();
        state.add_widget(GuiWidgetKind::Button);
        let a = state.selected_id;
        let json = state.selection_as_json().expect("Auswahl vorhanden");

        assert!(state.paste_from_json(&json));
        assert_eq!(state.root.children.len(), 2);
        // Eingefügter Knoten bekommt neue ID, Original bleibt unverändert
        assert_ne!(state.selected_id, a);
        assert!(state.root.find(a).is_some());
    }

    #[test]
    fn paste_rejects_invalid_text_without_changes() {
        let mut state = GuiDesignerState::default();
        let before = state.root.clone();
        assert!(!state.paste_from_json("kein json"));
        assert!(!state.paste_from_json("[]"));
        assert_eq!(state.root, before);
    }

    #[test]
    fn select_neighbor_walks_tree_order_and_clamps() {
        let mut state = GuiDesignerState::default();
        state.add_widget(GuiWidgetKind::Button);
        let a = state.selected_id;
        state.add_widget(GuiWidgetKind::Button);
        let b = state.selected_id;

        state.select_neighbor(-1);
        assert_eq!(state.selected_id, a);
        state.select_neighbor(-1);
        assert_eq!(state.selected_id, a, "am Anfang bleibt die Auswahl stehen");
        state.select_neighbor(1);
        assert_eq!(state.selected_id, b);
        state.select_neighbor(1);
        assert_eq!(state.selected_id, b, "am Ende bleibt die Auswahl stehen");
    }

    #[test]
    fn toggle_multi_select_ignores_root_and_unknown_ids() {
        let mut state = GuiDesignerState::default();
        let root_id = state.root.id;
        state.toggle_multi_select(root_id);
        state.toggle_multi_select(999_999);
        assert!(state.selection_ids().is_empty());
        assert!(state.multi_selected.is_empty());
    }
}
