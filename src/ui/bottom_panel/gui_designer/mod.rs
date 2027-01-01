mod canvas;
mod icons;
mod inspector;
mod media;
mod toolbar;
mod toolbox;
mod tree;

use crate::editor::EditorTab;
use crate::gui_designer::sync::default_filename_for_target;
use crate::gui_designer::{apply_marked_block, GuiTarget};
use crate::model::CodeCraftModel;
use canvas::CanvasAction;
use eframe::egui::{self, RichText};
use icons::panel_header;
use toolbar::viewport_info;
use tree::{apply_tree_action, render_tree_node, TreeAction};

fn sync_designer_to_editor(m: &mut CodeCraftModel, force_create_tab: bool) {
    let tag = crate::ui::settings::live::gui_designer_marker_tag();
    let block = m.gui_designer.generated_code();
    let tgt = m.gui_designer.target;
    if m.tabs.is_empty() {
        if !force_create_tab {
            return;
        }
        let mut tab = EditorTab::new_untitled(1);
        tab.title = if tgt == GuiTarget::Universal {
            format!("gui_stub.{}", crate::gui_designer::targets::extended::extension_for_custom(&m.gui_designer.custom_lang))
        } else {
            default_filename_for_target(tgt).to_string()
        };
        tab.content = apply_marked_block("", &block, tgt, &tag);
        tab.sync_rope();
        tab.dirty = true;
        m.tabs.push(tab);
        m.active_tab = 0;
        m.gui_designer.last_editor_tab_key = format!("0:{}", m.tabs[0].title);
    } else if let Some(tab) = m.tabs.get_mut(m.active_tab) {
        tab.content = apply_marked_block(&tab.content, &block, tgt, &tag);
        tab.sync_rope();
        tab.dirty = true;
    }
    m.gui_designer.last_synced_fingerprint = m.gui_designer.state_fingerprint();
    m.gui_designer.last_seen_content_hash = active_content_hash(m);
}

fn apply_canvas_action(m: &mut CodeCraftModel, act: CanvasAction) {
    match act {
        CanvasAction::AddWidget(id, kind) => { m.gui_designer.selected_id = id; m.gui_designer.add_widget(kind); }
        CanvasAction::AddCard(id) => { m.gui_designer.selected_id = id; m.gui_designer.add_card_preset(); }
        CanvasAction::Duplicate(id) => { m.gui_designer.selected_id = id; m.gui_designer.duplicate_selected(); }
        CanvasAction::Delete(id) => { m.gui_designer.selected_id = id; m.gui_designer.delete_selected(); m.gui_designer.editing_id = None; }
        CanvasAction::StartEdit(id) => { m.gui_designer.selected_id = id; m.gui_designer.editing_id = Some(id); }
        CanvasAction::StopEdit => { m.gui_designer.editing_id = None; }
        CanvasAction::DropOn(src, dst) => { m.gui_designer.move_node_drag(src, dst); m.gui_designer.drag_source_id = None; }
    }
}

