use eframe::egui::{self, Color32, RichText};
use crate::gui_designer::{parse_hex_color, GuiNode, GuiWidgetKind};

fn to_color(hex: &str) -> Option<Color32> {
    parse_hex_color(hex).map(|[r, g, b]| Color32::from_rgb(r, g, b))
}

fn styled_rt(text: &str, node: &GuiNode, default_size: Option<f32>) -> RichText {
    let mut rt = RichText::new(text);
    if node.style.font_size > 0.0 {
        rt = rt.size(node.style.font_size);
    } else if let Some(sz) = default_size {
        rt = rt.size(sz);
    }
    if node.style.bold {
        rt = rt.strong();
    }
    if let Some(col) = to_color(&node.style.text_color) {
        rt = rt.color(col);
    }
    rt
}

pub(super) fn render_preview_node(ui: &mut egui::Ui, node: &GuiNode, selected_id: &mut u64) {
    let mut frame = egui::Frame::default();
    if let Some(bg) = to_color(&node.style.bg_color) {
        frame = frame.fill(bg);
    }
    if let Some(border) = to_color(&node.style.border_color) {
        frame = frame.stroke(egui::Stroke::new(1.0_f32, border));
    }

    frame.show(ui, |ui| {
        if node.style.padding > 0.0 {
            ui.add_space(node.style.padding.min(24.0));
        }
        match &node.kind {
            GuiWidgetKind::Vertical => {
                ui.vertical(|ui| {
                    for c in &node.children {
                        render_preview_node(ui, c, selected_id);
                    }
                });
            }
            GuiWidgetKind::Horizontal => {
                ui.horizontal_wrapped(|ui| {
                    for c in &node.children {
                        render_preview_node(ui, c, selected_id);
                    }
                });
            }
            GuiWidgetKind::Heading => {
                if ui.label(styled_rt(&node.label, node, Some(17.0)).strong()).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::Label => {
                if ui.label(styled_rt(&node.label, node, None)).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::Button => {
                if ui.button(styled_rt(&node.label, node, None)).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::TextEdit => {
                let mut tmp = String::new();
                if ui.add(egui::TextEdit::singleline(&mut tmp).desired_width(140.0).hint_text(&node.label)).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::Checkbox => {
                let mut chk = false;
                if ui.checkbox(&mut chk, styled_rt(&node.label, node, None)).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::Slider { min, max, value } => {
                let mut val = *value;
                if ui.add(egui::Slider::new(&mut val, *min..=*max).text(&node.label)).clicked() {
                    *selected_id = node.id;
                }
            }
            GuiWidgetKind::Table { headers, rows } => {
                egui::Grid::new(format!("gui_prev_tbl_{}", node.id)).striped(true).show(ui, |ui| {
                    for h in headers {
                        ui.strong(h);
                    }
                    ui.end_row();
                    for r in rows {
                        for cell in r {
                            ui.label(cell);
                        }
                        ui.end_row();
                    }
                });
            }
            GuiWidgetKind::Separator => {
                ui.separator();
            }
            GuiWidgetKind::Image { src } => {
                if ui.label(RichText::new(format!("🖼 {} ({})", node.label, src)).weak()).clicked() {
                    *selected_id = node.id;
                }
            }
        }
    });
}
