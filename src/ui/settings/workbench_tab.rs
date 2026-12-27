use eframe::egui;
use crate::controller;
use crate::model::{CodeCraftModel, ProfilePreset};
use super::{matches_query, setting_header};

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    q: &str,
) -> usize {
    let mut shown = 0;


    // Workbench (cat == 3): Profile & Panels
    if (!q.is_empty() || cat == 3) && matches_query(q, &["profile", "profil", "workbench", "focus", "ai"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Workspace Profile", "Arbeitsbereich-Profil"),
            m.strings.tr(
                "Quickly switch panel visibility and layout density presets.",
                "Wechselt schnell zwischen vordefinierten Panel- und Layout-Profilen.",
            ),
        );
        ui.horizontal(|ui| {
            for (preset, label) in [
                (ProfilePreset::Default, m.strings.tr("Default", "Standard")),
                (ProfilePreset::Focus, m.strings.tr("Focus (Minimal)", "Fokus (Minimal)")),
                (ProfilePreset::AiFirst, m.strings.tr("AI-First", "KI-Fokus")),
            ] {
                if ui.selectable_label(m.active_profile == preset, label).clicked() {
                    controller::apply_profile(m, ctx, preset);
                }
            }
        });
        ui.add_space(14.0);
    }

    // Window (cat == 4): Panel visibility
    if (!q.is_empty() || cat == 4) && matches_query(q, &["window", "fenster", "sidebar", "panel", "terminal", "chat"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("Panel Visibility", "Panel-Sichtbarkeit"),
            m.strings.tr(
                "Toggle the primary sidebar, AI chat panel, and bottom terminal panel.",
                "Blendet linke Sidebar, KI-Chat-Panel und unteres Terminal-Panel ein oder aus.",
            ),
        );
        ui.checkbox(&mut m.show_left_sidebar, m.strings.tr("Show Primary Sidebar (Left)", "Primäre Sidebar anzeigen (Links)"));
        ui.checkbox(&mut m.show_right_chat, m.strings.tr("Show AI Chat Panel (Right)", "KI-Chat-Panel anzeigen (Rechts)"));
        ui.checkbox(&mut m.show_bottom_panel, m.strings.tr("Show Bottom Panel (Terminal)", "Unteres Panel anzeigen (Terminal)"));
        ui.add_space(14.0);
    }

    // Chat (cat == 5): AI Chat & Providers
    if (!q.is_empty() || cat == 5) && matches_query(q, &["chat", "ai", "ki", "llm", "provider", "api", "context", "agent", "steps", "loop", "safety", "shell", "guard", "sicherheit", "schritte", "schleife"]) {
        shown += 1;
        setting_header(
            ui,
            m.strings.tr("AI Chat & Context", "KI-Chat & Kontext"),
            m.strings.tr(
                "Configure how the AI agent receives context from open files and which LLM provider is active.",
                "Legt fest, wie der KI-Agent Kontext aus offenen Dateien erhält und welcher LLM-Anbieter aktiv ist.",
            ),
        );
        ui.checkbox(
            &mut m.attach_active_tab,
            m.strings.tr(
                "Automatically attach active editor tab to chat",
                "Aktive Editor-Datei automatisch an Chat anhängen",
            ),
        );
        ui.add_space(6.0);
        if ui
            .button(m.strings.tr("Configure LLM / API Providers...", "LLM- / API-Anbieter konfigurieren..."))
            .clicked()
        {
            m.show_api_dialog = true;
        }
        ui.add_space(14.0);

        setting_header(
            ui,
            m.strings.tr("AI Agent Safety & Limits", "KI-Agent: Sicherheit & Limits"),
            m.strings.tr(
                "Protect against destructive shell commands, endless tool loops, and unexpected cloud API costs.",
                "Schützt vor destruktiven Shell-Befehlen, Endlosschleifen bei Tool-Aufrufen und unerwarteten Cloud-API-Kosten.",
            ),
        );
        ui.checkbox(
            &mut m.shell_safety_filter,
            m.strings.tr(
                "Block destructive shell commands in run_command (rm -rf, sudo, force-push, pipe-to-shell)",
                "Destruktive Shell-Befehle in run_command blockieren (rm -rf, sudo, Force-Push, Pipe-to-Shell)",
            ),
        );
        ui.checkbox(
            &mut m.agent_loop_guard,
            m.strings.tr(
                "Stop repeated identical tool calls automatically (Loop Guard)",
                "Wiederholte identische Tool-Aufrufe automatisch stoppen (Loop-Guard)",
            ),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(m.strings.tr(
                "Max tool steps per request (Local / Ollama):",
                "Max. Tool-Schritte pro Auftrag (Lokal / Ollama):",
            ));
            ui.add(egui::DragValue::new(&mut m.agent_max_steps_local).range(1..=50));
        });
        ui.horizontal(|ui| {
            ui.label(m.strings.tr(
                "Max tool steps per request (Cloud APIs):",
                "Max. Tool-Schritte pro Auftrag (Cloud-APIs):",
            ));
            ui.add(egui::DragValue::new(&mut m.agent_max_steps_cloud).range(1..=50));
        });
        ui.add_space(14.0);
    }

    shown += super::render_workbench_flags(ui, ctx, m, q);

    shown += super::render_ide_terminal_options(ui, ctx, m, q);

    shown
}
