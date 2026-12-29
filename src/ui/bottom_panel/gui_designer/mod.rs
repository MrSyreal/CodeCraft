mod canvas;
mod inspector;
mod toolbox;

use eframe::egui::{self, RichText};
use crate::gui_designer::{apply_marked_block, GuiNode, GuiTarget, GuiTemplate};
use crate::model::CodeCraftModel;

fn render_tree_node(ui: &mut egui::Ui, node: &GuiNode, selected_id: &mut u64, depth: usize) {
    let prefix = "  ".repeat(depth);
    let text = format!("{prefix}{} {}", node.kind.icon(), node.label);
    if ui.selectable_label(*selected_id == node.id, text).clicked() {
        *selected_id = node.id;
    }
    for child in &node.children {
        render_tree_node(ui, child, selected_id, depth + 1);
    }
}

pub(super) fn render_gui_designer_tab(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    let pal = crate::ui::theme::current(ctx);
    let t_title = m.strings.t("gui_designer.title");
    let t_templates = m.strings.t("gui_designer.templates");
    let t_detach_tools = m.strings.t("gui_designer.detach_toolbox");
    let t_detach_insp = m.strings.t("gui_designer.detach_inspector");
    let t_del_tip = m.strings.t("gui_designer.delete_tip");
    let t_up_tip = m.strings.t("gui_designer.move_up");
    let t_dn_tip = m.strings.t("gui_designer.move_down");
    let t_reset = m.strings.t("gui_designer.reset");
    let t_code_prev = m.strings.t("gui_designer.code_preview");
    let t_json_lay = m.strings.t("gui_designer.json_layout");
    let t_insert = m.strings.t("gui_designer.insert_update");
    let t_tree = m.strings.t("gui_designer.layout_tree");
    let t_preview = m.strings.t("gui_designer.live_preview");
    let t_inspector = m.strings.t("gui_designer.inspector_output");
    let t_updated = m.strings.t("gui_designer.status_updated");
    let t_no_file = m.strings.t("gui_designer.status_no_file");

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("🎨 {t_title}")).strong().color(pal.accent));
        ui.separator();

        egui::ComboBox::from_id_salt("gui_des_target")
            .selected_text(m.gui_designer.target.label())
            .width(126.0)
            .show_ui(ui, |ui| {
                for tgt in GuiTarget::ALL {
                    ui.selectable_value(&mut m.gui_designer.target, tgt, tgt.label());
                }
            });

        ui.menu_button(format!("📐 {t_templates}"), |ui| {
            for tpl in GuiTemplate::ALL {
                let lbl = m.strings.t(tpl.locale_key());
                if ui.button(lbl).clicked() {
                    m.gui_designer.load_template(tpl);
                    ui.close_menu();
                }
            }
        });

        ui.separator();
        let can_edit = m.gui_designer.selected_id != m.gui_designer.root.id;
        if ui.add_enabled(can_edit, egui::Button::new("↑").small()).on_hover_text(t_up_tip).clicked() {
            m.gui_designer.move_selected(-1);
        }
        if ui.add_enabled(can_edit, egui::Button::new("↓").small()).on_hover_text(t_dn_tip).clicked() {
            m.gui_designer.move_selected(1);
        }
        if ui.add_enabled(can_edit, egui::Button::new("🗑").small()).on_hover_text(t_del_tip).clicked() {
            m.gui_designer.delete_selected();
        }
        if ui.small_button("↺").on_hover_text(t_reset).clicked() {
            m.gui_designer.reset();
        }

        ui.separator();
        if ui.selectable_label(m.gui_designer.toolbox_detached, "🧰⬈").on_hover_text(t_detach_tools).clicked() {
            m.gui_designer.toolbox_detached = !m.gui_designer.toolbox_detached;
        }
        if ui.selectable_label(m.gui_designer.inspector_detached, "⚙⬈").on_hover_text(t_detach_insp).clicked() {
            m.gui_designer.inspector_detached = !m.gui_designer.inspector_detached;
        }
        if ui.small_button(if m.gui_designer.show_json { "{}" } else { "</>" })
            .on_hover_text(if m.gui_designer.show_json { t_code_prev } else { t_json_lay })
            .clicked()
        {
            m.gui_designer.show_json = !m.gui_designer.show_json;
            if m.gui_designer.show_json {
                m.gui_designer.sync_json_draft();
            }
        }
        if ui.small_button("🌐").on_hover_text(m.strings.t("browser.preview_from_designer")).clicked() {
            let html = crate::gui_designer::generate_marked_block(&m.gui_designer.root, GuiTarget::HtmlCss, false, "CODECRAFT-GUI");
            m.browser.load_local_html("preview://gui-designer", &html);
            m.bottom_tab = crate::model::BottomTab::Browser;
        }
        if ui.small_button(format!("⟶ {t_insert}")).clicked() {
            let tag = crate::ui::settings::live::gui_designer_marker_tag();
            let block = m.gui_designer.generated_code();
            let tgt = m.gui_designer.target;
            if let Some(tab) = m.tabs.get_mut(m.active_tab) {
                tab.content = apply_marked_block(&tab.content, &block, tgt, &tag);
                tab.dirty = true;
                m.gui_designer.status_hint = t_updated.to_string();
                m.status_message = t_updated.to_string();
            } else {
                m.gui_designer.status_hint = t_no_file.to_string();
            }
        }
        if !m.gui_designer.status_hint.is_empty() {
            ui.label(RichText::new(&m.gui_designer.status_hint).size(11.0).color(pal.text_muted));
        }
    });

    if !m.gui_designer.toolbox_detached {
        toolbox::render_toolbox_body(ui, m);
    } else {
        let mut open = m.gui_designer.toolbox_detached;
        egui::Window::new(format!("🧰 {t_title}"))
            .id(egui::Id::new("gui_des_float_toolbox"))
            .open(&mut open)
            .resizable(true)
            .default_width(220.0)
            .show(ctx, |ui| toolbox::render_toolbox_body(ui, m));
        m.gui_designer.toolbox_detached = open;
    }

    ui.separator();

    let cols_count = if m.gui_designer.inspector_detached { 2 } else { 3 };
    ui.columns(cols_count, |cols| {
        cols[0].label(RichText::new(t_tree).strong().size(11.5).color(pal.text_muted));
        egui::ScrollArea::vertical().id_salt("gui_des_tree").show(&mut cols[0], |ui| {
            let mut sel = m.gui_designer.selected_id;
            render_tree_node(ui, &m.gui_designer.root, &mut sel, 0);
            m.gui_designer.selected_id = sel;
        });

        cols[1].label(RichText::new(t_preview).strong().size(11.5).color(pal.text_muted));
        egui::Frame::group(cols[1].style()).show(&mut cols[1], |ui| {
            if crate::ui::settings::live::gui_designer_live_preview() {
                egui::ScrollArea::vertical().id_salt("gui_des_preview").show(ui, |ui| {
                    let mut sel = m.gui_designer.selected_id;
                    canvas::render_preview_node(ui, &m.gui_designer.root, &mut sel);
                    m.gui_designer.selected_id = sel;
                });
            } else {
                ui.label(RichText::new(m.strings.t("gui_designer.preview_disabled")).color(pal.text_muted));
            }
        });

        if !m.gui_designer.inspector_detached {
            cols[2].label(RichText::new(t_inspector).strong().size(11.5).color(pal.text_muted));
            egui::ScrollArea::vertical().id_salt("gui_des_inspector").show(&mut cols[2], |ui| {
                inspector::render_inspector_body(ui, m);
            });
        }
    });

    if m.gui_designer.inspector_detached {
        let mut open = m.gui_designer.inspector_detached;
        egui::Window::new(format!("⚙ {t_inspector}"))
            .id(egui::Id::new("gui_des_float_inspector"))
            .open(&mut open)
            .resizable(true)
            .default_width(300.0)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().id_salt("gui_des_float_insp_scroll").show(ui, |ui| {
                    inspector::render_inspector_body(ui, m);
                });
            });
        m.gui_designer.inspector_detached = open;
    }
}
