use super::icons::{icon_button, ToolIcon};
use crate::gui_designer::GuiWidgetKind;
use crate::model::CodeCraftModel;
use eframe::egui;

pub(super) const GRP_LAYOUT: u8 = 0b0001;
pub(super) const GRP_TEXT_MEDIA: u8 = 0b0010;
pub(super) const GRP_INPUT: u8 = 0b0100;
pub(super) const GRP_DATA: u8 = 0b1000;

fn default_table_kind() -> GuiWidgetKind {
    GuiWidgetKind::Table {
        headers: vec!["Col 1".into(), "Col 2".into()],
        rows: vec![vec!["A1".into(), "B1".into()], vec!["A2".into(), "B2".into()]],
    }
}

fn form_table_kind() -> GuiWidgetKind {
    GuiWidgetKind::Table {
        headers: vec!["Feld".into(), "Wert".into()],
        rows: vec![vec!["Name".into(), "".into()], vec!["E-Mail".into(), "".into()]],
    }
}

fn render_groups(ui: &mut egui::Ui, m: &mut CodeCraftModel, accent: egui::Color32, is_de: bool) {
    let g = m.gui_designer.toolbox_groups;
    if g & GRP_LAYOUT != 0 {
        if icon_button(ui, ToolIcon::Row, if is_de { "Zeile (Horizontal)" } else { "Row (Horizontal)" }, accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Horizontal);
        }
        if icon_button(ui, ToolIcon::Col, if is_de { "Spalte (Vertikal)" } else { "Column (Vertical)" }, accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Vertical);
        }
        if icon_button(ui, ToolIcon::Card, "Card / Panel", accent).clicked() {
            m.gui_designer.add_card_preset();
        }
        if icon_button(ui, ToolIcon::Separator, if is_de { "Trennlinie" } else { "Separator" }, accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Separator);
        }
        ui.separator();
    }
    if g & GRP_TEXT_MEDIA != 0 {
        if icon_button(ui, ToolIcon::Heading, if is_de { "Überschrift (H1)" } else { "Heading (H1)" }, accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Heading);
        }
        if icon_button(ui, ToolIcon::Label, "Text-Label", accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Label);
        }
        if icon_button(ui, ToolIcon::Image, if is_de { "Bild einfügen" } else { "Insert Image" }, accent).clicked() {
            let src = super::media::pick_image_path(m.workspace_root.as_deref()).unwrap_or_else(|| "logo.png".into());
            m.gui_designer.add_widget(GuiWidgetKind::Image { src });
        }
        ui.separator();
    }
    if g & GRP_INPUT != 0 {
        if icon_button(ui, ToolIcon::Button, "Button", accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Button);
        }
        if icon_button(ui, ToolIcon::Input, if is_de { "Textfeld (Input)" } else { "Text Input" }, accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::TextEdit);
        }
        if icon_button(ui, ToolIcon::Checkbox, "Checkbox", accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Checkbox);
        }
        if icon_button(ui, ToolIcon::Slider, "Slider (0..100)", accent).clicked() {
            m.gui_designer.add_widget(GuiWidgetKind::Slider { min: 0.0, max: 100.0, value: 50.0 });
        }
        ui.separator();
    }
    if g & GRP_DATA != 0 {
        if icon_button(ui, ToolIcon::Table, if is_de { "Datentabelle" } else { "Data Table" }, accent).clicked() {
            m.gui_designer.add_widget(default_table_kind());
        }
        if icon_button(ui, ToolIcon::Form, if is_de { "Formular-Tabelle" } else { "Form Table" }, accent).clicked() {
            m.gui_designer.add_widget(form_table_kind());
        }
    }

    ui.menu_button("+", |ui| {
        let mut toggle = |bit: u8, name: &str| {
            let mut on = m.gui_designer.toolbox_groups & bit != 0;
            if ui.checkbox(&mut on, name).changed() {
                if on { m.gui_designer.toolbox_groups |= bit; } else { m.gui_designer.toolbox_groups &= !bit; }
            }
        };
        toggle(GRP_LAYOUT, "Layout");
        toggle(GRP_TEXT_MEDIA, if is_de { "Text & Medien" } else { "Text & Media" });
        toggle(GRP_INPUT, if is_de { "Eingabe" } else { "Inputs" });
        toggle(GRP_DATA, if is_de { "Daten & Tabellen" } else { "Data & Tables" });
        ui.separator();
        ui.checkbox(&mut m.gui_designer.toolbox_vertical, if is_de { "Links vertikal docken" } else { "Dock vertically left" });
    })
    .response
    .on_hover_text(if is_de { "Werkzeug-Module anpassen" } else { "Customize toolbox modules" });
}

pub(super) fn render_toolbox_body(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let accent = crate::ui::theme::current(ui.ctx()).accent;
    let is_de = m.strings.t("gui_designer.title") == "GUI-Designer";
    if m.gui_designer.toolbox_vertical && !m.gui_designer.toolbox_detached {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            render_groups(ui, m, accent, is_de);
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            render_groups(ui, m, accent, is_de);
        });
    }
}
