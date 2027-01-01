mod action_bar;
mod banners;
mod changeset;

use eframe::egui::{self, Color32, Margin, RichText};
use crate::controller;
use crate::model::CodeCraftModel;

#[allow(unused_variables)]
pub(super) fn render_composer(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, compact: bool, screen_w: f32) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
                // Unten fest verankerter Composer (überlappt niemals den Chat-Verlauf)
                egui::TopBottomPanel::bottom("chat_composer_panel")
                    .resizable(false)
                    .frame(egui::Frame::none().inner_margin(Margin {
                        left: 0.0,
                        right: 0.0,
                        top: 6.0,
                        bottom: 0.0,
                    }))
                    .show_inside(ui, |ui| {
                        banners::render_banners(ui, m, is_en);
                        ui.separator();
                        action_bar::render_action_bar(ui, m, is_en);

                        ui.add_space(4.0);
                        let r = ui.add(
                            egui::TextEdit::multiline(&mut m.chat_input)
                                .desired_width(f32::INFINITY)
                                .desired_rows(3)
                                .hint_text(m.strings.t("tr.task_question_or_command_e_g_fix_explain_af8265")),
                        );
                        crate::ui::clipboard_menu::attach_text_edit_context_menu(
                            &r,
                            &mut m.chat_input,
                            m.strings.t("tr.en_9cfefe") == "en",
                        );
                        if m.focus_chat_input {
                            r.request_focus();
                            m.focus_chat_input = false;
                        }
                        if r.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            controller::send_agent_message(m, None);
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(m.strings.t("tr.enter_send_shift_enter_newline_a56f3d"))
                                .size(10.0)
                                .color(crate::ui::theme::current(ui.ctx()).text_muted),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !m.agent_busy,
                                        egui::Button::new(
                                            RichText::new(m.strings.t("tr.send_94966d"))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(crate::ui::theme::current(ui.ctx()).accent),
                                    )
                                    .clicked()
                                {
                                    controller::send_agent_message(m, None);
                                }
                                if m.agent_busy
                                    && ui
                                    .add(
                                        egui::Button::new(
                                            RichText::new(m.strings.t("tr.stop_11a755"))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(Color32::from_rgb(180, 60, 60)),
                                    )
                                    .on_hover_text(m.strings.t("tr.cancel_running_request_fb61f3"))
                                    .clicked()
                                {
                                    m.agent_rx = None;
                                    m.agent_busy = false;
                                    m.status_message = m
                                        .strings
                                        .t("tr.agent_request_cancelled_2cc5d3")
                                        .into();
                                }
                            });
                        });
                    });

}
