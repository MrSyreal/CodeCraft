use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::controller;
use crate::agent::AgentRole;
use crate::model::{BottomTab, CodeCraftModel};

const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

fn provider_kind_str(kind: &crate::llm::LlmProviderKind) -> String {
    match format!("{kind:?}").to_lowercase().as_str() {
        s if s.contains("ollama") => "ollama".into(),
        s if s.contains("openai") || s.contains("openrouter") || s.contains("bonsai") => "openai".into(),
        _ => "auto".into(),
    }
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
        let screen_w = ctx.screen_rect().width();
        let compact = screen_w > 0.0 && screen_w <= 960.0;
        let (min_w, def_w, max_w) = if compact {
            (170.0_f32, 220.0_f32, 240.0_f32)
        } else {
            let max_normal = if screen_w.is_finite() && screen_w > 0.0 {
                (screen_w * 0.45).max(330.0)
            } else {
                600.0
            };
            (220.0_f32, 330.0_f32, max_normal)
        };
        egui::SidePanel::right("chat_panel")
            .default_width(def_w)
            .min_width(min_w)
            .max_width(max_w)
            .resizable(true)
            .frame(egui::Frame::none().fill(BG_CHROME).inner_margin(Margin::symmetric(10.0, 8.0)).stroke(Stroke::new(1.0_f32, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(m.strings.tr("Chat", "Chat")).strong().size(13.0).color(TEXT_BRIGHT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("↻").on_hover_text(m.strings.tr("Reload agents.json", "agents.json neu laden")).clicked() {
                            controller::reload_agents_config(m);
                        }
                        if ui.small_button("⚙").on_hover_text(m.strings.tr("Open agents.json in editor", "agents.json im Editor öffnen")).clicked() {
                            controller::open_doc_file(m, "agents.json");
                        }
                        if ui.small_button("QA").on_hover_text("QA & VS-Code-Parity-Self-Test öffnen (Strg+Alt+T)").clicked() {
                            crate::model::open_self_test(m);
                        }
                        if ui.small_button("API").on_hover_text(m.strings.tr("Manage API providers & keys", "API-Provider & Keys verwalten")).clicked() {
                            m.show_api_dialog = !m.show_api_dialog;
                        }
                        if ui.small_button("+").on_hover_text(m.strings.tr("Start new chat session", "Neue Chat-Sitzung starten")).clicked() {
                            m.chat_history.clear();
                            m.pending_action = None;
                            m.workflow_stage = 1;
                            m.status_message = m.strings.tr("New chat session started.", "Neue Chat-Sitzung gestartet.").into();
                        }
                    });
                });
                // Aktiver Provider + Kontext-Chip im VS-Code-Stil
                ui.horizontal(|ui| {
                    if let Some(p) = m.llm_profiles.get(m.active_llm_profile) {
                        let info = format!("{} · {} ({})", p.kind_badge(), p.model, p.base_url);
                        if m.active_endpoint_info != info {
                            m.active_endpoint_info = info;
                        }
                        ui.label(
                            RichText::new(format!("[{}] {}", p.kind_badge(), p.name))
                                .size(10.5)
                                .color(ACCENT_BLUE),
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
                            RichText::new(format!("📎 {}", tab_label)).size(10.0).color(TEXT_MUTED),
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
                    .width(ui.available_width())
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
                            ui.label(RichText::new(m.strings.tr("No ready profiles found.", "Keine einsatzbereiten Profile.")).color(TEXT_MUTED));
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
                        .width((ui.available_width() - 28.0).max(80.0))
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
                                    .color(TEXT_MUTED),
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
                        RichText::new(btn_label).size(11.0).color(Color32::WHITE),
                        |ui| {
                            ui.set_min_width(240.0);
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Select one or more agent roles:",
                                    "Eine oder mehrere Agenten-Rollen wählen:",
                                ))
                                .size(11.0)
                                .strong()
                                .color(TEXT_BRIGHT),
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
                                    ui.label(RichText::new(role.short_desc()).size(10.5).color(TEXT_MUTED));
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
                                .color(if active { Color32::WHITE } else { TEXT_MUTED }),
                        )
                        .fill(if active { ACCENT_BLUE } else { Color32::from_rgb(42, 44, 50) })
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
                ui.label(RichText::new(host_info).size(10.5).color(TEXT_MUTED));
                ui.separator();

                // Unten fest verankerter Composer (überlappt niemals den Chat-Verlauf)
                egui::TopBottomPanel::bottom("chat_composer_panel")
                    .resizable(false)
                    .frame(egui::Frame::none().inner_margin(Margin {
                        left: 0.0,
                        right: 0.0,
                        top: 6.0,
                        bottom: 0.0,
                    }))
                    .show_inside(ui, |ui| {
                        let mut do_approve = false;
                        let mut do_reject = false;
                        if let Some(pa) = &m.pending_action {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(38, 44, 54))
                                .stroke(Stroke::new(1.2_f32, ACCENT_BLUE))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("Tool-Anfrage: {}", pa.call.tool)).strong().color(Color32::WHITE));
                                    ui.label(RichText::new(&pa.thought).size(11.0).color(TEXT_BRIGHT));
                                    if pa.call.tool == "write_file" {
                                        let rel = pa.call.args["path"].as_str().unwrap_or("");
                                        let new_content = pa.call.args["content"].as_str().unwrap_or("");
                                        let ws = m.workspace_root.clone().unwrap_or_else(|| std::path::PathBuf::from("."));
                                        let old_content = std::fs::read_to_string(ws.join(rel)).unwrap_or_default();
                                        ui.label(RichText::new(format!("{}: {}", m.strings.tr("Diff for", "Diff für"), rel)).size(11.0).color(ACCENT_BLUE));
                                        egui::ScrollArea::vertical().id_salt("diff_card").max_height(130.0).show(ui, |ui| {
                                            for d in crate::diff::compute_diff(&old_content, new_content) {
                                                let col = match d.sign {
                                                    '+' => Color32::from_rgb(137, 209, 133),
                                                    '-' => Color32::from_rgb(244, 135, 113),
                                                    _ => TEXT_MUTED,
                                                };
                                                ui.monospace(RichText::new(format!("{} {}", d.sign, d.text)).size(10.5).color(col));
                                            }
                                        });
                                    } else {
                                        ui.monospace(RichText::new(pa.call.args.to_string()).size(10.5).color(TEXT_MUTED));
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new(m.strings.tr("Run", "Ausführen")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                            do_approve = true;
                                        }
                                        if ui.button(m.strings.reject()).clicked() {
                                            do_reject = true;
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }

                        let mut run_install: Option<String> = None;
                        let mut dismiss_install = false;
                        if let Some(sug) = &m.install_suggestion {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(48, 38, 28))
                                .stroke(Stroke::new(1.2_f32, Color32::from_rgb(220, 150, 60)))
                                .rounding(Rounding::same(4.0))
                                .inner_margin(Margin::same(8.0))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(&sug.label).strong().color(Color32::WHITE));
                                    ui.monospace(RichText::new(&sug.command).size(10.5).color(TEXT_BRIGHT));
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new("Jetzt installieren").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                                            run_install = Some(sug.command.clone());
                                        }
                                        if ui.button(m.strings.skip()).clicked() {
                                            dismiss_install = true;
                                        }
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        if let Some(cmd) = run_install {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                            m.active_pty_mut().send_line(&cmd);
                            m.install_suggestion = None;
                        } else if dismiss_install {
                            m.install_suggestion = None;
                        }
                        if do_approve {
                            controller::approve_pending_action(m);
                        } else if do_reject {
                            controller::reject_pending_action(m);
                        }

                        ui.separator();

                        // Aufgeräumte Aktionsleiste: Befehle-Dropdown + QA-Dropdown (nur privat) + Kontext-Chip
                        let mut trigger_cmd: Option<&'static str> = None;

                        ui.horizontal(|ui| {
                            ui.menu_button(
                                RichText::new(m.strings.tr("⚡ Commands", "⚡ Befehle")).size(11.0).color(TEXT_BRIGHT),
                                |ui| {
                                    ui.set_min_width(240.0);
                                    for (cmd, desc) in [
                                        ("/fix", "Fehler in Datei/Eingabe beheben"),
                                        ("/explain", "Code oder Funktion erklären"),
                                        ("/debug", "Fehlerursache Schritt für Schritt prüfen"),
                                        ("/test", "Tests & Randfälle erstellen"),
                                        ("/refactor", "Code vereinfachen & strukturieren"),
                                        ("/optimize", "Performance & Frame-Zeiten optimieren"),
                                        ("/review", "Code-Review & Sicherheits-Check"),
                                        ("/doc", "Kommentare & Doku ergänzen"),
                                        ("/commit", "Git-Commit-Nachricht vorschlagen"),
                                    ] {
                                        if ui
                                            .button(format!("{:<10} {}", cmd, desc))
                                            .clicked()
                                        {
                                            trigger_cmd = Some(cmd);
                                            ui.close_menu();
                                        }
                                    }
                                    ui.separator();
                                    if ui.button("/compact   Chat-Verlauf kürzen").clicked() {
                                        trigger_cmd = Some("/compact");
                                        ui.close_menu();
                                    }
                                },
                            )
                            .response
                            .on_hover_text(m.strings.tr(
                                "Combines with your input text or the active file",
                                "Kombiniert sich mit deinem Eingabetext oder der aktiven Datei",
                            ));
ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let active_name = if !m.welcome_active {
                                    m.tabs
                                        .get(m.active_tab)
                                        .map(|t| t.title.as_str())
                                        .unwrap_or("Keine Datei")
                                } else {
                                    "Keine Datei"
                                };
                                let ctx_chip = format!("📄 {} · LSP {}", active_name, m.lsp.diagnostics.len());
                                ui.menu_button(
                                    RichText::new(ctx_chip).size(10.5).color(TEXT_MUTED),
                                    |ui| {
                                        ui.set_min_width(230.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Kontext: Datei / LSP ({}) / Terminal",
                                                m.lsp.diagnostics.len()
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(TEXT_BRIGHT),
                                        );
                                        ui.separator();
                                        let active_path = if !m.welcome_active {
                                            m.tabs
                                                .get(m.active_tab)
                                                .and_then(|t| t.path.as_ref())
                                                .map(|p| p.display().to_string())
                                        } else {
                                            None
                                        };
                                        ui.label(
                                            RichText::new(format!(
                                                "Aktive Datei: {}",
                                                active_path.as_deref().unwrap_or(active_name)
                                            ))
                                            .size(10.5)
                                            .color(TEXT_MUTED),
                                        );
                                        if let Some(path_str) = active_path {
                                            if ui.small_button("📎 Dateipfad in Eingabe einfügen").clicked() {
                                                if !m.chat_input.is_empty() && !m.chat_input.ends_with(' ') {
                                                    m.chat_input.push(' ');
                                                }
                                                m.chat_input.push_str(&format!("@{} ", path_str));
                                                m.focus_chat_input = true;
                                                ui.close_menu();
                                            }
                                        }
                                        if !m.lsp.diagnostics.is_empty() {
                                            if ui.small_button("⚠ LSP-Fehler in Eingabe einfügen").clicked() {
                                                let errs = m
                                                    .lsp
                                                    .diagnostics
                                                    .iter()
                                                    .take(8)
                                                    .cloned()
                                                    .collect::<Vec<_>>()
                                                    .join("\n");
                                                if !m.chat_input.is_empty() && !m.chat_input.ends_with('\n') {
                                                    m.chat_input.push('\n');
                                                }
                                                m.chat_input.push_str(&format!("LSP-Fehler:\n{}\n", errs));
                                                m.focus_chat_input = true;
                                                ui.close_menu();
                                            }
                                        }
                                        ui.label(
                                            RichText::new(
                                                "Bei /fix, /explain, /test usw. wird der Datei- & LSP-Kontext automatisch mitgesendet.",
                                            )
                                            .size(10.0)
                                            .color(TEXT_MUTED),
                                        );
                                    },
                                );
                            });
                        });

                        if let Some(cmd) = trigger_cmd {
                            let current = m.chat_input.trim().to_string();
                            if cmd == "/compact" {
                                controller::send_agent_message(m, Some("/compact".into()));
                            } else if !current.is_empty() {
                                let combined = if current.starts_with('/') {
                                    current
                                } else {
                                    format!("{} {}", cmd, current)
                                };
                                controller::send_agent_message(m, Some(combined));
                            } else {
                                // Kein Text im Eingabefeld: bei offener Datei oder /commit direkt ausführen,
                                // sonst Befehl ins Eingabefeld eintragen und fokussieren.
                                match controller::build_slash_prompt(m, cmd, "") {
                                    Ok(prompt) => controller::send_agent_message(m, Some(prompt)),
                                    Err(hint) => {
                                        m.chat_input = format!("{} ", cmd);
                                        m.focus_chat_input = true;
                                        m.status_message = hint.into();
                                    }
                                }
                            }
                        }
