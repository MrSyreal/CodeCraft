use crate::gui_designer::{GuiNode, GuiWidgetKind};
use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

pub(super) enum TreeAction {
    Select(u64),
    ToggleMulti(u64),
    AddWidget(u64, GuiWidgetKind),
    AddCard(u64),
    Duplicate(u64),
    MoveUp(u64),
    MoveDown(u64),
    Delete(u64),
    ToggleTreeDetach,
    ToggleTreeHide,
    ToggleInspectorHide,
}

fn kind_tag(kind: &GuiWidgetKind) -> &'static str {
    match kind {
        GuiWidgetKind::Vertical => "[COL]",
        GuiWidgetKind::Horizontal => "[ROW]",
        GuiWidgetKind::Heading => "[H1]",
        GuiWidgetKind::Label => "[TXT]",
        GuiWidgetKind::Button => "[BTN]",
        GuiWidgetKind::TextEdit => "[INP]",
        GuiWidgetKind::Checkbox => "[CHK]",
        GuiWidgetKind::Slider { .. } => "[SLD]",
        GuiWidgetKind::Table { .. } => "[TBL]",
        GuiWidgetKind::Separator => "[---]",
        GuiWidgetKind::Image { .. } => "[IMG]",
    }
}

pub(super) fn render_tree_node(
    ui: &mut egui::Ui,
    node: &GuiNode,
    selected_id: u64,
    multi: &[u64],
    depth: usize,
    filter: &str,
    action: &mut Option<TreeAction>,
) {
    let matches_self = filter.is_empty()
        || node.label.to_ascii_lowercase().contains(filter)
        || node.kind.display_name().to_ascii_lowercase().contains(filter);

    if matches_self {
        let prefix = "  ".repeat(depth);
        let text = format!("{prefix}{} {}", kind_tag(&node.kind), node.label);
        let resp = ui.selectable_label(selected_id == node.id || multi.contains(&node.id), RichText::new(text).size(12.0));
        if resp.clicked() {
            // Strg+Klick ergänzt/entfernt aus der Mehrfachauswahl, normaler Klick wählt einzeln
            let additive = ui.input(|i| i.modifiers.command);
            *action = Some(if additive {
                TreeAction::ToggleMulti(node.id)
            } else {
                TreeAction::Select(node.id)
            });
        }
        resp.context_menu(|ui| {
            ui.label(RichText::new(&node.label).strong());
            ui.separator();
            if ui.button("+ Zeile (Horizontal)").clicked() {
                *action = Some(TreeAction::AddWidget(node.id, GuiWidgetKind::Horizontal));
                ui.close_menu();
            }
            if ui.button("+ Spalte (Vertikal)").clicked() {
                *action = Some(TreeAction::AddWidget(node.id, GuiWidgetKind::Vertical));
                ui.close_menu();
            }
            if ui.button("+ Card / Panel").clicked() {
                *action = Some(TreeAction::AddCard(node.id));
                ui.close_menu();
            }
            if ui.button("+ Button").clicked() {
                *action = Some(TreeAction::AddWidget(node.id, GuiWidgetKind::Button));
                ui.close_menu();
            }
            if ui.button("+ Text-Label").clicked() {
                *action = Some(TreeAction::AddWidget(node.id, GuiWidgetKind::Label));
                ui.close_menu();
            }
            if ui.button("+ Eingabefeld").clicked() {
                *action = Some(TreeAction::AddWidget(node.id, GuiWidgetKind::TextEdit));
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Duplizieren (Ctrl+D)").clicked() {
                *action = Some(TreeAction::Duplicate(node.id));
                ui.close_menu();
            }
            if ui.button("Nach oben").clicked() {
                *action = Some(TreeAction::MoveUp(node.id));
                ui.close_menu();
            }
            if ui.button("Nach unten").clicked() {
                *action = Some(TreeAction::MoveDown(node.id));
                ui.close_menu();
            }
            if ui.button("Löschen").clicked() {
                *action = Some(TreeAction::Delete(node.id));
                ui.close_menu();
            }
            ui.separator();
            if ui.button("Baum ablösen / andocken").clicked() {
                *action = Some(TreeAction::ToggleTreeDetach);
                ui.close_menu();
            }
            if ui.button("Baum verstecken").clicked() {
                *action = Some(TreeAction::ToggleTreeHide);
                ui.close_menu();
            }
            if ui.button("Inspector ein / aus").clicked() {
                *action = Some(TreeAction::ToggleInspectorHide);
                ui.close_menu();
            }
        });
    }

    for child in &node.children {
        render_tree_node(ui, child, selected_id, multi, depth + 1, filter, action);
    }
}

pub(super) fn apply_tree_action(m: &mut CodeCraftModel, action: TreeAction) {
    match action {
        TreeAction::Select(id) => {
            m.gui_designer.clear_multi_select();
            m.gui_designer.selected_id = id;
        }
        TreeAction::ToggleMulti(id) => m.gui_designer.toggle_multi_select(id),
        TreeAction::AddWidget(target_id, kind) => {
            m.gui_designer.selected_id = target_id;
            m.gui_designer.add_widget(kind);
        }
        TreeAction::AddCard(target_id) => {
            m.gui_designer.selected_id = target_id;
            m.gui_designer.add_card_preset();
        }
        TreeAction::Duplicate(id) => {
            m.gui_designer.selected_id = id;
            m.gui_designer.duplicate_selected();
        }
        TreeAction::MoveUp(id) => {
            m.gui_designer.selected_id = id;
            m.gui_designer.move_selected(-1);
        }
        TreeAction::MoveDown(id) => {
            m.gui_designer.selected_id = id;
            m.gui_designer.move_selected(1);
        }
        TreeAction::Delete(id) => {
            m.gui_designer.selected_id = id;
            m.gui_designer.delete_selected();
        }
        TreeAction::ToggleTreeDetach => {
            m.gui_designer.tree_detached = !m.gui_designer.tree_detached;
            if m.gui_designer.tree_detached {
                m.gui_designer.tree_hidden = false;
            }
        }
        TreeAction::ToggleTreeHide => {
            m.gui_designer.tree_hidden = !m.gui_designer.tree_hidden;
        }
        TreeAction::ToggleInspectorHide => {
            m.gui_designer.inspector_hidden = !m.gui_designer.inspector_hidden;
        }
    }
}
