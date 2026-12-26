use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;

use super::widgets::*;


pub(super) fn render_ports_tab(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
                        if m.forwarded_ports.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(
                                    m.strings.tr("No forwarded ports. Forward a port to access your locally running services over the internet.", "Keine weitergeleiteten Ports. Leiten Sie einen Port weiter, um über das Internet auf Ihre lokal ausgeführten Dienste zuzugreifen."),
                                )
                                .size(12.0)
                                .color(crate::ui::theme::current(ui.ctx()).text_bright),
                            );
                            ui.add_space(8.0);
                            if ui
                                .add(
                                    egui::Button::new(
                                        RichText::new("   Weiterleiten eines Ports   ").color(Color32::WHITE),
                                    )
                                    .fill(BG_BUTTON_BLUE),
                                )
                                .clicked()
                            {
                                m.show_port_dialog = true;
                            }
                        } else {
                            ui.horizontal(|ui| {
                                if ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new("+ Weiterleiten eines Ports").color(Color32::WHITE),
                                        )
                                        .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    m.show_port_dialog = true;
                                }
                                if ui.small_button(m.strings.tr("↻ Check Status", "↻ Status prüfen")).clicked() {
                                    for p in &mut m.forwarded_ports {
                                        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], p.port));
                                        p.active = std::net::TcpStream::connect_timeout(
                                            &addr,
                                            std::time::Duration::from_millis(120),
                                        )
                                        .is_ok();
                                    }
                                }
                            });
                            ui.add_space(6.0);
                            let mut remove_idx: Option<usize> = None;
                            egui::Grid::new("ports_table_grid")
                                .num_columns(4)
                                .spacing([18.0, 4.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("Port").strong().color(crate::ui::theme::current(ui.ctx()).text_muted));
                                    ui.label(RichText::new("Name").strong().color(crate::ui::theme::current(ui.ctx()).text_muted));
                                    ui.label(RichText::new("Status").strong().color(crate::ui::theme::current(ui.ctx()).text_muted));
                                    ui.label(RichText::new("Aktionen").strong().color(crate::ui::theme::current(ui.ctx()).text_muted));
                                    ui.end_row();

                                    for (idx, p) in m.forwarded_ports.iter().enumerate() {
                                        ui.label(RichText::new(p.port.to_string()).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                        ui.label(RichText::new(&p.label).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                        let (st_txt, st_col) = if p.active {
                                            ("● Aktiv", Color32::from_rgb(80, 200, 120))
                                        } else {
                                            ("○ Inaktiv", crate::ui::theme::current(ui.ctx()).text_muted)
                                        };
                                        ui.label(RichText::new(st_txt).color(st_col));
                                        ui.horizontal(|ui| {
                                            if ui.small_button(m.strings.tr("Open", "Öffnen")).on_hover_text(m.strings.tr("Open in browser", "Im Browser öffnen")).clicked() {
                                                let url = format!("http://127.0.0.1:{}", p.port);
                                                let _ = std::process::Command::new("xdg-open").arg(url).spawn();
                                            }
                                            if ui.small_button("✖").on_hover_text("Port entfernen").clicked() {
                                                remove_idx = Some(idx);
                                            }
                                        });
                                        ui.end_row();
                                    }
                                });
                            if let Some(idx) = remove_idx {
                                m.forwarded_ports.remove(idx);
                            }
                        }
}