else if let Some(focus) = trigger_qa_focus {
                                crate::self_test::trigger_ai_audit(m, focus);
                            }
                        }

                        ui.add_space(4.0);
                        let r = ui.add_sized(
                            [ui.available_width(), 54.0],
                            egui::TextEdit::multiline(&mut m.chat_input).hint_text(m.strings.tr(
                                "Task, question, or /command (e.g. /fix, /explain)...",
                                "Aufgabe, Frage oder /befehl (z. B. /fix, /explain)...",
                            )),
                        );
                        if m.focus_chat_input {
                            r.request_focus();
                            m.focus_chat_input = false;
                        }
                        if r.has_focus()
                            && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
                        {
                            controller::send_agent_message(m, None);
                        }

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(m.strings.tr(
                                    "Enter = Send · Shift+Enter = Newline",
                                    "Enter = Senden · Shift+Enter = Umbruch",
                                ))
                                .size(10.0)
                                .color(TEXT_MUTED),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui
                                    .add_enabled(
                                        !m.agent_busy,
                                        egui::Button::new(
                                            RichText::new(m.strings.tr("Send", "Senden"))
                                                .color(Color32::WHITE),
                                        )
                                        .fill(BG_BUTTON_BLUE),
                                    )
                                    .clicked()
                                {
                                    controller::send_agent_message(m, None);
                                }
                                if m.agent_busy {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                RichText::new(m.strings.tr("Stop", "Abbrechen"))
                                                    .color(Color32::WHITE),
                                            )
                                            .fill(Color32::from_rgb(180, 60, 60)),
                                        )
                                        .on_hover_text(m.strings.tr(
                                            "Cancel running request",
                                            "Laufende Anfrage abbrechen",
                                        ))
                                        .clicked()
                                    {
                                        m.agent_rx = None;
                                        m.agent_busy = false;
                                        m.status_message = m
                                            .strings
                                            .tr("Agent request cancelled.", "Agent-Anfrage abgebrochen.")
                                            .into();
                                    }
                                }
                            });
                        });
                    });

                // Zentraler Chat-Verlauf nimmt exakt den restlichen freien Platz ein
                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show_inside(ui, |ui| {
                        let pointer_dragging = ui.ctx().input(|i| i.pointer.any_down());
                        let has_selection = ui.memory(|mem| mem.has_focus(ui.id()))
                            || ui.ctx().input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Copy)));
                        let stick = !pointer_dragging && !has_selection;
                        let mut copied_msg: Option<String> = None;

                        egui::ScrollArea::vertical()
                            .id_salt("chat_history_scroll")
                            .auto_shrink([false, false])
                            .stick_to_bottom(stick)
                            .show(ui, |ui| {
                                for (idx, msg) in m.chat_history.iter().enumerate() {
                                    let col = match msg.role.as_str() {
                                        "Du" => TEXT_BRIGHT,
                                        "Fehler" => Color32::from_rgb(244, 135, 113),
                                        "Tool-Ergebnis" => Color32::from_rgb(137, 209, 133),
                                        _ => ACCENT_BLUE,
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("{}:", msg.role))
                                                .size(11.0)
                                                .color(col)
                                                .strong(),
                                        );
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .small_button(m.strings.tr("Copy", "Kopieren"))
                                                .on_hover_text(m.strings.tr("Copy message", "Nachricht kopieren"))
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(msg.text.clone());
                                                copied_msg = Some(
                                                    m.strings
                                                        .tr(
                                                            "Message copied to clipboard.",
                                                            "Nachricht in Zwischenablage kopiert.",
                                                        )
                                                        .to_string(),
                                                );
                                            }
                                        });
                                    });
                                    let is_long_tool = msg.role == "Tool-Ergebnis"
                                        && (msg.text.len() > 240 || msg.text.lines().count() > 5);
                                    if is_long_tool {
                                        let line_count = msg.text.lines().count();
                                        egui::CollapsingHeader::new(
                                            RichText::new(format!(
                                                "{} ({} Zeilen)",
                                                m.strings.tr("Show tool output", "Tool-Ausgabe anzeigen"),
                                                line_count
                                            ))
                                            .size(11.0)
                                            .color(Color32::from_rgb(137, 209, 133)),
                                        )
                                        .id_salt(("tool_out", idx))
                                        .default_open(false)
                                        .show(ui, |ui| {
                                            ui.add(
                                                egui::Label::new(
                                                    RichText::new(&msg.text)
                                                        .size(11.5)
                                                        .monospace()
                                                        .color(TEXT_BRIGHT),
                                                )
                                                .selectable(true),
                                            );
                                        });
                                    } else {
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&msg.text).size(12.0).color(TEXT_BRIGHT),
                                            )
                                            .selectable(true),
                                        );
                                    }
                                    ui.add_space(6.0);
                                }
                                if m.agent_busy {
                                    ui.label(
                                        RichText::new(m.strings.tr("Agent is working...", "Agent arbeitet..."))
                                            .italics()
                                            .color(TEXT_MUTED),
                                    );
                                }
                            });
                        if let Some(note) = copied_msg {
                            m.status_message = note;
                        }
                    });
            });

    // 5. LINKE SIDEBAR
}