fn render_preview_body(ui: &mut egui::Ui, m: &mut CodeCraftModel, strings: &crate::i18n::Strings, pal_muted: egui::Color32) {
    if !crate::ui::settings::live::gui_designer_live_preview() {
        ui.label(RichText::new(m.strings.t("gui_designer.preview_disabled")).color(pal_muted));
        return;
    }
    canvas::render_format_bar(ui, m, strings);
    let (_, max_w) = viewport_info(m.gui_designer.viewport_preset, strings);
    let live_edit = m.gui_designer.live_edit;
    let root_id = m.gui_designer.root.id;
    let ws_clone = m.workspace_root.clone();
    let mut canvas_act: Option<CanvasAction> = None;

    egui::ScrollArea::both().id_salt("gui_des_preview").show(ui, |ui| {
        if let Some(w) = max_w { ui.set_max_width(w); }
        if m.gui_designer.root.children.is_empty() {
            let msg = if strings.lang == crate::i18n::Language::De {
                "Leeres Fenster — Rechtsklick hier, Werkzeug wählen, Vorlage laden oder KI-Chat nutzen."
            } else {
                "Blank canvas — right-click here, pick a widget, load a template, or ask the AI chat."
            };
            let resp = ui.add_sized(
                ui.available_size_before_wrap().max(egui::vec2(200.0, 90.0)),
                egui::Label::new(RichText::new(msg).color(pal_muted)).sense(egui::Sense::click()),
            );
            resp.context_menu(|ui| {
                if ui.button("+ Card").clicked() { canvas_act = Some(CanvasAction::AddCard(root_id)); ui.close_menu(); }
                if ui.button("+ Button").clicked() { canvas_act = Some(CanvasAction::AddWidget(root_id, crate::gui_designer::GuiWidgetKind::Button)); ui.close_menu(); }
                if ui.button(strings.t("gui_designer.ui.input")).clicked() { canvas_act = Some(CanvasAction::AddWidget(root_id, crate::gui_designer::GuiWidgetKind::TextEdit)); ui.close_menu(); }
            });
        } else {
            let mut sel = m.gui_designer.selected_id;
            let mut drag_src = m.gui_designer.drag_source_id;
            let pctx = canvas::PreviewCtx {
                root_id,
                workspace: ws_clone.as_deref(),
                vars: &m.vars,
                editing_id: m.gui_designer.editing_id,
                drag_source: drag_src,
                multi_selected: &m.gui_designer.multi_selected,
                live_edit,
                strings,
            };
            canvas::render_preview_node(ui, &mut m.gui_designer.root, &mut sel, &mut drag_src, &pctx, &mut canvas_act);
            if ui.input(|i| i.pointer.any_released()) { drag_src = None; }
            m.gui_designer.selected_id = sel;
            m.gui_designer.drag_source_id = drag_src;
        }
    });

    if let Some(act) = canvas_act {
        apply_canvas_action(m, act);
    }
}

