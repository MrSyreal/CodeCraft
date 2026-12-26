use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_port_dialog {
        let mut close_port = false;
        let mut add_port = false;
        egui::Window::new("Port weiterleiten")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("add_port_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(m.strings.port_hint());
                    ui.text_edit_singleline(&mut m.new_port_input);
                    ui.end_row();

                    ui.label(m.strings.name_optional_label());
                    ui.text_edit_singleline(&mut m.new_port_label);
                    ui.end_row();
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(m.strings.tr("Add", "Hinzufügen")).color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent))
                        .clicked()
                    {
                        add_port = true;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_port = true;
                    }
                });
            });
        if add_port {
            if let Ok(port_num) = m.new_port_input.trim().parse::<u16>() {
                let label = if m.new_port_label.trim().is_empty() {
                    format!("Dienst {}", port_num)
                } else {
                    m.new_port_label.trim().to_string()
                };
                let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port_num));
                let active = std::net::TcpStream::connect_timeout(
                    &addr,
                    std::time::Duration::from_millis(120),
                )
                .is_ok();
                m.forwarded_ports.push(crate::model::ForwardedPort {
                    port: port_num,
                    label,
                    active,
                });
                m.new_port_input.clear();
                m.new_port_label.clear();
                close_port = true;
            }
        }
        if close_port {
            m.show_port_dialog = false;
        }
    }

}
