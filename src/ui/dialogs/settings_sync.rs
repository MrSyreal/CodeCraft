use eframe::egui::{self, RichText};
use crate::controller;
use crate::model::CodeCraftModel;

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.show_settings_sync {
        return;
    }
    let mut open = m.show_settings_sync;
    egui::Window::new(m.strings.tr("Settings Sync", "Einstellungssynchronisierung"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label(
                RichText::new(m.strings.tr(
                    "Sync your theme, layout density, profile, and preferences via a local sync bundle (~/.config/codecraft/sync-bundle.json).",
                    "Synchronisiere Design, Layoutdichte, Profil und Einstellungen über ein lokales Sync-Paket (~/.config/codecraft/sync-bundle.json).",
                ))
                .size(12.0)
                .color(crate::ui::theme::current(ui.ctx()).text_muted),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(m.strings.tr("Account / Profile Name:", "Konto / Profilname:"));
                ui.text_edit_singleline(&mut m.settings_sync_account);
            });
            ui.checkbox(
                &mut m.settings_sync_enabled,
                m.strings.tr("Enable Settings Sync", "Einstellungssynchronisierung aktivieren"),
            );
            if !m.settings_sync_last.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Bundle: {}", m.settings_sync_last)).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
            }
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button(m.strings.tr("Sync Now (Export)", "Jetzt sichern (Export)")).clicked() {
                    m.settings_sync_enabled = true;
                    controller::export_settings_sync_bundle(m);
                }
                if ui.button(m.strings.tr("Restore (Import)", "Wiederherstellen (Import)")).clicked() {
                    controller::import_settings_sync_bundle(m, ctx);
                }
            });
        });
    m.show_settings_sync = open;
}
