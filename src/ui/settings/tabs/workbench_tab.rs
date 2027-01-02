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
            m.strings.t("tr.workspace_profile_a43c54"),
            m.strings.t("tr.quickly_switch_panel_visibility_and_layout_density_4ee337"),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    for (preset, label) in [
                        (ProfilePreset::Default, m.strings.t("tr.default_7a1920")),
                        (
                            ProfilePreset::Focus,
                            m.strings.t("tr.focus_minimal_1be9d0"),
                        ),
                        (ProfilePreset::AiFirst, m.strings.t("tr.ai_first_5dcec1")),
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
        let l1 = m.strings.t("tr.show_primary_sidebar_left_b2bfa0");
        let l2 = m.strings.t("tr.show_ai_chat_panel_right_cd8458");
        let l3 = m.strings.t("tr.show_bottom_panel_terminal_659fd7");
        shown += setting_card(
            ui,
            "window.panelVisibility",
            m.strings.t("tr.panel_visibility_898ae7"),
            m.strings.t("tr.toggle_the_primary_sidebar_ai_chat_panel_and_botto_dd94c1"),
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
        let attach_lbl = m.strings.t("tr.automatically_attach_active_editor_tab_to_chat_d69978");
        let api_lbl = m.strings.t("tr.configure_llm_api_providers_1f7ece");
        shown += setting_card(
            ui,
            "chat.context.attachActiveTab",
            m.strings.t("tr.ai_chat_context_39379b"),
            m.strings.t("tr.configure_how_the_ai_agent_receives_context_from_o_c2ab87"),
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
        let safety_lbl = m.strings.t("tr.block_destructive_shell_commands_in_run_command_rm_95241c");
        let loop_lbl = m.strings.t("tr.stop_repeated_identical_tool_calls_automatically_l_78f8d6");
        let local_lbl = m.strings.t("tr.max_tool_steps_per_request_local_ollama_891968");
        let cloud_lbl = m.strings.t("tr.max_tool_steps_per_request_cloud_apis_3d4d64");
        shown += setting_card(
            ui,
            "chat.agent.safetyAndLimits",
            m.strings.t("tr.ai_agent_safety_limits_9867ad"),
            m.strings.t("tr.protect_against_destructive_shell_commands_endless_4df9a8"),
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
