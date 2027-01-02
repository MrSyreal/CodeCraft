use crate::gui_designer::{parse_hex_color, suggest_improvements, GuiWidgetKind};
use crate::model::CodeCraftModel;
use eframe::egui::{self, RichText};

/// Farbzeile: Projekt-Farbvariablen (`{{key}}`) als Auswahl, dazu Picker und Hex-Feld.
/// `fallback` dient nur als Startwert des Pickers, solange kein Wert gesetzt ist.
fn color_row(ui: &mut egui::Ui, label: &str, hex: &mut String, fallback: [u8; 3], hint: &str, project_colors: &[(String, String)]) {
    ui.horizontal(|ui| {
        ui.label(label);
        if !project_colors.is_empty() {
            let current = project_colors
                .iter()
                .find(|(key, _)| *hex == format!("{{{{{key}}}}}"))
                .map(|(key, _)| format!("{{{{{key}}}}}"))
                .unwrap_or_else(|| "—".to_string());
            egui::ComboBox::from_id_salt(label)
                .selected_text(current)
                .width(78.0)
                .show_ui(ui, |ui| {
                    for (key, value) in project_colors {
                        let tag = format!("{{{{{key}}}}}");
                        if ui.selectable_label(*hex == tag, format!("{tag} {value}")).clicked() {
                            *hex = tag;
                        }
                    }
                });
        }
        let mut rgb = parse_hex_color(hex).unwrap_or(fallback);
        if ui.color_edit_button_srgb(&mut rgb).changed() {
            *hex = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        }
        ui.add(
            egui::TextEdit::singleline(hex)
                .hint_text(hint)
                .desired_width(78.0),
        );
        if !hex.is_empty() && ui.small_button("x").on_hover_text("Farbe zurücksetzen").clicked() {
            hex.clear();
        }
    });
}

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

    ui.horizontal_wrapped(|ui| {
        if ui.selectable_label(m.gui_designer.inspector_tab == 0, "Typo").on_hover_text(t_typo).clicked() {
            m.gui_designer.inspector_tab = 0;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 1, "Style").on_hover_text(t_style).clicked() {
            m.gui_designer.inspector_tab = 1;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 2, "Attr").on_hover_text(t_lang).clicked() {
            m.gui_designer.inspector_tab = 2;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 3, "Ausgabe").on_hover_text("Code / JSON / Hinweise").clicked() {
            m.gui_designer.inspector_tab = 3;
        }
        if ui.selectable_label(m.gui_designer.inspector_tab == 4, "Vars").on_hover_text("Globale Projekt-Variablen ({{key}})").clicked() {
            m.gui_designer.inspector_tab = 4;
        }
    });
    ui.separator();

    let sel_id = m.gui_designer.selected_id;
    let tab = m.gui_designer.inspector_tab;
    let ws_root = m.workspace_root.clone();
    m.vars.ensure_loaded(ws_root.as_deref());
    let project_colors: Vec<(String, String)> = m
        .vars
        .items
        .iter()
        .filter(|i| i.kind == crate::variables::VarKind::Color)
        .map(|i| (i.key.clone(), i.value.clone()))
        .collect();

    if tab == 4 {
        let ws = m.workspace_root.clone();
        m.vars.ensure_loaded(ws.as_deref());
        let mut changed = false;
        let mut remove_idx: Option<usize> = None;
        ui.label(RichText::new("Nutze {{key}} in Texten & Farben").small().weak());
        for (idx, item) in m.vars.items.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{{{{{}}}}}", item.key)).monospace().small());
                if item.kind == crate::variables::VarKind::Color {
                    let mut rgb = parse_hex_color(&item.value).unwrap_or([59, 130, 246]);
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        item.value = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                        changed = true;
                    }
                }
                if ui.add(egui::TextEdit::singleline(&mut item.value).desired_width(92.0)).changed() {
                    changed = true;
                }
                if ui.small_button("x").clicked() {
                    remove_idx = Some(idx);
                }
            });
        }
        if let Some(i) = remove_idx {
            m.vars.items.remove(i);
            changed = true;
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut m.vars.draft_key).hint_text("name").desired_width(68.0));
            ui.add(egui::TextEdit::singleline(&mut m.vars.draft_val).hint_text("wert").desired_width(72.0));
            egui::ComboBox::from_id_salt("var_kind_add")
                .selected_text(m.vars.draft_kind.label())
                .width(64.0)
                .show_ui(ui, |ui| {
                    for k in crate::variables::VarKind::ALL {
                        ui.selectable_value(&mut m.vars.draft_kind, k, k.label());
                    }
                });
            if ui.small_button("+").clicked() && !m.vars.draft_key.trim().is_empty() {
                let k = m.vars.draft_key.clone();
                let v = m.vars.draft_val.clone();
                let kind = m.vars.draft_kind;
                m.vars.set(k, v, kind);
                m.vars.draft_key.clear();
                m.vars.draft_val.clear();
                changed = true;
            }
        });
        if changed {
            m.vars.save(ws.as_deref());
        }
        return;
    }

    if tab < 3 {
        if let Some(node) = m.gui_designer.root.find_mut(sel_id) {
            ui.label(
                RichText::new(format!("{} (#{} · {})", node.label, node.id, node.kind.display_name()))
                    .small()
                    .weak(),
            );
            ui.add_space(2.0);

            if tab == 0 {
                ui.horizontal(|ui| {
                    ui.label(t_lbl);
                    ui.text_edit_singleline(&mut node.label);
                });
                ui.horizontal(|ui| {
                    ui.label(t_size);
                    ui.add(
                        egui::DragValue::new(&mut node.style.font_size)
                            .range(0.0..=64.0)
                            .speed(0.5)
                            .custom_formatter(|v, _| {
                                if v <= 0.5 {
                                    "Auto".into()
                                } else {
                                    format!("{v:.1} pt")
                                }
                            }),
                    );
                    if node.style.font_size <= 0.5 {
                        if ui.small_button("14").on_hover_text("Auf 14 pt setzen").clicked() {
                            node.style.font_size = 14.0;
                        }
                    } else if ui.small_button("Auto").on_hover_text("Auf Auto zurücksetzen").clicked() {
                        node.style.font_size = 0.0;
                    }
                    ui.checkbox(&mut node.style.bold, t_bold);
                });
                if let GuiWidgetKind::Table { headers, rows } = &mut node.kind {
                    ui.horizontal(|ui| {
                        if ui.small_button("+ Spalte").clicked() {
                            headers.push(format!("Col {}", headers.len() + 1));
                            for r in rows.iter_mut() {
                                r.push("-".into());
                            }
                        }
                        if ui.small_button("+ Zeile").clicked() {
                            rows.push(vec!["Value".into(); headers.len().max(1)]);
                        }
                    });
                }
            } else if tab == 1 {
                color_row(ui, t_fg, &mut node.style.text_color, [255, 255, 255], "#ffffff", &project_colors);
                color_row(ui, t_bg, &mut node.style.bg_color, [30, 41, 59], "#1e293b", &project_colors);
                color_row(ui, t_bd, &mut node.style.border_color, [59, 130, 246], "#3b82f6", &project_colors);
                ui.horizontal(|ui| {
                    ui.label(t_pad);
                    ui.add(
                        egui::DragValue::new(&mut node.style.padding)
                            .range(0.0..=48.0)
                            .speed(1.0)
                            .suffix(" px"),
                    );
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
                if matches!(node.kind, GuiWidgetKind::Button) {
                    let hint = node.click_handler();
                    ui.horizontal(|ui| {
                        ui.label("Klick-Handler:");
                        ui.add(egui::TextEdit::singleline(&mut node.on_click).hint_text(hint));
                    });
                }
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
        return;
    }

    let tips = suggest_improvements(&m.gui_designer.root, m.gui_designer.target, &m.strings);
    if !tips.is_empty() {
        egui::CollapsingHeader::new(format!("{t_tips} ({})", tips.len()))
            .default_open(false)
            .show(ui, |ui| {
                for tip in tips.iter().take(5) {
                    ui.label(RichText::new(format!("- {tip}")).small().weak());
                }
            });
        ui.separator();
    }

    ui.horizontal(|ui| {
        if ui.selectable_label(!m.gui_designer.show_json, "Code").clicked() {
            m.gui_designer.show_json = false;
        }
        if ui.selectable_label(m.gui_designer.show_json, "JSON").clicked() {
            m.gui_designer.show_json = true;
            m.gui_designer.sync_json_draft();
        }
        if ui.small_button("Kopieren").clicked() {
            let txt = if m.gui_designer.show_json {
                m.gui_designer.json_draft.clone()
            } else {
                m.gui_designer.generated_code()
            };
            ui.ctx().copy_text(txt);
            m.gui_designer.status_hint = "In Zwischenablage kopiert".into();
        }
    });

    if m.gui_designer.show_json {
        ui.add(
            egui::TextEdit::multiline(&mut m.gui_designer.json_draft)
                .font(egui::TextStyle::Monospace)
                .desired_rows(10)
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
                .desired_rows(10)
                .desired_width(f32::INFINITY),
        );
    }
}
