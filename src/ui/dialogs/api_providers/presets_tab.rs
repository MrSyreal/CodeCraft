use eframe::egui::{self, Margin, RichText, Rounding};
use crate::model::CodeCraftModel;

pub(super) fn render(
    ui: &mut egui::Ui,
    _ctx: &egui::Context,
    m: &mut CodeCraftModel,
    _is_en: bool,
) {
    let theme = crate::ui::theme::current(ui.ctx());
ui.label(
    RichText::new(m.strings.tr("Click a provider to add it to your list:", "Klicke auf einen Anbieter, um ihn zu deiner Liste hinzuzufügen:"))
        .size(11.5)
        .color(theme.text_bright),
);
ui.add_space(6.0);
for preset in crate::llm::preset_profiles() {
    egui::Frame::none()
        .fill(theme.bg_input)
        .rounding(Rounding::same(5.0))
        .inner_margin(Margin::symmetric(10.0, 6.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&preset.name).strong().color(theme.text_bright));
                    ui.label(
                        RichText::new(format!("{} · {} · ENV: {}", preset.kind_badge(), preset.model, preset.api_key_env))
                            .size(10.5)
                            .color(theme.text_muted),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(m.strings.tr("+ Add", "+ Hinzufügen"))
                                    .color(crate::ui::theme::contrast_on(theme.accent)),
                            )
                            .fill(theme.accent),
                        )
                        .clicked()
                    {
                        m.llm_profiles.push(preset);
                        m.selected_api_idx = m.llm_profiles.len() - 1;
                        m.api_dialog_tab = 0;
                        m.api_test_status = m.strings.tr("Preset added — enter API key & Save.", "Preset hinzugefügt — API-Key eintragen & Speichern.").into();
                    }
                });
            });
        });
    ui.add_space(4.0);
}
ui.add_space(4.0);
if ui.button(m.strings.add_openai_profile()).clicked() {
    m.llm_profiles.push(crate::llm::LlmProviderProfile {
        name: m.strings.tr("New Provider", "Neuer Provider").into(),
        kind: crate::llm::LlmProviderKind::OpenAiCompat,
        base_url: "http://127.0.0.1:1234/v1".into(),
        model: "local-model".into(),
        api_key_env: String::new(),
        api_key: String::new(),
    });
    m.selected_api_idx = m.llm_profiles.len() - 1;
    m.api_dialog_tab = 0;
}
}
