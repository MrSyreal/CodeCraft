use super::icons::{action_button, ActionIcon};
use crate::gui_designer::targets::extended::EXTRA_LANGUAGES;
use crate::gui_designer::{GuiTarget, GuiTemplate};
use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

pub(super) fn viewport_info(preset: u8, is_de: bool) -> (&'static str, Option<f32>) {
    match preset {
        1 => ("Desktop (1024px)", Some(1024.0)),
        2 => ("Tablet (768px)", Some(768.0)),
        3 => ("Mobile (390px)", Some(390.0)),
        _ => (if is_de { "Auto (Voll)" } else { "Auto (Full)" }, None),
    }
}

pub(super) fn render_toolbar(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    is_de: bool,
    on_sync_click: &mut bool,
) {
    let pal = crate::ui::theme::current(ctx);
    let t_title = m.strings.t("gui_designer.title");
    let t_templates = m.strings.t("gui_designer.templates");
    let t_insert = m.strings.t("gui_designer.insert_update");
    let t_tree = m.strings.t("gui_designer.layout_tree");
    let t_inspector = m.strings.t("gui_designer.inspector_output");

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(RichText::new(t_title).strong().color(pal.accent));
        ui.separator();

        let sel_label = if m.gui_designer.target == GuiTarget::Universal {
            format!("[ANY] {}", m.gui_designer.custom_lang)
        } else {
            m.gui_designer.target.label().to_string()
        };
        egui::ComboBox::from_id_salt("gui_des_target")
            .selected_text(sel_label)
            .width(154.0)
            .show_ui(ui, |ui| {
                let mut last_cat = "";
                for tgt in GuiTarget::ALL {
                    let cat = tgt.category();
                    if cat != last_cat {
                        if !last_cat.is_empty() { ui.separator(); }
                        ui.label(RichText::new(cat).small().strong().color(pal.accent));
                        last_cat = cat;
                    }
                    ui.selectable_value(&mut m.gui_designer.target, tgt, tgt.label());
                }
            });

        if m.gui_designer.target == GuiTarget::Universal {
            egui::ComboBox::from_id_salt("gui_des_custom_lang")
                .selected_text(&m.gui_designer.custom_lang)
                .width(134.0)
                .show_ui(ui, |ui| {
                    for (name, _, _) in EXTRA_LANGUAGES {
                        ui.selectable_value(&mut m.gui_designer.custom_lang, (*name).to_string(), *name);
                    }
                });
        }

        ui.menu_button(t_templates, |ui| {
            if ui.button(if is_de { "Leeres Fenster" } else { "Blank Canvas" }).clicked() {
                m.gui_designer.reset();
                ui.close_menu();
            }
            ui.separator();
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
        if action_button(ui, ActionIcon::Undo, if is_de { "Rückgängig (Ctrl+Z)" } else { "Undo (Ctrl+Z)" }, m.gui_designer.can_undo(), pal.accent).clicked() { m.gui_designer.undo(); }
        if action_button(ui, ActionIcon::Redo, if is_de { "Wiederholen (Ctrl+Y)" } else { "Redo (Ctrl+Y)" }, m.gui_designer.can_redo(), pal.accent).clicked() { m.gui_designer.redo(); }
        if action_button(ui, ActionIcon::Dup, if is_de { "Duplizieren (Ctrl+D)" } else { "Duplicate (Ctrl+D)" }, can_edit, pal.accent).clicked() { m.gui_designer.duplicate_selected(); }
        if action_button(ui, ActionIcon::Up, if is_de { "Nach oben" } else { "Move up" }, can_edit, pal.accent).clicked() { m.gui_designer.move_selected(-1); }
        if action_button(ui, ActionIcon::Down, if is_de { "Nach unten" } else { "Move down" }, can_edit, pal.accent).clicked() { m.gui_designer.move_selected(1); }
        if action_button(ui, ActionIcon::Delete, if is_de { "Löschen" } else { "Delete" }, can_edit, pal.accent).clicked() { m.gui_designer.delete_selected(); }
        if action_button(ui, ActionIcon::Reset, if is_de { "Leeres Layout" } else { "Clear layout" }, true, pal.accent).clicked() { m.gui_designer.reset(); }

        ui.separator();
        let (vp_lbl, _) = viewport_info(m.gui_designer.viewport_preset, is_de);
        egui::ComboBox::from_id_salt("gui_des_viewport")
            .selected_text(vp_lbl)
            .width(114.0)
            .show_ui(ui, |ui| {
                for idx in 0..=3 {
                    let (lbl, _) = viewport_info(idx, is_de);
                    ui.selectable_value(&mut m.gui_designer.viewport_preset, idx, lbl);
                }
            });

        ui.menu_button(if is_de { "Ansicht" } else { "View" }, |ui| {
            let mut show_tree = !m.gui_designer.tree_hidden;
            if ui.checkbox(&mut show_tree, t_tree).changed() {
                m.gui_designer.tree_hidden = !show_tree;
                if show_tree { m.gui_designer.tree_detached = false; }
            }
            let mut show_insp = !m.gui_designer.inspector_hidden;
            if ui.checkbox(&mut show_insp, t_inspector).changed() {
                m.gui_designer.inspector_hidden = !show_insp;
                if show_insp { m.gui_designer.inspector_detached = false; }
            }
            ui.checkbox(&mut m.gui_designer.preview_detached, if is_de { "Live-Vorschau ablösen" } else { "Detach live preview" });
            ui.checkbox(&mut m.gui_designer.toolbox_detached, if is_de { "Werkzeugleiste ablösen" } else { "Detach toolbox" });
            ui.checkbox(&mut m.gui_designer.toolbox_vertical, if is_de { "Werkzeuge links docken" } else { "Dock toolbox left" });
            ui.separator();
            ui.checkbox(&mut m.gui_designer.live_edit, if is_de { "Live-Editieren" } else { "Live Editing" });
            ui.checkbox(&mut m.gui_designer.auto_sync_editor, if is_de { "Auto-Sync in Editor" } else { "Auto-Sync to Editor" });
            ui.checkbox(&mut m.gui_designer.auto_reload_browser, if is_de { "Browser-Live-Reload" } else { "Browser Hot-Reload" });
        });

        ui.separator();
        if ui.small_button("Test").on_hover_text(if is_de { "Aktives Ziel testen (Live-Stage)" } else { "Run / Test active target" }).clicked() {
            if let Some(tab) = m.tabs.get(m.active_tab) {
                let ws = m.workspace_root.clone();
                m.live_stage.start_for_tab(tab.path.as_deref(), &tab.content, ws.as_deref());
                m.bottom_tab = crate::model::BottomTab::Output;
            }
        }
        if ui.small_button("DB").on_hover_text(if is_de { "Datenbanken-Seitenleiste öffnen" } else { "Open Databases sidebar" }).clicked() {
            m.show_left_sidebar = true;
            m.sidebar_mode = crate::model::SidebarMode::Database;
        }
        if ui.small_button("Debug").on_hover_text(if is_de { "Debug-Konsole öffnen" } else { "Open Debug Console" }).clicked() {
            m.bottom_tab = crate::model::BottomTab::DebugConsole;
        }
        if ui.small_button("Web").on_hover_text(m.strings.t("browser.preview_from_designer")).clicked() {
            let html = crate::gui_designer::generate_marked_block(&m.gui_designer.root, GuiTarget::HtmlCss, false, "CODECRAFT-GUI");
            m.browser.load_local_html("preview://gui-designer", &html);
            m.bottom_tab = crate::model::BottomTab::Browser;
        }
        if ui.small_button(format!("-> {t_insert}")).clicked() {
            *on_sync_click = true;
        }

        let max_h = (ctx.screen_rect().height() - 68.0).max(240.0);
        let is_max = m.bottom_panel_height >= max_h - 40.0;
        let max_icon = if is_max { ActionIcon::Restore } else { ActionIcon::Max };
        let max_tip = if is_max { if is_de { "Panel verkleinern" } else { "Restore panel" } } else if is_de { "Panel maximieren" } else { "Maximize panel" };
        if action_button(ui, max_icon, max_tip, true, pal.accent).clicked() {
            m.bottom_panel_height = if is_max { 320.0 } else { max_h };
        }
    });
}
