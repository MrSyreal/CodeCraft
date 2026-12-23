use eframe::egui::{self, Color32, Margin, RichText, Rounding};
use crate::controller;
use crate::model::CodeCraftModel;


pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_api_dialog {
        let mut close_api = false;
        let mut remove_idx: Option<usize> = None;

        if m.selected_api_idx >= m.llm_profiles.len() {
            m.selected_api_idx = 0;
        }

        egui::Window::new("KI-Anbieter & Modelle")
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .show(ctx, |ui| {
                // Klare 3-Tab-Navigation
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.api_dialog_tab, 0, "  Meine Provider  ");
                    ui.selectable_value(&mut m.api_dialog_tab, 1, m.strings.tr("  + Add (Presets)  ", "  + Hinzufügen (Presets)  "));
                    ui.selectable_value(&mut m.api_dialog_tab, 2, "  Lokale KI (Ollama)  ");
                });
                ui.separator();

                match m.api_dialog_tab {
                    0 => {
                        // Kompakte Provider-Liste oben
                        ui.label(RichText::new(m.strings.tr("Select a profile to edit:", "Wähle ein Profil zum Bearbeiten:")).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_muted));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for (idx, p) in m.llm_profiles.iter().enumerate() {
                                let ready = p.is_ready();
                                let dot = if ready { "●" } else { "○" };
                                let label = format!("{} {} [{}]", dot, p.name, p.kind_badge());
                                let is_sel = m.selected_api_idx == idx;
                                let btn = egui::Button::new(
                                    RichText::new(label)
                                        .size(11.5)
                                        .color(if is_sel {
                                            crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent)
                                        } else if ready {
                                            Color32::from_rgb(137, 209, 133)
                                        } else {
                                            crate::ui::theme::current(ui.ctx()).text_muted
                                        }),
                                )
                                .fill(if is_sel { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).bg_input });
                                if ui.add(btn).clicked() {
                                    m.selected_api_idx = idx;
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);

                        // Nur das ausgewählte Profil im Formular anzeigen
                        let profiles_len = m.llm_profiles.len();
                        if let Some(p) = m.llm_profiles.get_mut(m.selected_api_idx) {
                            let is_sel_idx = m.selected_api_idx;
                            egui::Frame::none()
                                .fill(crate::ui::theme::current(ui.ctx()).bg_input)
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let status_txt = if p.is_ready() {
                                            RichText::new("● Einsatzbereit").size(11.0).color(Color32::from_rgb(80, 200, 120))
                                        } else {
                                            RichText::new("○ API-Key fehlt").size(11.0).color(Color32::from_rgb(230, 170, 80))
                                        };
                                        ui.label(RichText::new(&p.name).strong().size(13.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                        ui.add_space(8.0);
                                        ui.label(status_txt);
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if profiles_len > 1 && ui.small_button("🗑 Entfernen").clicked() {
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
                                            ui.text_edit_singleline(&mut p.name);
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
                                            ui.text_edit_singleline(&mut p.base_url);
                                            ui.end_row();

                                            ui.label(m.strings.model_label());
                                            ui.text_edit_singleline(&mut p.model);
                                            ui.end_row();

                                            ui.label(m.strings.env_var_label());
                                            ui.text_edit_singleline(&mut p.api_key_env);
                                            ui.end_row();

                                            ui.label(m.strings.api_key_label());
                                            ui.add(egui::TextEdit::singleline(&mut p.api_key).password(true).hint_text("optional, falls ENV-Var gesetzt"));
                                            ui.end_row();
                                        });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui.button(m.strings.test_connection()).clicked() {
                                            match crate::llm::test_profile_connection(p) {
                                                Ok(msg) => m.api_test_status = format!("✔ {}: {}", p.name, msg),
                                                Err(err) => m.api_test_status = format!("✖ {}: {}", p.name, err),
                                            }
                                        }
                                        if ui.button(m.strings.set_active_in_chat()).clicked() {
                                            m.active_llm_profile = is_sel_idx;
                                            m.api_test_status = format!("✔ '{}' ist jetzt im Chat aktiv.", p.name);
                                        }
                                    });
                                });
                        }
                    }

                    1 => {
                        ui.label(RichText::new(m.strings.tr("Click a provider to add it to your list:", "Klicke auf einen Anbieter, um ihn zu deiner Liste hinzuzufügen:")).size(11.5).color(crate::ui::theme::current(ui.ctx()).text_bright));
                        ui.add_space(8.0);
                        for preset in crate::llm::preset_profiles() {
                            egui::Frame::none()
                                .fill(crate::ui::theme::current(ui.ctx()).bg_input)
                                .rounding(Rounding::same(5.0))
                                .inner_margin(Margin::symmetric(10.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&preset.name).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.label(RichText::new(format!("{} · {}", preset.kind_badge(), preset.model)).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .add(egui::Button::new(RichText::new(m.strings.tr("+ Add", "+ Hinzufügen")).color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent))
                                                .clicked()
                                            {
                                                m.llm_profiles.push(preset);
                                                m.selected_api_idx = m.llm_profiles.len() - 1;
                                                m.api_dialog_tab = 0;
                                                m.api_test_status = m.strings.tr("Preset added — enter your API key here & click Save.", "Preset hinzugefügt — trage hier deinen API-Key ein & klicke auf Speichern.").into();
                                            }
                                        });
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        ui.add_space(4.0);
                        if ui.button(m.strings.add_openai_profile()).clicked() {
                            m.llm_profiles.push(crate::llm::LlmProviderProfile {
                                name: "Neuer Provider".into(),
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

                    _ => {
                        let ollama_installed = std::process::Command::new("which")
                            .arg("ollama")
                            .output()
                            .map(|o| o.status.success())
                            .unwrap_or(false);

                        if !ollama_installed {
                            ui.label(RichText::new("Ollama ist auf diesem System noch nicht installiert.").color(crate::ui::theme::current(ui.ctx()).text_bright));
                            ui.add_space(6.0);
                            if ui
                                .add(egui::Button::new(RichText::new("⬇ Ollama jetzt installieren").color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent))
                                .clicked()
                            {
                                controller::start_terminal_command_async(m, "curl -fsSL https://ollama.com/install.sh | sh");
                            }
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("● Ollama ist installiert").strong().color(Color32::from_rgb(80, 200, 120)));
                                if ui.button(m.strings.start_server()).clicked() {
                                    controller::start_terminal_command_async(
                                        m,
                                        "nohup ollama serve >/tmp/ollama.log 2>&1 & echo 'Ollama gestartet (Log: /tmp/ollama.log)'",
                                    );
                                }
                            });
                            ui.add_space(8.0);
                            ui.label(RichText::new("Schnell-Download beliebter Modelle:").size(11.5).color(crate::ui::theme::current(ui.ctx()).text_bright));
                            ui.horizontal_wrapped(|ui| {
                                for model in ["qwen2.5-coder:7b", "gemma2:9b", "llama3", "deepseek-r1:14b"] {
                                    if ui.button(format!("⬇ {}", model)).clicked() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", model));
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(m.strings.custom_model_tag());
                                ui.add(
                                    egui::TextEdit::singleline(&mut m.pull_model_input)
                                        .desired_width(210.0)
                                        .hint_text("z. B. mistral:latest"),
                                );
                                if ui.button(m.strings.pull()).clicked() {
                                    let tag = m.pull_model_input.trim().to_string();
                                    if !tag.is_empty() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", tag));
                                        m.pull_model_input.clear();
                                    }
                                }
                            });
                        }
                    }
                }

                if let Some(idx) = remove_idx {
                    if m.llm_profiles.len() > 1 {
                        m.llm_profiles.remove(idx);
                        if m.selected_api_idx >= m.llm_profiles.len() {
                            m.selected_api_idx = m.llm_profiles.len() - 1;
                        }
                        if m.active_llm_profile >= m.llm_profiles.len() {
                            m.active_llm_profile = 0;
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                if !m.api_test_status.is_empty() {
                    ui.label(RichText::new(&m.api_test_status).size(11.0).color(crate::ui::theme::current(ui.ctx()).accent));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(m.strings.tr("Save", "Speichern")).color(crate::ui::theme::contrast_on(crate::ui::theme::current(ui.ctx()).accent))).fill(crate::ui::theme::current(ui.ctx()).accent))
                        .clicked()
                    {
                        match crate::llm::save_profiles(&m.llm_profiles) {
                            Ok(()) => m.api_test_status = "✔ Gespeichert in ~/.config/codecraft/providers.json".into(),
                            Err(e) => m.api_test_status = format!("✖ Speicherfehler: {}", e),
                        }
                    }
                    if ui.button(m.strings.close()).clicked() {
                        close_api = true;
                    }
                });
            });

        if close_api {
            m.show_api_dialog = false;
        }
    }

}
