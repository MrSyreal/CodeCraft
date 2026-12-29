use eframe::egui::{self, RichText};
use crate::gui_designer::{suggest_improvements, GuiWidgetKind};
use crate::model::CodeCraftModel;

pub(super) fn render_inspector_body(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let t_typo = m.strings.t("gui_designer.tab_typo");
    let t_style = m.strings.t("gui_designer.tab_style");
    let t_lang = m.strings.t("gui_designer.tab_lang");
    let t_lbl = m.strings.t("gui_designer.prop_label");
    let t_var = m.strings.t("gui_designer.prop_var");
    let t_size = m.strings.t("gui_designer.prop_font_size");
    let t_bold = m.strings.t("gui_designer.prop_bold");
    let t_fg = m.strings.t("gui_designer.prop_text_color");
    let t_bg = m.strings.t("gui_designer.prop_bg_color");
    let t_bd = m.strings.t("gui_designer.prop_border_color");
    let t_pad = m.strings.t("gui_designer.prop_padding");
    let t_attr = m.strings.t("gui_designer.prop_extra_attr");
    let t_apply = m.strings.t("gui_designer.apply_json");
    let t_json_ok = m.strings.t("gui_designer.status_json_applied");
    let t_tips = m.strings.t("gui_designer.suggestions");

    ui.horizontal(|ui| {
        if ui.selectable_label(m.gui_designer.inspector_tab == 0, "Aa").on_hover_text(t_typo).clicked() {
            m.gui_designer.inspector_tab = 0;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 1, "🎨").on_hover_text(t_style).clicked() {
            m.gui_designer.inspector_tab = 1;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 2, "⚡").on_hover_text(t_lang).clicked() {
            m.gui_designer.inspector_tab = 2;
        }
    });
    ui.separator();

    let sel_id = m.gui_designer.selected_id;
    let tab = m.gui_designer.inspector_tab;
    if let Some(node) = m.gui_designer.root.find_mut(sel_id) {
        if tab == 0 {
            ui.horizontal(|ui| {
                ui.label(t_lbl);
                ui.text_edit_singleline(&mut node.label);
            });
            ui.horizontal(|ui| {
                ui.label(t_size);
                ui.add(egui::DragValue::new(&mut node.style.font_size).range(0.0..=64.0).speed(0.5));
                ui.checkbox(&mut node.style.bold, t_bold);
            });
            if let GuiWidgetKind::Table { headers, rows } = &mut node.kind {
                ui.horizontal(|ui| {
                    if ui.small_button("+ Col").clicked() {
                        headers.push(format!("Col {}", headers.len() + 1));
                        for r in rows.iter_mut() {
                            r.push("-".into());
                        }
                    }
                    if ui.small_button("+ Row").clicked() {
                        rows.push(vec!["Value".into(); headers.len().max(1)]);
                    }
                });
            }
        } else if tab == 1 {
            ui.horizontal(|ui| {
                ui.label(t_fg);
                ui.add(egui::TextEdit::singleline(&mut node.style.text_color).hint_text("#ffffff").desired_width(86.0));
            });
            ui.horizontal(|ui| {
                ui.label(t_bg);
                ui.add(egui::TextEdit::singleline(&mut node.style.bg_color).hint_text("#1e293b").desired_width(86.0));
            });
            ui.horizontal(|ui| {
                ui.label(t_bd);
                ui.add(egui::TextEdit::singleline(&mut node.style.border_color).hint_text("#3b82f6").desired_width(86.0));
            });
            ui.horizontal(|ui| {
                ui.label(t_pad);
                ui.add(egui::DragValue::new(&mut node.style.padding).range(0.0..=48.0).speed(1.0));
            });
        } else {
            ui.horizontal(|ui| {
                ui.label(t_var);
                ui.text_edit_singleline(&mut node.var_name);
            });
            ui.horizontal(|ui| {
                ui.label(t_attr);
                ui.add(egui::TextEdit::singleline(&mut node.extra_attr).hint_text("/submit.php / #id"));
            });
            if let GuiWidgetKind::Slider { min, max, value } = &mut node.kind {
                ui.horizontal(|ui| {
                    ui.label("Min/Max/Val:");
                    ui.add(egui::DragValue::new(min).speed(1.0));
                    ui.add(egui::DragValue::new(max).speed(1.0));
                    ui.add(egui::DragValue::new(value).speed(1.0));
                });
            }
            if let GuiWidgetKind::Image { src } = &mut node.kind {
                ui.horizontal(|ui| {
                    ui.label("Src:");
                    ui.text_edit_singleline(src);
                });
            }
        }
    }

    let is_de = m.strings.t("gui_designer.title") == "GUI-Designer";
    let tips = suggest_improvements(&m.gui_designer.root, m.gui_designer.target, is_de);
    if !tips.is_empty() {
        ui.separator();
        ui.label(RichText::new(format!("💡 {t_tips} ({})", tips.len())).small().strong());
        for tip in tips.iter().take(3) {
            ui.label(RichText::new(format!("• {tip}")).small().weak());
        }
    }

    ui.separator();
    if m.gui_designer.show_json {
        ui.add(
            egui::TextEdit::multiline(&mut m.gui_designer.json_draft)
                .font(egui::TextStyle::Monospace)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );
        if ui.small_button(t_apply).clicked() {
            match m.gui_designer.load_from_json() {
                Ok(()) => m.gui_designer.status_hint = t_json_ok.to_string(),
                Err(e) => m.gui_designer.status_hint = e,
            }
        }
    } else {
        let mut preview = m.gui_designer.generated_code();
        ui.add(
            egui::TextEdit::multiline(&mut preview)
                .font(egui::TextStyle::Monospace)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );
    }
}
