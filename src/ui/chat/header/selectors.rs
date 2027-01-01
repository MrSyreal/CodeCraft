use eframe::egui::{self, Color32, RichText, Rounding};
use crate::agent::AgentRole;
use crate::model::CodeCraftModel;

#[allow(unused_imports)]
use super::super::*;

pub(super) fn render_selectors(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";

    // Aktiver Provider + Kontext-Chip im IDE-Stil
    ui.horizontal_wrapped(|ui| {
        if let Some(p) = m.llm_profiles.get(m.active_llm_profile) {
            let info = format!("{} · {} ({})", p.kind_badge(), p.model, p.base_url);
            if m.active_endpoint_info != info {
                m.active_endpoint_info = info;
            }
            ui.label(
                RichText::new(format!("[{}] {}", p.kind_badge(), p.name))
                    .size(10.5)
                    .color(crate::ui::theme::current(ui.ctx()).accent),
            )
            .on_hover_text(&m.active_endpoint_info);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let tab_label = m
                .tabs
                .get(m.active_tab)
                .map(|t| t.title.clone())
                .unwrap_or_else(|| m.strings.t("tr.no_file_f12ba2").into());
            ui.checkbox(
                &mut m.attach_active_tab,
                RichText::new(format!("📎 {}", tab_label)).size(10.0).color(crate::ui::theme::current(ui.ctx()).text_muted),
            )
            .on_hover_text(m.strings.t("tr.attach_active_file_as_context_84b56e"));
        });
    });
    // Schnellwahl für LLM-Provider (Ollama / OpenRouter / OpenAI / Gemini / Claude)
    egui::ComboBox::from_id_salt("llm_provider_combo")
        .selected_text(
            m.llm_profiles
                .get(m.active_llm_profile)
                .map(|p| format!("{} — {}", p.name, p.model))
                .unwrap_or_else(|| m.strings.t("tr.select_provider_d52456").into()),
        )
        .width((ui.available_width() - 16.0).max(80.0))
        .show_ui(ui, |ui| {
            let mut any_ready = false;
            for (i, p) in m.llm_profiles.iter().enumerate() {
                if !p.is_ready() {
                    continue;
                }
                any_ready = true;
                let label = format!("[{}] {} ({})", p.kind_badge(), p.name, p.model);
                ui.selectable_value(&mut m.active_llm_profile, i, label);
            }
            if !any_ready {
                ui.label(RichText::new(m.strings.t("tr.no_ready_profiles_found_8ab524")).color(crate::ui::theme::current(ui.ctx()).text_muted));
            }
        });
    // Automatisch erkannte lokale/OpenAI-Modelle aus m.available_models
    ui.horizontal(|ui| {
        let current_model = m
            .llm_profiles
            .get(m.active_llm_profile)
            .map(|p| p.model.clone())
            .unwrap_or_else(|| "auto".to_string());
        let is_auto = current_model.trim().is_empty()
            || current_model.eq_ignore_ascii_case("auto");
        let display_model = if is_auto {
            m.strings
                .t("tr.auto_task_router_fc7cb8")
                .to_string()
        } else {
            current_model.clone()
        };
        egui::ComboBox::from_id_salt("llm_model_combo")
            .selected_text(&display_model)
            .width((ui.available_width() - 52.0).max(80.0))
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(
                        is_auto,
                        m.strings.t("tr.auto_task_router_fc7cb8"),
                    )
                    .on_hover_text(m.strings.t("tr.automatically_selects_the_best_local_model_based_o_434948"))
                    .clicked()
                {
                    if let Some(prof) = m.llm_profiles.get_mut(m.active_llm_profile) {
                        prof.model = "auto".to_string();
                    }
                }
                ui.separator();
                if m.available_models.is_empty() {
                    ui.label(
                        RichText::new(
                            m.strings.t("tr.no_models_scanned_yet_1f047c"),
                        )
                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                    );
                } else {
                    for model_name in &m.available_models {
                        let selected = current_model == *model_name;
                        if ui.selectable_label(selected, model_name).clicked() {
                            if let Some(prof) = m.llm_profiles.get_mut(m.active_llm_profile) {
                                prof.model = model_name.clone();
                            }
                        }
                    }
                }
            });
        if ui.small_button("↻")
            .on_hover_text(m.strings.t("tr.rescan_models_c08e93"))
            .clicked()
        {
            let mut cfg = m.agents_config.for_role(&m.active_role).clone();
            if let Some(prof) = m.llm_profiles.get(m.active_llm_profile) {
                cfg.provider = provider_kind_str(&prof.kind);
                cfg.server = prof.base_url.clone();
                cfg.model = prof.model.clone();
            }
            m.available_models = crate::controller::discover_models(
                &cfg,
                &m.agents_config.discovery_urls,
            );
        }
    });
    ui.add_space(4.0);
    // Multi-Rollen-Auswahl (einzeln oder kombiniert)
    if m.active_roles.is_empty() {
        m.active_roles.push(m.active_role);
    }
    ui.horizontal_wrapped(|ui| {
        let role_summary = crate::agent::combined_label(&m.active_roles);
        let role_icon = if m.agent_pipeline_mode && m.active_roles.len() > 1 {
            "🔗"
        } else {
            "🎭"
        };
        let btn_label = if m.active_roles.len() > 2 {
            format!("{} {} ({})", role_icon, m.active_roles[0].label(), m.active_roles.len())
        } else {
            format!("{} {}", role_icon, role_summary)
        };
        ui.menu_button(
            RichText::new(btn_label).size(11.0).color(crate::ui::theme::current(ui.ctx()).text_bright),
            |ui| {
                ui.set_min_width(240.0);
                ui.label(
                    RichText::new(m.strings.t("tr.select_one_or_more_agent_roles_3d9df0"))
                    .size(11.0)
                    .strong()
                    .color(crate::ui::theme::current(ui.ctx()).text_bright),
                );
                ui.separator();
                for &role in AgentRole::all() {
                    let mut enabled = m.active_roles.contains(&role);
                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut enabled, RichText::new(role.label()).strong()).changed() {
                            if enabled {
                                if !m.active_roles.contains(&role) {
                                    m.active_roles.push(role);
                                }
                            } else if m.active_roles.len() > 1 {
                                m.active_roles.retain(|r| *r != role);
                            }
                            m.active_role = m.active_roles[0];
                        }
                        ui.label(RichText::new(role.short_desc()).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                    });
                }
                ui.separator();
                ui.checkbox(
                    &mut m.agent_pipeline_mode,
                    m.strings.t("tr.pipeline_run_roles_step_by_step_4a33db"),
                )
                .on_hover_text(m.strings.t("tr.each_selected_role_runs_sequentially_with_its_opti_ed8fd0"));
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.small_button("🔗 Planner → Coder → Reviewer").clicked() {
                        m.active_roles = vec![
                            AgentRole::Planner,
                            AgentRole::Coder,
                            AgentRole::Reviewer,
                        ];
                        m.active_role = AgentRole::Planner;
                        m.agent_pipeline_mode = true;
                        if let Some(prof) = m.llm_profiles.get_mut(m.active_llm_profile) {
                            if prof.kind == crate::llm::LlmProviderKind::Ollama {
                                prof.model = "auto".to_string();
                            }
                        }
                        ui.close_menu();
                    }
                    if ui.small_button("Coder").clicked() {
                        m.active_roles = vec![AgentRole::Coder];
                        m.active_role = AgentRole::Coder;
                        ui.close_menu();
                    }
                    if ui.small_button("Coder + Reviewer").clicked() {
                        m.active_roles = vec![AgentRole::Coder, AgentRole::Reviewer];
                        m.active_role = AgentRole::Coder;
                        ui.close_menu();
                    }
                    if ui.small_button("Debugger + Tester").clicked() {
                        m.active_roles = vec![AgentRole::Debugger, AgentRole::Tester];
                        m.active_role = AgentRole::Debugger;
                        ui.close_menu();
                    }
                });
            },
        )
        .response
        .on_hover_text(if is_en { format!("Active roles: {}", role_summary) } else { format!("Aktive Rollen: {}", role_summary) });

        // Schnelle Modus-Umschaltung direkt daneben
        let modes = [
            (0u8, m.strings.t("tr.ask_a0b271"), m.strings.t("tr.ask_before_every_tool_action_b6215a")),
            (1u8, "Smart", m.strings.t("tr.read_automatically_ask_on_edits_9c03ad")),
            (2u8, "Auto", m.strings.t("tr.fully_automatic_autopilot_715c3b")),
        ];
        for (val, label, tip) in modes {
            let active = m.agent_mode == val;
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(10.5)
                    .color(if active { Color32::WHITE } else { crate::ui::theme::current(ui.ctx()).text_muted }),
            )
            .fill(if active { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).bg_input })
            .rounding(Rounding::same(3.0));
            if ui.add(btn).on_hover_text(tip).clicked() {
                m.agent_mode = val;
                m.auto_pilot = val == 2;
            }
        }
    });

    let host_info = if let Some(prof) = m.llm_profiles.get(m.active_llm_profile) {
        if m.available_models.is_empty() {
            format!("{} @ {}", prof.model, prof.base_url)
        } else {
            if is_en { format!("{} @ {} ({} models)",
                prof.model,
                prof.base_url,
                m.available_models.len()
            ) } else { format!("{} @ {} ({} Modelle)",
                prof.model,
                prof.base_url,
                m.available_models.len()
            ) }
        }
    } else {
        let cfg = m.agents_config.for_role(&m.active_role);
        if cfg.model == "auto" && cfg.server == "auto" {
            m.strings.t("tr.auto_discovery_active_743b1f").to_string()
        } else {
            format!("{} @ {}", cfg.model, cfg.server)
        }
    };
    ui.label(RichText::new(host_info).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
    ui.separator();
}
