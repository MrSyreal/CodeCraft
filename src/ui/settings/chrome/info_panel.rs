use super::info_texts::setting_help_details;
use crate::model::CodeCraftModel;
use eframe::egui::{self, Color32, RichText, Stroke};

#[derive(Clone, Debug, Default)]
pub(super) struct SettingInfo {
    pub id: String,
    pub title: String,
    pub desc: String,
    pub modified: bool,
}

pub(super) fn focused_info_id() -> egui::Id {
    egui::Id::new("cc_settings_focused_info")
}

pub(super) fn render_info_panel(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &CodeCraftModel,
    cat_title: &str,
    active_sub: &str,
) {
    let pal = crate::ui::theme::current(ctx);
    let info: Option<SettingInfo> = ctx.data(|d| d.get_temp(focused_info_id()));

    ui.label(
        RichText::new(m.strings.t("tr.setting_details_1da43e"))
            .strong()
            .size(13.0)
            .color(pal.text_bright),
    );
    ui.separator();
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("settings_info_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if let Some(info) = info {
                ui.label(RichText::new(&info.title).strong().size(12.5).color(pal.text_bright));
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    egui::Frame::none()
                        .fill(pal.bg_input)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(egui::Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(6.0, 3.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(&info.id).monospace().size(10.5).color(pal.accent));
                        });
                    if ui
                        .small_button("📋")
                        .on_hover_text(m.strings.t("tr.copy_settings_json_key_e26b12"))
                        .clicked()
                    {
                        ctx.copy_text(info.id.clone());
                    }
                });
                ui.add_space(6.0);

                let status_lbl = if info.modified {
                    m.strings.t("tr.status_modified_e0eb9e")
                } else {
                    m.strings.t("tr.status_default_bb46a0")
                };
                ui.label(
                    RichText::new(status_lbl)
                        .size(11.0)
                        .color(if info.modified { pal.accent } else { pal.text_muted }),
                );
                ui.add_space(8.0);

                let is_en = m.strings.t("tr.en_9cfefe") == "en";
                let (long_desc, hint) = setting_help_details(&info.id, is_en);
                ui.label(RichText::new(m.strings.t("tr.overview_3b8782")).strong().size(11.5).color(pal.text_bright));
                ui.add(egui::Label::new(RichText::new(&info.desc).size(11.5).color(pal.text_muted)).wrap());
                ui.add_space(8.0);

                ui.label(RichText::new(m.strings.t("tr.explanation_b72ac1")).strong().size(11.5).color(pal.text_bright));
                ui.add(egui::Label::new(RichText::new(long_desc).size(11.5).color(pal.text_bright)).wrap());
                ui.add_space(10.0);

                egui::Frame::none()
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0_f32, pal.border))
                    .rounding(egui::Rounding::same(5.0))
                    .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(RichText::new(hint).size(11.0).color(pal.text_muted)).wrap());
                    });
            } else {
                ui.label(RichText::new(cat_title).strong().size(12.5).color(pal.text_bright));
                if !active_sub.is_empty() {
                    ui.label(RichText::new(active_sub).monospace().size(10.5).color(pal.accent));
                }
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        RichText::new(m.strings.t("tr.hover_or_click_any_setting_card_in_the_center_pane_e41d48"))
                        .size(11.5)
                        .color(pal.text_muted),
                    )
                    .wrap(),
                );
            }
        });
}
