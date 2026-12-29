use super::storage;
use crate::model::CodeCraftModel;
use eframe::egui::{self, Color32, RichText};

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    workspace_scope: bool,
    json_buf: &mut String,
    json_err: &mut String,
) {
    let target_path = if workspace_scope {
        storage::workspace_settings_path(m).unwrap_or_else(storage::user_settings_path)
    } else {
        storage::user_settings_path()
    };
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(target_path.display().to_string())
                .monospace()
                .size(11.5)
                .color(crate::ui::theme::current(ui.ctx()).text_muted),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .button(
                    m.strings
                        .tr("💾 Apply & Save JSON", "💾 JSON anwenden & speichern"),
                )
                .clicked()
            {
                match serde_json::from_str::<serde_json::Value>(json_buf) {
                    Ok(_) => {
                        if let Some(parent) = target_path.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if std::fs::write(&target_path, json_buf.as_str()).is_ok() {
                            storage::load_settings_json(ctx, m);
                            json_err.clear();
                            m.status_message = m
                                .strings
                                .tr("JSON settings applied.", "JSON-Einstellungen übernommen.")
                                .into();
                        }
                    }
                    Err(e) => {
                        *json_err = format!("{} {}", m.strings.t("settings.json_error"), e);
                    }
                }
            }
            if ui
                .button(m.strings.tr("↻ Regenerate from UI", "↻ Aus UI erzeugen"))
                .clicked()
            {
                *json_buf = storage::build_settings_json_string(ctx, m, workspace_scope);
                json_err.clear();
            }
        });
    });
    if !json_err.is_empty() {
        ui.label(
            RichText::new(json_err.as_str())
                .color(Color32::from_rgb(244, 135, 113))
                .size(11.5),
        );
    }
    ui.add_space(4.0);
    egui::ScrollArea::vertical()
        .id_salt("settings_json_scroll")
        .show(ui, |ui| {
            ui.add(
                egui::TextEdit::multiline(json_buf)
                    .code_editor()
                    .desired_width(f32::INFINITY)
                    .desired_rows(24),
            );
        });
}
