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

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
        egui::SidePanel::right("chat_panel")
            .default_width(330.0)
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
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let stages = [
                        (1u8, AgentRole::Planner, "1. Planner"),
                        (2u8, AgentRole::Coder, "2. Coder"),
                        (3u8, AgentRole::Reviewer, "3. Reviewer"),
                    ];
                    for (idx, role, label) in stages {
                        let color = if m.workflow_stage == idx {
                            ACCENT_BLUE
                        } else if m.workflow_stage > idx {
                            Color32::from_rgb(78, 180, 110)
                        } else {
                            Color32::from_rgb(55, 55, 58)
                        };
                        let text_col = if m.workflow_stage >= idx { Color32::WHITE } else { TEXT_MUTED };
                        let btn = egui::Button::new(RichText::new(label).size(11.0).color(text_col))
                            .fill(color)
                            .rounding(Rounding::same(3.0));
                        if ui.add(btn).clicked() {
                            m.active_role = role;
                        }
                        if idx < 3 {
                            ui.label(RichText::new("→").color(TEXT_MUTED));
                        }
                    }
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(m.strings.tr("Mode:", "Modus:")).size(11.0).color(TEXT_MUTED));
                    let modes = [
                        (0u8, m.strings.tr("Ask", "Fragen"), m.strings.tr("Ask before every tool action", "Vor jeder Tool-Aktion nachfragen")),
                        (1u8, "Smart", m.strings.tr("Read automatically, ask on edits", "Lesen automatisch, bei Änderungen fragen")),
                        (2u8, "Auto", m.strings.tr("Fully automatic (Autopilot)", "Vollautomatisch (Autopilot)")),
                    ];
                    for (val, label, tip) in modes {
                        let active = m.agent_mode == val;
                        let btn = egui::Button::new(
                            RichText::new(label)
                                .size(11.0)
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
                let cfg = m.agents_config.for_role(&m.active_role);
                let host_info = if cfg.model == "auto" && cfg.server == "auto" {
                    m.strings.tr("Auto-discovery active", "Auto-Discovery aktiv").to_string()
                } else {
                    format!("{} @ {}", cfg.model, cfg.server)
                };
                ui.label(RichText::new(host_info).size(10.5).color(TEXT_MUTED));
                ui.separator();

                let reserved = if m.pending_action.is_some() { 195.0 } else { 90.0 };
                let chat_h = (ui.available_height() - reserved).max(60.0);
                egui::ScrollArea::vertical().max_height(chat_h).stick_to_bottom(true).show(ui, |ui| {
                    for msg in &m.chat_history {
                        let col = match msg.role.as_str() {
                            "Du" => TEXT_BRIGHT,
                            "Fehler" => Color32::from_rgb(244, 135, 113),
                            "Tool-Ergebnis" => Color32::from_rgb(137, 209, 133),
                            _ => ACCENT_BLUE,
                        };
                        ui.label(RichText::new(format!("{}:", msg.role)).size(11.0).color(col).strong());
                        ui.label(RichText::new(&msg.text).size(12.0).color(TEXT_BRIGHT));
                        ui.add_space(6.0);
                    }
                    if m.agent_busy {
                        ui.label(RichText::new(m.strings.tr("Agent is working...", "Agent arbeitet...")).italics().color(TEXT_MUTED));
                    }
                });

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
                                egui::ScrollArea::vertical().id_salt("diff_card").max_height(140.0).show(ui, |ui| {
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

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(!m.agent_busy, egui::Button::new(RichText::new(m.strings.tr("Send", "Senden")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                .clicked()
                            {
                                controller::send_agent_message(m, None);

                    ui.horizontal_wrapped(|ui| {
                        for (cmd, tip) in [
                            ("/fix", "LSP-Fehler analysieren & fixen"),
                            ("/explain", "Aktiven Code erklären"),
                            ("/test", "Tests für aktuelle Datei vorschlagen"),
                            ("/compact", "Chat-Verlauf kompakt zusammenfassen"),
                            ("/qa", "Vollständigen QA-Self-Test starten"),
                        ] {
                            if ui.small_button(cmd).on_hover_text(tip).clicked() {
                                if cmd == "/qa" {
                                } else if cmd == "/compact" {
                                    let n = m.chat_history.len();
                                    if n > 2 {
                                        m.chat_history.drain(0..n - 2);
                                        m.status_message = "Chat-Kontext komprimiert.".into();
                                    }
                                } else {
                                    let file_ctx = m.tabs.get(m.active_tab)
                                        .and_then(|t| t.path.as_ref())
                                        .map(|p| p.display().to_string())
                                        .unwrap_or_else(|| "aktuelle Datei".into());
                                    let err_ctx = if m.lsp.diagnostics.is_empty() {
                                        String::new()
                                    } else {
                                        format!("\nLSP:\n{}", m.lsp.diagnostics.iter().take(8).cloned().collect::<Vec<_>>().join("\n"))
                                    };
                                    controller::send_agent_message(
                                        m,
                                        Some(format!("{} für {}{}", cmd, file_ctx, err_ctx)),
                                    );
                                }
                            }
                        }
                    });
                    egui::CollapsingHeader::new(format!("Kontext: Datei / LSP ({}) / Terminal", m.lsp.diagnostics.len()))
                        .default_open(false)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Aktive Datei: {} | Diagnosen: {}",
                                    m.tabs.get(m.active_tab).map(|t| t.title.as_str()).unwrap_or("keine"),
                                    m.lsp.diagnostics.len()
                                ))
                                .size(11.0)
                                .color(TEXT_MUTED),
                            );
                        });

                            }
                        });
                    });
                    let r = ui.add_sized([ui.available_width(), 44.0], egui::TextEdit::multiline(&mut m.chat_input).hint_text(m.strings.tr("Task for the agent...", m.strings.tr("Task for the agent...", "Aufgabe an den Agenten..."))));
                    if r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift) {
                        controller::send_agent_message(m, None);
                    }
                });
            });

    // 5. LINKE SIDEBAR
}
