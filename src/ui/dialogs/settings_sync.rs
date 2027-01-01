use eframe::egui::{self, RichText};
use crate::controller;
use crate::model::CodeCraftModel;

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.show_settings_sync {
        return;
    }
    let mut open = m.show_settings_sync;
    egui::Window::new(m.strings.t("tr.settings_sync_b8b390"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                RichText::new(m.strings.t("tr.sync_your_theme_layout_density_profile_and_prefere_1c9905"))
                .size(12.0)
                .color(crate::ui::theme::current(ui.ctx()).text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(m.strings.t("tr.account_profile_name_84e0f1"));
                ui.text_edit_singleline(&mut m.settings_sync_account);
            });
            ui.checkbox(
                &mut m.settings_sync_enabled,
                m.strings.t("tr.enable_settings_sync_ff6cf0"),
            );
            if !m.settings_sync_last.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Bundle: {}", m.settings_sync_last)).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(m.strings.t("tr.sync_now_export_e248dd")).clicked() {
                    m.settings_sync_enabled = true;
                    controller::export_settings_sync_bundle(m);
                }
                if ui.button(m.strings.t("tr.restore_import_4be2cf")).clicked() {
                    controller::import_settings_sync_bundle(m, ctx);
                }
            });
        });
    m.show_settings_sync = open;
}
