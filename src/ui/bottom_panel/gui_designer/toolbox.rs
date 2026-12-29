use eframe::egui::{self, RichText};
use crate::gui_designer::GuiWidgetKind;
use crate::model::CodeCraftModel;

fn default_table_kind() -> GuiWidgetKind {
    GuiWidgetKind::Table {
        headers: vec!["Col 1".into(), "Col 2".into()],
        rows: vec![vec!["A1".into(), "B1".into()], vec!["A2".into(), "B2".into()]],
    }
}

pub(super) fn render_toolbox_body(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let items: [(&str, &str, GuiWidgetKind); 11] = [
        ("▤", "gui_designer.add_row", GuiWidgetKind::Horizontal),
        ("▥", "gui_designer.add_col", GuiWidgetKind::Vertical),
        ("H", "gui_designer.add_heading", GuiWidgetKind::Heading),
        ("T", "gui_designer.add_label", GuiWidgetKind::Label),
        ("▭", "gui_designer.add_button", GuiWidgetKind::Button),
        ("⌨", "gui_designer.add_text_edit", GuiWidgetKind::TextEdit),
        ("☑", "gui_designer.add_checkbox", GuiWidgetKind::Checkbox),
        ("🎚", "gui_designer.add_slider", GuiWidgetKind::Slider { min: 0.0, max: 100.0, value: 50.0 }),
        ("⊞", "gui_designer.add_table", default_table_kind()),
        ("—", "gui_designer.add_separator", GuiWidgetKind::Separator),
        ("🖼", "gui_designer.add_image", GuiWidgetKind::Image { src: "logo.png".into() }),
    ];

    ui.horizontal_wrapped(|ui| {
        for (icon, key, kind) in items {
            let tip = m.strings.t(key);
            if ui.add(egui::Button::new(RichText::new(icon).size(15.0)).min_size(egui::vec2(30.0, 26.0)))
                .on_hover_text(tip)
                .clicked()
            {
                m.gui_designer.add_widget(kind);
            }
        }
    });
}