pub(super) fn render_gui_designer_tab(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    let pal = crate::ui::theme::current(ctx);
    let strings = m.strings.clone();
    let t_tree = m.strings.t("gui_designer.layout_tree");
    let t_preview = m.strings.t("gui_designer.live_preview");
    let t_inspector = m.strings.t("gui_designer.inspector_output");
    let t_updated = m.strings.t("gui_designer.status_updated");

    if let Some(tab) = m.tabs.get(m.active_tab) {
        let tab_key = format!("{}:{}:{}", m.active_tab, tab.title, tab.path.as_deref().map(|p| p.display().to_string()).unwrap_or_default());
        if tab_key != m.gui_designer.last_editor_tab_key {
            let fname = tab.path.as_deref().and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or(&tab.title).to_string();
            let content = tab.content.clone();
            m.gui_designer.last_editor_tab_key = tab_key;
            m.gui_designer.try_load_from_editor_content(&fname, &content);
        }
    }
    if m.gui_designer.last_synced_fingerprint.is_empty() {
        m.gui_designer.last_synced_fingerprint = m.gui_designer.state_fingerprint();
    }
    // Editor-Änderung am Marker-Block -> Designer übernimmt sie (Zwei-Wege-Sync).
    // Nur wenn sich der Inhalt seit dem letzten Sehen geändert hat und ein Zustand enthalten ist.
    let content_hash = active_content_hash(m);
    if content_hash != m.gui_designer.last_seen_content_hash {
        m.gui_designer.last_seen_content_hash = content_hash;
        let content = m.tabs.get(m.active_tab).map(|t| t.content.clone()).unwrap_or_default();
        let fname = m.tabs.get(m.active_tab).and_then(|t| t.path.as_deref()).and_then(|p| p.file_name()).and_then(|n| n.to_str()).unwrap_or_default().to_string();
        if crate::gui_designer::sync::extract_state_from_source(&content).is_some() {
            m.gui_designer.try_load_from_editor_content(&fname, &content);
        }
    }

    let ws_now = m.workspace_root.clone();
    m.vars.ensure_loaded(ws_now.as_deref());
    if !ctx.wants_keyboard_input() {
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) { m.gui_designer.undo(); }
        else if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y)) { m.gui_designer.redo(); }
        else if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::D)) { m.gui_designer.duplicate_selected(); }
        else if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::C)) {
            if let Some(json) = m.gui_designer.selection_as_json() { ctx.copy_text(json); }
        }
        else if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::V)) {
            let pasted = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Paste(t) => Some(t.clone()),
                    _ => None,
                })
            });
            if let Some(text) = pasted { m.gui_designer.paste_from_json(&text); }
        }
        else if ctx.input(|i| i.key_pressed(egui::Key::Delete)) { m.gui_designer.delete_selected(); m.gui_designer.editing_id = None; }
        else if ctx.input(|i| i.key_pressed(egui::Key::Enter)) { m.gui_designer.editing_id = Some(m.gui_designer.selected_id); }
        else if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowUp)) { m.gui_designer.move_selected(-1); }
        else if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) { m.gui_designer.select_neighbor(-1); }
        else if ctx.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowDown)) { m.gui_designer.move_selected(1); }
        else if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) { m.gui_designer.select_neighbor(1); }
    }
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        m.gui_designer.editing_id = None;
        m.gui_designer.drag_source_id = None;
    }

    let mut sync_click = false;
    toolbar::render_toolbar(ui, ctx, m, &strings, &mut sync_click);
    if sync_click {
        sync_designer_to_editor(m, true);
        m.gui_designer.status_hint = t_updated.to_string();
        m.status_message = t_updated.to_string();
    }

    if !m.gui_designer.toolbox_detached && !m.gui_designer.toolbox_vertical {
        toolbox::render_toolbox_body(ui, m);
    } else if m.gui_designer.toolbox_detached {
        let mut open = m.gui_designer.toolbox_detached;
        egui::Window::new(strings.t("gui_designer.ui.toolbox"))
            .id(egui::Id::new("gui_des_float_toolbox"))
            .open(&mut open)
            .resizable(true)
            .default_width(240.0)
            .show(ctx, |ui| toolbox::render_toolbox_body(ui, m));
        m.gui_designer.toolbox_detached = open;
    }

    ui.separator();

    if m.gui_designer.toolbox_vertical && !m.gui_designer.toolbox_detached {
        egui::SidePanel::left("gui_des_v_toolbox")
            .resizable(false)
            .exact_width(42.0)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("gui_des_v_tb_scroll").show(ui, |ui| {
                    toolbox::render_toolbox_body(ui, m);
                });
            });
    }

    let mut pending_action: Option<TreeAction> = None;
    let sel_id = m.gui_designer.selected_id;
    let filter_low = m.gui_designer.tree_filter.trim().to_ascii_lowercase();
    let tip_detach = strings.t("gui_designer.ui.detach_panel");
    let tip_hide = strings.t("gui_designer.ui.hide_panel");

    if !m.gui_designer.tree_hidden && !m.gui_designer.tree_detached {
        let tree_resp = egui::SidePanel::left("gui_des_tree_panel")
            .resizable(true)
            .default_width(m.gui_designer.tree_width.clamp(130.0, 380.0))
            .width_range(130.0..=380.0)
            .show_inside(ui, |ui| {
                panel_header(ui, t_tree, pal.accent, Some((tip_detach, &mut m.gui_designer.tree_detached)), Some((tip_hide, &mut m.gui_designer.tree_hidden)));
                ui.add(egui::TextEdit::singleline(&mut m.gui_designer.tree_filter).hint_text("Filter...").desired_width(f32::INFINITY));
                egui::ScrollArea::vertical().id_salt("gui_des_tree").show(ui, |ui| {
                    render_tree_node(ui, &m.gui_designer.root, sel_id, &m.gui_designer.multi_selected, 0, &filter_low, &mut pending_action);
                });
            });
        m.gui_designer.tree_width = tree_resp.response.rect.width();
    }

    if !m.gui_designer.inspector_hidden && !m.gui_designer.inspector_detached {
        let insp_resp = egui::SidePanel::right("gui_des_inspector_panel")
            .resizable(true)
            .default_width(m.gui_designer.inspector_width.clamp(210.0, 520.0))
            .width_range(210.0..=520.0)
            .show_inside(ui, |ui| {
                panel_header(ui, t_inspector, pal.accent, Some((tip_detach, &mut m.gui_designer.inspector_detached)), Some((tip_hide, &mut m.gui_designer.inspector_hidden)));
                egui::ScrollArea::vertical().id_salt("gui_des_inspector").show(ui, |ui| {
                    inspector::render_inspector_body(ui, m);
                });
            });
        m.gui_designer.inspector_width = insp_resp.response.rect.width();
    }

    egui::CentralPanel::default().show_inside(ui, |ui| {
        panel_header(ui, t_preview, pal.accent, Some((tip_detach, &mut m.gui_designer.preview_detached)), None);
        if m.gui_designer.preview_detached {
            ui.label(RichText::new(strings.t("gui_designer.ui.live_preview_is_detached_in_a_floating_window")).color(pal.text_muted));
        } else {
            egui::Frame::group(ui.style()).show(ui, |ui| render_preview_body(ui, m, &strings, pal.text_muted));
        }
    });

    if let Some(act) = pending_action { apply_tree_action(m, act); }

    if m.gui_designer.preview_detached {
        let mut open = m.gui_designer.preview_detached;
        egui::Window::new(t_preview).id(egui::Id::new("gui_des_float_preview")).open(&mut open).resizable(true).default_size(egui::vec2(540.0, 380.0))
            .show(ctx, |ui| render_preview_body(ui, m, &strings, pal.text_muted));
        m.gui_designer.preview_detached = open;
    }
    if m.gui_designer.tree_detached {
        let mut open = m.gui_designer.tree_detached;
        egui::Window::new(t_tree).id(egui::Id::new("gui_des_float_tree")).open(&mut open).resizable(true).default_width(230.0)
            .show(ctx, |ui| {
                let mut float_action: Option<TreeAction> = None;
                egui::ScrollArea::vertical().id_salt("gui_des_float_tree_scroll").show(ui, |ui| {
                    render_tree_node(ui, &m.gui_designer.root, m.gui_designer.selected_id, &m.gui_designer.multi_selected, 0, &filter_low, &mut float_action);
                });
                if let Some(act) = float_action { apply_tree_action(m, act); }
            });
        m.gui_designer.tree_detached = open;
    }
    if m.gui_designer.inspector_detached {
        let mut open = m.gui_designer.inspector_detached;
        egui::Window::new(t_inspector).id(egui::Id::new("gui_des_float_inspector")).open(&mut open).resizable(true).default_width(300.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt("gui_des_float_insp_scroll").show(ui, |ui| inspector::render_inspector_body(ui, m));
            });
        m.gui_designer.inspector_detached = open;
    }

    if !m.gui_designer.root.children.is_empty() {
        let fp = m.gui_designer.state_fingerprint();
        if fp != m.gui_designer.last_synced_fingerprint {
            if m.gui_designer.auto_sync_editor {
                sync_designer_to_editor(m, true);
            } else {
                m.gui_designer.last_synced_fingerprint = fp;
            }
            if m.gui_designer.auto_reload_browser {
                let html = crate::gui_designer::generate_marked_block(&m.gui_designer.root, GuiTarget::HtmlCss, false, "CODECRAFT-GUI");
                let resolved_html = m.vars.resolve_template(&html);
                m.browser.load_local_html("preview://gui-designer", &resolved_html);
            }
        }
    }
}

/// Hash des aktiven Tab-Inhalts, um Editor-Änderungen ohne Vollvergleich zu erkennen.
fn active_content_hash(m: &CodeCraftModel) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    if let Some(tab) = m.tabs.get(m.active_tab) {
        tab.content.hash(&mut h);
    }
    h.finish()
}
