use eframe::egui::{self, Color32, Margin, RichText, Rounding};
use crate::model::CodeCraftModel;
use crate::ui::clipboard_menu::attach_text_edit_context_menu;
use super::ollama;

pub(super) fn render(
    ui: &mut egui::Ui,
    _ctx: &egui::Context,
    m: &mut CodeCraftModel,
    sub_tab: &mut u8,
    installed_models: &[ollama::InstalledOllamaModel],
    is_en: bool,
) -> Option<usize> {
    let theme = crate::ui::theme::current(ui.ctx());
    let _remove_idx: Option<usize> = None;
    let mut remove_idx: Option<usize> = None;
ui.horizontal(|ui| {
    let local_cnt = m
        .llm_profiles
        .iter()
        .filter(|p| matches!(p.kind, crate::llm::LlmProviderKind::Ollama))
        .count();
    let api_ready_cnt = m
        .llm_profiles
        .iter()
        .filter(|p| !matches!(p.kind, crate::llm::LlmProviderKind::Ollama) && p.is_ready())
        .count();
    ui.selectable_value(sub_tab, 0, format!("{} ({})", m.strings.tr("Local Models", "Lokale Modelle"), local_cnt));
    ui.selectable_value(sub_tab, 1, format!("{} ({})", m.strings.tr("API Providers", "API-Anbieter"), api_ready_cnt));
});
ui.add_space(4.0);

let visible_indices: Vec<usize> = m
    .llm_profiles
    .iter()
    .enumerate()
    .filter_map(|(idx, p)| {
        let is_local = matches!(p.kind, crate::llm::LlmProviderKind::Ollama);
        match sub_tab {
            0 if is_local => Some(idx),
            1 if !is_local && p.is_ready() => Some(idx),
            _ => None,
        }
    })
    .collect();

if visible_indices.is_empty() {
    let msg = if *sub_tab == 0 {
        m.strings.tr("No local Ollama profile yet. Switch to 'Local AI' or '+ Add'.", "Noch kein lokales Ollama-Profil vorhanden. Wechsle zu 'Lokale KI' oder '+ Hinzufügen'.")
    } else {
        m.strings.tr("No API provider with a configured key yet. Add one under '+ Add'.", "Noch kein API-Anbieter mit hinterlegtem Key eingerichtet. Trage unter '+ Hinzufügen' einen Key ein.")
    };
    ui.label(RichText::new(msg).size(11.5).color(theme.text_muted));
} else {
    if !visible_indices.contains(&m.selected_api_idx) {
        m.selected_api_idx = visible_indices[0];
    }
    if *sub_tab == 1 {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(m.strings.tr("Configured APIs:", "Eingerichtete APIs:")).size(11.0).color(theme.text_muted));
            let picked_api_idx = if visible_indices.contains(&m.selected_api_idx) {
                m.selected_api_idx
            } else {
                visible_indices[0]
            };
            let picked_label = m
                .llm_profiles
                .get(picked_api_idx)
                .map(|pr| format!("{} · {}", pr.name, pr.model))
                .unwrap_or_default();
            egui::ComboBox::from_id_salt("cc_ready_apis_dropdown")
                .selected_text(picked_label)
                .width(290.0)
                .height(260.0)
                .show_ui(ui, |ui| {
                    for &idx in &visible_indices {
                        let pr = &m.llm_profiles[idx];
                        let star = if idx == m.active_llm_profile { " ★" } else { "" };
                        let lbl = format!("{}{} ({})", pr.name, star, pr.model);
                        if ui.selectable_label(picked_api_idx == idx, lbl).clicked() {
                            m.selected_api_idx = idx;
                        }
                    }
                });
            if ui.small_button(m.strings.tr("Set Primary", "Als Primär")).clicked() {
                m.active_llm_profile = picked_api_idx;
                if let Some(pr) = m.llm_profiles.get(picked_api_idx) {
                    m.api_test_status = format!("✔ {}: {} ({})", m.strings.tr("Primary API active", "Primär-API aktiv"), pr.name, pr.model);
                }
            }
            if ui.small_button(m.strings.tr("Set Fallback", "Als Fallback")).clicked() {
                if let Some(pr) = m.llm_profiles.get(picked_api_idx) {
                    m.fallback_model = pr.model.clone();
                    m.api_test_status = format!("✔ {}: {}", m.strings.tr("Fallback model set", "Fallback-Modell gesetzt"), pr.model);
                }
            }
        });
        ui.add_space(4.0);
    }
    if *sub_tab == 0 && !installed_models.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(m.strings.tr("Installed Models:", "Installierte Modelle:")).size(11.0).color(theme.text_muted));
            let active_model = m
                .llm_profiles
                .get(m.active_llm_profile)
                .map(|pr| pr.model.as_str())
                .unwrap_or("");
            let mut picked_local = installed_models
                .iter()
                .find(|it| it.name == active_model)
                .map(|it| it.name.clone())
                .unwrap_or_else(|| installed_models[0].name.clone());
            egui::ComboBox::from_id_salt("cc_installed_models_dropdown")
                .selected_text(format!("{} ({})", picked_local, m.strings.tr("installed", "installiert")))
                .width(290.0)
                .height(260.0)
                .show_ui(ui, |ui| {
                    for it in installed_models {
                        let lbl = if it.size_label.is_empty() {
                            it.name.clone()
                        } else {
                            format!("{}  ({})", it.name, it.size_label)
                        };
                        if ui.selectable_label(picked_local == it.name, lbl).clicked() {
                            picked_local = it.name.clone();
                            if let Some(prof) = m.llm_profiles.get_mut(m.selected_api_idx) {
                                prof.model = it.name.clone();
                            }
                        }
                    }
                });
            if ui.small_button(m.strings.tr("Set Primary", "Als Primär")).clicked() {
                if let Some(idx) = m.llm_profiles.iter().position(|pr| matches!(pr.kind, crate::llm::LlmProviderKind::Ollama)) {
                    m.llm_profiles[idx].model = picked_local.clone();
                    m.active_llm_profile = idx;
                    m.api_test_status = format!("✔ {}: {}", m.strings.tr("Primary model set", "Primär-Modell gesetzt"), picked_local);
                }
            }
            if ui.small_button(m.strings.tr("Set Fallback", "Als Fallback")).clicked() {
                m.fallback_model = picked_local.clone();
                m.api_test_status = format!("✔ {}: {}", m.strings.tr("Fallback model set", "Fallback-Modell gesetzt"), picked_local);
            }
        });
        ui.add_space(4.0);
    }
    ui.horizontal_wrapped(|ui| {
        for &idx in &visible_indices {
            let p = &m.llm_profiles[idx];
            let active_mark = if idx == m.active_llm_profile { " ★" } else { "" };
            let label = format!("● {}{} [{}]", p.name, active_mark, p.kind_badge());
            let is_sel = m.selected_api_idx == idx;
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(11.5)
                    .color(if is_sel {
                        crate::ui::theme::contrast_on(theme.accent)
                    } else {
                        Color32::from_rgb(137, 209, 133)
                    }),
            )
            .fill(if is_sel { theme.accent } else { theme.bg_input });
            if ui.add(btn).clicked() {
                m.selected_api_idx = idx;
            }
        }
    });
}

