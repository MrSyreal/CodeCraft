use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;
use crate::simulator::{detect_language, SimMode, SimStage};

pub(super) fn render_simulator_tab(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.simulator.poll() {
        ctx.request_repaint();
    } else if m.simulator.running {
        ctx.request_repaint_after(std::time::Duration::from_millis(60));
    }

    let pal = crate::ui::theme::current(ctx);
    let active_info = m.tabs.get(m.active_tab).map(|t| (t.path.clone(), t.content.clone()));
    let active_profile = m.llm_profiles.get(m.active_llm_profile).cloned();
    let profile_ready = active_profile.as_ref().is_some_and(|p| p.is_ready());
    let detected_lang = active_info
        .as_ref()
        .map(|(p, c)| detect_language(p.as_deref(), c))
        .unwrap_or_else(|| "plaintext".to_string());

    ui.horizontal_wrapped(|ui| {
        let run_lbl = if m.simulator.running {
            m.strings.t("tr.running_5d6221")
        } else {
            m.strings.t("tr.simulate_49e59f")
        };
        if ui
            .add_enabled(!m.simulator.running && active_info.is_some(), egui::Button::new(run_lbl))
            .clicked()
        {
            if let Some((path, code)) = active_info.clone() {
                m.simulator.start_async(path.as_deref(), code, active_profile.clone());
            }
        }

        ui.separator();
        ui.label(RichText::new(format!("{} {}", m.strings.t("tr.lang_a87ff7"), detected_lang)).monospace().size(11.5).color(pal.accent));
        ui.separator();

        egui::ComboBox::from_id_salt("sim_mode_combo")
            .selected_text(match m.simulator.mode {
                SimMode::Auto => m.strings.t("tr.auto_sandbox_ai_b01b2b"),
                SimMode::SandboxOnly => m.strings.t("tr.sandbox_only_582bc5"),
                SimMode::AiTraceOnly => m.strings.t("tr.ai_trace_dry_run_2317ac"),
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut m.simulator.mode, SimMode::Auto, m.strings.t("tr.auto_sandbox_ai_b01b2b"));
                ui.selectable_value(&mut m.simulator.mode, SimMode::SandboxOnly, m.strings.t("tr.sandbox_only_582bc5"));
                ui.selectable_value(&mut m.simulator.mode, SimMode::AiTraceOnly, m.strings.t("tr.ai_trace_dry_run_2317ac"));
            });

        ui.label(m.strings.t("tr.timeout_d49337"));
        ui.add(egui::DragValue::new(&mut m.simulator.timeout_secs).range(1..=30).suffix(" s"));

        ui.label("stdin:");
        ui.add(
            egui::TextEdit::singleline(&mut m.simulator.stdin_input)
                .desired_width(140.0)
                .hint_text(m.strings.t("tr.optional_input_68de33")),
        );
    });

    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt("simulator_output_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let Some(res) = m.simulator.last_result.clone() else {
                ui.label(
                    RichText::new(m.strings.t("tr.click_simulate_to_run_the_active_file_in_an_isolat_d13a8b"))
                    .color(pal.text_muted),
                );
                return;
            };

            let (badge_txt, badge_col) = match res.stage {
                SimStage::Sandbox => ("Stufe 1 · Sandbox", Color32::from_rgb(35, 190, 120)),
                SimStage::Structural => ("Stufe 2 · Struktur", Color32::from_rgb(65, 165, 245)),
                SimStage::AiTrace => ("Stufe 3 · KI-Trace", Color32::from_rgb(220, 165, 55)),
            };

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(badge_txt).strong().color(badge_col));
                ui.label(
                    RichText::new(format!("| {} ({}) | {} ms", res.runner_label, res.language, res.duration_ms))
                        .size(11.5)
                        .color(pal.text_muted),
                );
                if let Some(code) = res.exit_code {
                    let col = if code == 0 { Color32::from_rgb(35, 190, 120) } else { Color32::from_rgb(235, 90, 90) };
                    ui.label(RichText::new(format!("Exit {}", code)).monospace().size(11.5).color(col));
                }
                if let Some(prompt) = &res.ai_prompt {
                    let tip = match active_profile.as_ref() {
                        Some(p) if p.is_ready() => format!("{} ({})", m.strings.t("tr.run_directly_via_80a0ad"), p.model),
                        _ => m.strings.t("tr.no_ready_llm_profile_configured_a15a49").to_string(),
                    };
                    ui.add_enabled_ui(!m.simulator.running && profile_ready, |ui| {
                        if ui
                            .small_button(m.strings.t("tr.run_ai_trace_f4748e"))
                            .on_hover_text(tip)
                            .clicked()
                        {
                            if let Some(profile) = active_profile.clone() {
                                m.simulator.start_ai_trace_async(
                                    res.language.clone(),
                                    prompt.clone(),
                                    profile,
                                    res.install_hint.clone(),
                                );
                            }
                        }
                    });
                    if ui.small_button(m.strings.t("tr.simulate_in_ai_chat_f0ec3a")).clicked() {
                        m.show_right_chat = true;
                        m.chat_input = prompt.clone();
                        m.status_message = m.strings.t("tr.simulation_prompt_prepared_in_ai_chat_press_enter__9e76bd").to_string();
                    }
                }
                if let Some(hint) = &res.install_hint {
                    if ui.small_button(m.strings.t("tr.copy_install_cmd_ef7095")).clicked() {
                        ctx.copy_text(hint.clone());
                        m.status_message = format!("Kopiert: {}", hint);
                    }
                }
            });

            if !res.stdout.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("stdout:").strong().size(11.0).color(pal.text_muted));
                ui.add(egui::Label::new(RichText::new(&res.stdout).monospace().size(12.0).color(pal.text_bright)).wrap());
            }
            if !res.stderr.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new("stderr:").strong().size(11.0).color(Color32::from_rgb(235, 90, 90)));
                ui.add(egui::Label::new(RichText::new(&res.stderr).monospace().size(12.0).color(Color32::from_rgb(245, 130, 130))).wrap());
            }
            if let Some(hint) = &res.install_hint {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("Toolchain-Tipp: {}", hint)).monospace().size(11.0).color(pal.text_muted));
            }
        });
}
