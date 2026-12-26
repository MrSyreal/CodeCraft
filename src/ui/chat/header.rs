use eframe::egui::{self, Color32, RichText, Rounding};
use crate::controller;
use crate::agent::AgentRole;
use crate::model::CodeCraftModel;

use super::*;

#[allow(unused_variables)]
pub(super) fn render_header(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, compact: bool, screen_w: f32) {
                crate::chat_sessions::sync_workspace_sessions(m);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(m.strings.tr("Chat", "Chat")).strong().size(13.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                    let learn_label = if m.learning_mode {
                        RichText::new(m.strings.tr("Learn: ON", "Lern-Modus: AN")).size(10.5).color(Color32::WHITE)
                    } else {
                        RichText::new(m.strings.tr("Learn", "Lern-Modus")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted)
                    };
                    let mut learn_btn = egui::Button::new(learn_label).rounding(Rounding::same(3.0));
                    if m.learning_mode {
                        learn_btn = learn_btn.fill(crate::ui::theme::current(ui.ctx()).accent);
                    }
                    if ui
                        .add(learn_btn)
                        .on_hover_text(m.strings.tr(
                            "Guided learning mode: simple explanations, Socratic hints & rationale for changes",
                            "Geführter Lern-Modus: einfache Erklärungen, Denkanstöße (Socratic Hints) & Begründung für Änderungen",
                        ))
                        .clicked()
                    {
                        m.learning_mode = !m.learning_mode;
                        m.status_message = if m.learning_mode {
                            "Lern-Modus aktiviert (Erklärungen & Socratic Hints).".into()
                        } else {
                            "Profi-Modus aktiv (Lern-Modus aus).".into()
                        };
                    }
                    let docs_label = if m.web_docs_enabled {
                        RichText::new(m.strings.tr("🌐 Docs: ON", "🌐 Docs: AN")).size(10.5).color(Color32::WHITE)
                    } else {
                        RichText::new(m.strings.tr("🌐 Docs", "🌐 Docs")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted)
                    };
                    let mut docs_btn = egui::Button::new(docs_label).rounding(Rounding::same(3.0));
                    if m.web_docs_enabled {
                        docs_btn = docs_btn.fill(Color32::from_rgb(46, 125, 92));
                    }
                    if ui
                        .add(docs_btn)
                        .on_hover_text(m.strings.tr(
                            "Opt-in: allow read-only fetch_docs from trusted dev docs (docs.rs, MDN, crates.io, Python docs). Disables Auto-Pilot for edits after web access.",
                            "Opt-in: erlaubt schreibgeschütztes fetch_docs für vertrauenswürdige Doku-Domains (docs.rs, MDN, crates.io, Python-Docs). Erzwingt danach Bestätigung für Edits.",
                        ))
                        .clicked()
                    {
                        m.web_docs_enabled = !m.web_docs_enabled;
                        m.status_message = if m.web_docs_enabled {
                            "Web-Doku-Zugriff (fetch_docs, Allowlist) aktiviert.".into()
                        } else {
                            "Web-Doku-Zugriff deaktiviert (100 % offline).".into()
                        };
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("↻").on_hover_text(m.strings.tr("Reload agents.json", "agents.json neu laden")).clicked() {
                            controller::reload_agents_config(m);
                        }
                        if ui.small_button("⚙").on_hover_text(m.strings.tr("Open agents.json in editor", "agents.json im Editor öffnen")).clicked() {
                            controller::open_doc_file(m, "agents.json");
                        }
                        if ui.small_button("QA").on_hover_text("QA & Parity-Audit-Self-Test öffnen (Strg+Alt+T)").clicked() {
                            crate::model::open_self_test(m);
                        }
                        if ui.small_button("API").on_hover_text(m.strings.tr("Manage API providers & keys", "API-Provider & Keys verwalten")).clicked() {
                            m.show_api_dialog = !m.show_api_dialog;
                        }
                        if ui.small_button("+").on_hover_text(m.strings.tr("Start new chat session", "Neue Chat-Sitzung starten")).clicked() {
                            crate::chat_sessions::start_new_session(m);
                            m.status_message = m.strings.tr("New chat session started.", "Neue Chat-Sitzung gestartet.").into();
                        }
                        let mut switch_to: Option<String> = None;
                        let mut delete_id: Option<String> = None;
                        ui.menu_button("🕒", |ui| {
                            ui.label(
                                RichText::new(m.strings.tr("Workspace Chat History", "Workspace-Chat-Verlauf"))
                                    .strong()
                                    .size(11.5),
                            );
                            ui.separator();
                            if m.chat_sessions.is_empty() {
                                ui.label(
                                    RichText::new(m.strings.tr("No saved sessions yet.", "Noch keine gespeicherten Sitzungen."))
                                        .size(11.0)
                                        .color(crate::ui::theme::current(ui.ctx()).text_muted),
                                );
                            } else {
                                for sess in &m.chat_sessions {
                                    let active = sess.id == m.active_chat_session_id;
                                    ui.horizontal(|ui| {
                                        let lbl = format!("{} ({})", sess.title, sess.messages.len());
                                        if ui.selectable_label(active, lbl).clicked() {
                                            switch_to = Some(sess.id.clone());
                                            ui.close_menu();
                                        }
                                        if ui.small_button("×").on_hover_text("Sitzung löschen").clicked() {
                                            delete_id = Some(sess.id.clone());
                                        }
                                    });
                                }
                            }
                        })
                        .response
                        .on_hover_text(m.strings.tr("Saved chat sessions for this workspace", "Gespeicherte Chat-Sitzungen für diesen Workspace"));
                        if let Some(id) = switch_to {
                            crate::chat_sessions::switch_session(m, &id);
                            m.status_message = m.strings.tr("Chat session loaded.", "Chat-Sitzung geladen.").into();
                        }
                        if let Some(id) = delete_id {
                            crate::chat_sessions::delete_session(m, &id);
                            m.status_message = m.strings.tr("Chat session deleted.", "Chat-Sitzung gelöscht.").into();
                        }
                    });
                });
                // Aktiver Provider + Kontext-Chip im IDE-Stil
                ui.horizontal(|ui| {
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
                            .unwrap_or_else(|| m.strings.tr("No file", "Keine Datei").into());
                        ui.checkbox(
                            &mut m.attach_active_tab,
                            RichText::new(format!("📎 {}", tab_label)).size(10.0).color(crate::ui::theme::current(ui.ctx()).text_muted),
                        )
                        .on_hover_text(m.strings.tr("Attach active file as context", "Aktive Datei als Kontext anhängen"));
                    });
                });
                // Schnellwahl für LLM-Provider (Ollama / OpenRouter / OpenAI / Gemini / Claude)
                egui::ComboBox::from_id_salt("llm_provider_combo")
                    .selected_text(
                        m.llm_profiles
                            .get(m.active_llm_profile)
                            .map(|p| format!("{} — {}", p.name, p.model))
                            .unwrap_or_else(|| m.strings.tr("Select provider", "Provider wählen").into()),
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
                            ui.label(RichText::new(m.strings.tr("No ready profiles found.", "Keine einsatzbereiten Profile.")).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                            .tr("✦ Auto (Task Router)", "✦ Auto (Aufgaben-Router)")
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
                                    m.strings.tr("✦ Auto (Task Router)", "✦ Auto (Aufgaben-Router)"),
                                )
                                .on_hover_text(m.strings.tr(
                                    "Automatically picks the best local model per role and task",
                                    "Wählt je nach Rolle, Befehl und Kontextgröße automatisch das beste lokale Modell",
                                ))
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
                                        m.strings.tr("No models scanned yet.", "Noch keine Modelle gescannt."),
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
                        .on_hover_text(m.strings.tr("Rescan models", "Modelle neu scannen"))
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
                                RichText::new(m.strings.tr(
                                    "Select one or more agent roles:",
                                    "Eine oder mehrere Agenten-Rollen wählen:",
                                ))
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
                                m.strings.tr(
                                    "🔗 Pipeline (run roles step-by-step)",
                                    "🔗 Pipeline (Rollen nacheinander orchestrieren)",
                                ),
                            )
                            .on_hover_text(m.strings.tr(
                                "Each selected role runs sequentially with its optimal model (Planner -> Coder -> Reviewer)",
                                "Jede gewählte Rolle läuft nacheinander mit ihrem optimalen Modell (Planner -> Coder -> Reviewer)",
                            ));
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
                                        prof.model = "auto".to_string();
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
                    .on_hover_text(format!("Aktive Rollen: {}", role_summary));

                    // Schnelle Modus-Umschaltung direkt daneben
                    let modes = [
                        (0u8, m.strings.tr("Ask", "Fragen"), m.strings.tr("Ask before every tool action", "Vor jeder Tool-Aktion nachfragen")),
                        (1u8, "Smart", m.strings.tr("Read automatically, ask on edits", "Lesen automatisch, bei Änderungen fragen")),
                        (2u8, "Auto", m.strings.tr("Fully automatic (Autopilot)", "Vollautomatisch (Autopilot)")),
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
                        format!(
                            "{} @ {} ({} Modelle)",
                            prof.model,
                            prof.base_url,
                            m.available_models.len()
                        )
                    }
                } else {
                    let cfg = m.agents_config.for_role(&m.active_role);
                    if cfg.model == "auto" && cfg.server == "auto" {
                        m.strings.tr("Auto-discovery active", "Auto-Discovery aktiv").to_string()
                    } else {
                        format!("{} @ {}", cfg.model, cfg.server)
                    }
                };
                ui.label(RichText::new(host_info).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                ui.separator();

}