ui.add_space(8.0);
ui.separator();
ui.add_space(4.0);

let profiles_len = m.llm_profiles.len();
let mut set_fallback_from_profile: Option<String> = None;
if let Some(p) = m.llm_profiles.get_mut(m.selected_api_idx) {
    let is_sel_idx = m.selected_api_idx;
    egui::Frame::none()
        .fill(theme.bg_input)
        .rounding(Rounding::same(6.0))
        .inner_margin(Margin::same(10.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let status_txt = if p.is_ready() {
                    RichText::new(m.strings.tr("● Ready", "● Einsatzbereit")).size(11.0).color(Color32::from_rgb(80, 200, 120))
                } else {
                    RichText::new(m.strings.tr("○ API key missing", "○ API-Key fehlt")).size(11.0).color(Color32::from_rgb(230, 170, 80))
                };
                ui.label(RichText::new(&p.name).strong().size(13.0).color(theme.text_bright));
                ui.add_space(8.0);
                ui.label(status_txt);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if profiles_len > 1 && ui.small_button(m.strings.tr("🗑 Remove", "🗑 Entfernen")).clicked() {
                        remove_idx = Some(is_sel_idx);
                    }
                });
            });
            ui.add_space(6.0);
            egui::Grid::new("selected_api_grid")
                .num_columns(2)
                .spacing([12.0, 6.0])
                .show(ui, |ui| {
                    ui.label(m.strings.name_label());
                    let r_name = ui.text_edit_singleline(&mut p.name);
                    attach_text_edit_context_menu(&r_name, &mut p.name, is_en);
                    ui.end_row();

                    ui.label(m.strings.type_label());
                    egui::ComboBox::from_id_salt("selected_api_kind")
                        .selected_text(p.kind_badge())
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Ollama, "Ollama");
                            ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::OpenAiCompat, "OpenAI-API");
                            ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Anthropic, "Anthropic");
                        });
                    ui.end_row();

                    ui.label(m.strings.base_url_label());
                    let r_url = ui.text_edit_singleline(&mut p.base_url);
                    attach_text_edit_context_menu(&r_url, &mut p.base_url, is_en);
                    ui.end_row();

                    ui.label(m.strings.model_label());
                    ui.horizontal(|ui| {
                        let r_mdl = ui.add(
                            egui::TextEdit::singleline(&mut p.model)
                                .desired_width(250.0)
                                .hint_text(m.strings.tr("e.g. gpt-4o, gemini-2.5-flash or qwen2.5-coder:7b", "z. B. gpt-4o, gemini-2.5-flash oder qwen2.5-coder:7b")),
                        );
                        attach_text_edit_context_menu(&r_mdl, &mut p.model, is_en);
                        egui::ComboBox::from_id_salt("selected_api_model_pick")
                            .selected_text("▾")
                            .width(34.0)
                            .show_ui(ui, |ui| {
                                ui.set_min_width(260.0);
                                if ui.selectable_label(p.model == "auto", "auto (Auto-Router)").clicked() {
                                    p.model = "auto".into();
                                }
                                if !installed_models.is_empty() {
                                    ui.separator();
                                    ui.label(RichText::new(m.strings.tr("Installed Ollama Models", "Installierte Ollama-Modelle")).size(10.5).color(theme.text_muted));
                                    for item in installed_models {
                                        if ui.selectable_label(p.model == item.name, format!("{}  ({})", item.name, item.size_label)).clicked() {
                                            p.model = item.name.clone();
                                        }
                                    }
                                }
                                if !m.available_models.is_empty() {
                                    ui.separator();
                                    ui.label(RichText::new(m.strings.tr("Loaded Provider Models", "Geladene Provider-Modelle")).size(10.5).color(theme.text_muted));
                                    for mdl in &m.available_models {
                                        if ui.selectable_label(p.model == *mdl, mdl).clicked() {
                                            p.model = mdl.clone();
                                        }
                                    }
                                }
                            });
                    });
                    ui.end_row();

                    ui.label(m.strings.env_var_label());
                    let r_env = ui.text_edit_singleline(&mut p.api_key_env);
                    attach_text_edit_context_menu(&r_env, &mut p.api_key_env, is_en);
                    ui.end_row();

                    ui.label(m.strings.api_key_label());
                    let r_key = ui.add(
                        egui::TextEdit::singleline(&mut p.api_key)
                            .password(true)
                            .hint_text(m.strings.tr("optional if ENV var is set", "optional, falls ENV-Var gesetzt")),
                    );
                    attach_text_edit_context_menu(&r_key, &mut p.api_key, is_en);
                    ui.end_row();
                });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(m.strings.test_connection()).clicked() {
                    match crate::llm::test_profile_connection(p) {
                        Ok(msg) => m.api_test_status = format!("✔ {}: {}", p.name, msg),
                        Err(err) => m.api_test_status = format!("✖ {}: {}", p.name, err),
                    }
                }
                if ui.button(m.strings.tr("↻ Load models", "↻ Modelle laden")).clicked() {
                    match crate::llm::fetch_profile_models(p) {
                        Ok(models) => {
                            let count = models.len();
                            m.available_models = models;
                            m.api_test_status = format!(
                                "✔ {}: {} {}",
                                p.name,
                                count,
                                m.strings.tr("models loaded (now selectable in the ▾ menu).", "Modelle geladen (jetzt im ▾-Menü wählbar).")
                            );
                        }
                        Err(err) => m.api_test_status = format!("✖ {}: {}", p.name, err),
                    }
                }
                if ui.button(m.strings.set_active_in_chat()).clicked() {
                    m.active_llm_profile = is_sel_idx;
                    m.api_test_status = format!("✔ '{}' {}", p.name, m.strings.tr("is now active as primary model in chat.", "ist jetzt als Primär-Modell im Chat aktiv."));
                }
                if ui.button(m.strings.tr("Set as Fallback", "Als Fallback setzen")).clicked() {
                    set_fallback_from_profile = Some(p.model.clone());
                }
            });
        });
}
if let Some(fb) = set_fallback_from_profile {
    m.fallback_model = fb.clone();
    m.api_test_status = format!("✔ '{}' {}", fb, m.strings.tr("set as fallback model.", "als Fallback-Modell gesetzt."));
}
    _remove_idx
}
