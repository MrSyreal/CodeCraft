use eframe::egui::{self, RichText};
use crate::controller;
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_new_ext_dialog {
        let mut close_dialog = false;
        let mut create_now = false;
        egui::Window::new("Neue CodeCraft-Erweiterung")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(m.strings.tr("Creates a local plugin scaffold in ~/.codecraft/extensions/<id>/ (incl. package.json & README.md):", "Legt ein lokales Plugin-Grundgerüst in ~/.codecraft/extensions/<id>/ an (inkl. package.json & README.md):"))
                        .size(11.0)
                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                );
                ui.label(
                    RichText::new("• snippet → snippets.json   • theme → theme.json   • mcp → Agenten-/Tool-Basis")
                        .size(10.5)
                        .color(crate::ui::theme::current(ui.ctx()).accent),
                );
                ui.add_space(6.0);
                egui::Grid::new("new_ext_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(m.strings.name_label());
                    ui.text_edit_singleline(&mut m.new_ext_name);
                    ui.end_row();

                    ui.label(m.strings.id_folder_label());
                    ui.text_edit_singleline(&mut m.new_ext_id);
                    ui.end_row();

                    ui.label(m.strings.type_label());
                    ui.horizontal(|ui| {
                        for k in ["snippet", "theme", "mcp"] {
                            ui.selectable_value(&mut m.new_ext_kind, k.to_string(), k);
                        }
                    });
                    ui.end_row();

                    ui.label(m.strings.description_label());
                    ui.text_edit_singleline(&mut m.new_ext_desc);
                    ui.end_row();
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(m.strings.create()).clicked() {
                        create_now = true;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_dialog = true;
                    }
                });
            });

        if create_now {
            let id = m.new_ext_id.trim().to_string();
            let name = m.new_ext_name.trim().to_string();
            let kind = m.new_ext_kind.clone();
            let desc = m.new_ext_desc.trim().to_string();
            if !id.is_empty() && !name.is_empty() {
                if controller::create_extension_scaffold(m, &id, &name, &kind, &desc).is_ok() {
                    m.ext_search_query = "@installed".to_string();
                    close_dialog = true;
                }
            }
        }
        if close_dialog {
            m.show_new_ext_dialog = false;
        }
    }

    if let Some(ext_name) = m.active_ext_detail.clone() {
        let mut close_ext = false;
        egui::Window::new(format!("Erweiterung: {}", ext_name))
            .collapsible(false)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                if let Some(ext) = m.extensions.iter_mut().find(|e| e.name == ext_name) {
                    ui.label(RichText::new(&ext.name).size(18.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                    ui.add(egui::Label::new(RichText::new(&ext.description).color(crate::ui::theme::current(ui.ctx()).text_bright)).wrap());
                    ui.add_space(10.0);
                    let btn_label = if ext.installed { "Deinstallieren" } else { "Installieren (.vsix)" };
                    if ui.add(egui::Button::new(RichText::new(btn_label).color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent)).clicked() {
                        ext.installed = !ext.installed;
                        m.status_message = if ext.installed {
                            format!("Erweiterung '{}' aktiviert.", ext.name)
                        } else {
                            format!("Erweiterung '{}' entfernt.", ext.name)
                        };
                    }
                }
                ui.add_space(8.0);
                if ui.button(m.strings.close()).clicked() {
                    close_ext = true;
                }
            });
        if close_ext {
            m.active_ext_detail = None;
        }
    }

}
