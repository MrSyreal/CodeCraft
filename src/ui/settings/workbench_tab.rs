use super::widgets::{matches_setting, setting_card};
use crate::controller;
use crate::model::{CodeCraftModel, ProfilePreset};
use eframe::egui;

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;
    let searching = !q.is_empty() || super::widgets::is_only_modified(ctx);

    // Workbench (cat == 3): Profile & Panels
    if cat == 3 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "wb_profile");
    }
    if (searching || cat == 3)
        && matches_setting(
            q,
            "workbench.profile",
            &["profile", "profil", "workbench", "focus", "ai"],
        )
    {
        let mut reset = false;
        let modified = m.active_profile != ProfilePreset::Default;
        let mut chosen_profile: Option<ProfilePreset> = None;
        shown += setting_card(
            ui,
            "workbench.profile",
            m.strings.tr("Workspace Profile", "Arbeitsbereich-Profil"),
            m.strings.tr(
                "Quickly switch panel visibility and layout density presets.",
                "Wechselt schnell zwischen vordefinierten Panel- und Layout-Profilen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    for (preset, label) in [
                        (ProfilePreset::Default, m.strings.tr("Default", "Standard")),
                        (
                            ProfilePreset::Focus,
                            m.strings.tr("Focus (Minimal)", "Fokus (Minimal)"),
                        ),
                        (ProfilePreset::AiFirst, m.strings.tr("AI-First", "KI-Fokus")),
                    ] {
                        if ui
                            .selectable_label(m.active_profile == preset, label)
                            .clicked()
                        {
                            chosen_profile = Some(preset);
                        }
                    }
                });
            },
        );
        if reset {
            controller::apply_profile(m, ctx, ProfilePreset::Default);
        } else if let Some(preset) = chosen_profile {
            controller::apply_profile(m, ctx, preset);
        }
    }

    // Window (cat == 4): Panel visibility
    if cat == 4 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "win_panels");
    }
    if (searching || cat == 4)
        && matches_setting(
            q,
            "window.panelVisibility",
            &["window", "fenster", "sidebar", "panel", "terminal", "chat"],
        )
    {
        let mut reset = false;
        let modified = !m.show_left_sidebar || !m.show_right_chat || !m.show_bottom_panel;
        let l1 = m.strings.tr(
            "Show Primary Sidebar (Left)",
            "Primäre Sidebar anzeigen (Links)",
        );
        let l2 = m.strings.tr(
            "Show AI Chat Panel (Right)",
            "KI-Chat-Panel anzeigen (Rechts)",
        );
        let l3 = m.strings.tr(
            "Show Bottom Panel (Terminal)",
            "Unteres Panel anzeigen (Terminal)",
        );
        shown += setting_card(
            ui,
            "window.panelVisibility",
            m.strings.tr("Panel Visibility", "Panel-Sichtbarkeit"),
            m.strings.tr(
                "Toggle the primary sidebar, AI chat panel, and bottom terminal panel.",
                "Blendet linke Sidebar, KI-Chat-Panel und unteres Terminal-Panel ein oder aus.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.show_left_sidebar, l1);
                ui.checkbox(&mut m.show_right_chat, l2);
                ui.checkbox(&mut m.show_bottom_panel, l3);
            },
        );
        if reset {
            m.show_left_sidebar = true;
            m.show_right_chat = true;
            m.show_bottom_panel = true;
        }
    }

    // Chat (cat == 5): AI Chat & Providers
    if cat == 5 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "chat_provider");
    }
    if (searching || cat == 5)
        && matches_setting(
            q,
            "chat.context.attachActiveTab",
            &[
                "chat", "ai", "ki", "llm", "provider", "api", "context", "agent",
            ],
        )
    {
        let mut reset = false;
        let modified = !m.attach_active_tab;
        let attach_lbl = m.strings.tr(
            "Automatically attach active editor tab to chat",
            "Aktive Editor-Datei automatisch an Chat anhängen",
        );
        let api_lbl = m.strings.tr(
            "Configure LLM / API Providers...",
            "LLM- / API-Anbieter konfigurieren...",
        );
        shown += setting_card(
            ui,
            "chat.context.attachActiveTab",
            m.strings.tr("AI Chat & Context", "KI-Chat & Kontext"),
            m.strings.tr(
                "Configure how the AI agent receives context from open files and which LLM provider is active.",
                "Legt fest, wie der KI-Agent Kontext aus offenen Dateien erhält und welcher LLM-Anbieter aktiv ist.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.attach_active_tab, attach_lbl);
                ui.add_space(6.0);
                if ui.button(api_lbl).clicked() {
                    m.show_api_dialog = true;
                }
            },
        );
        if reset {
            m.attach_active_tab = true;
        }
    }

    if cat == 5 && q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "chat_safety");
    }
    if (searching || cat == 5)
        && matches_setting(
            q,
            "chat.agent.safetyAndLimits",
            &[
                "agent",
                "steps",
                "loop",
                "safety",
                "shell",
                "guard",
                "sicherheit",
                "schritte",
                "schleife",
            ],
        )
    {
        let mut reset = false;
        let modified = !m.shell_safety_filter || !m.agent_loop_guard;
        let safety_lbl = m.strings.tr(
            "Block destructive shell commands in run_command (rm -rf, sudo, force-push, pipe-to-shell)",
            "Destruktive Shell-Befehle in run_command blockieren (rm -rf, sudo, Force-Push, Pipe-to-Shell)",
        );
        let loop_lbl = m.strings.tr(
            "Stop repeated identical tool calls automatically (Loop Guard)",
            "Wiederholte identische Tool-Aufrufe automatisch stoppen (Loop-Guard)",
        );
        let local_lbl = m.strings.tr(
            "Max tool steps per request (Local / Ollama):",
            "Max. Tool-Schritte pro Auftrag (Lokal / Ollama):",
        );
        let cloud_lbl = m.strings.tr(
            "Max tool steps per request (Cloud APIs):",
            "Max. Tool-Schritte pro Auftrag (Cloud-APIs):",
        );
        shown += setting_card(
            ui,
            "chat.agent.safetyAndLimits",
            m.strings.tr("AI Agent Safety & Limits", "KI-Agent: Sicherheit & Limits"),
            m.strings.tr(
                "Protect against destructive shell commands, endless tool loops, and unexpected cloud API costs.",
                "Schützt vor destruktiven Shell-Befehlen, Endlosschleifen bei Tool-Aufrufen und unerwarteten Cloud-API-Kosten.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.shell_safety_filter, safety_lbl);
                ui.checkbox(&mut m.agent_loop_guard, loop_lbl);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(local_lbl);
                    ui.add(egui::DragValue::new(&mut m.agent_max_steps_local).range(1..=50));
                });
                ui.horizontal(|ui| {
                    ui.label(cloud_lbl);
                    ui.add(egui::DragValue::new(&mut m.agent_max_steps_cloud).range(1..=50));
                });
            },
        );
        if reset {
            m.shell_safety_filter = true;
            m.agent_loop_guard = true;
        }
    }

    if searching || cat == 3 || cat == 4 {
        shown += super::render_workbench_flags(ui, ctx, m, q);
    }
    shown
}
