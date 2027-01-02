use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;


use super::*;

pub(super) fn render_page(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
    let _ = ctx;
    match m.welcome_page {
                    1 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Erste Schritte mit CodeCraft").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("tr.set_up_your_workspace_cleanly_and_learn_the_key_wo_225cf3")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.t("tr.1_open_project_folder_workspace_f57516"), m.strings.t("tr.click_open_folder_in_the_explorer_on_the_left_to_m_cfcba6")),
                                    (m.strings.t("tr.2_create_edit_files_0db735"), m.strings.t("tr.use_the_in_the_tab_bar_or_ctrl_n_to_create_a_new_t_76e95a")),
                                    (m.strings.t("tr.3_customize_your_layout_89d313"), m.strings.t("tr.sidebar_right_agent_panel_and_bottom_terminal_work_275dcf")),
                                    (m.strings.t("tr.4_configuration_data_privacy_e5743e"), m.strings.t("tr.all_provider_settings_are_stored_locally_in_config_4a5e2f")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    2 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Grundlagen erlernen").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("tr.get_a_detailed_overview_of_navigation_tabs_and_dai_70fb1e")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.t("tr.tabs_context_menus_6dae35"), m.strings.t("tr.right_click_any_tab_for_close_close_others_close_r_5150dc")),
                                    (m.strings.t("tr.welcome_page_subpages_dca2ad"), m.strings.t("tr.the_welcome_page_stays_accessible_via_its_tab_and__fdb68a")),
                                    (m.strings.t("tr.find_replace_navigation_2bc70c"), m.strings.t("tr.use_ctrl_f_ctrl_h_to_search_in_the_active_file_ctr_17de49")),
                                    (m.strings.t("tr.extensibility_apis_7968e1"), m.strings.t("tr.connect_codecraft_to_local_models_or_external_clou_883be1")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .button(m.strings.t("tr.open_ai_providers_apis_d5681e"))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                }
                            });
                    }
                    3 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.t("tr.local_ai_apis_ollama_866357")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("welcome.ollama_desc")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.t("tr.automatic_ollama_detection_fd6701"), m.strings.t("tr.in_the_local_ai_tab_codecraft_automatically_checks_0753b9")),
                                    (m.strings.t("tr.download_custom_models_pull_560f16"), m.strings.t("tr.just_enter_a_model_name_e_g_qwen2_5_coder_7b_or_ll_27764f")),
                                    (m.strings.t("tr.cloud_presets_custom_providers_998011"), m.strings.t("tr.use_the_presets_tab_to_add_providers_like_openrout_b83de2")),
                                    (m.strings.t("tr.network_remote_endpoints_87ccce"), m.strings.t("tr.in_addition_to_localhost_11434_you_can_configure_r_c769ee")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .add(egui::Button::new(RichText::new(m.strings.t("tr.open_api_manager_local_ai_f206ca")).color(Color32::WHITE)).fill(crate::ui::theme::current(ui.ctx()).accent))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                    m.api_dialog_tab = 2;
                                }
                            });
                    }
                    4 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.t("tr.ai_agents_autopilot_31d570")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("tr.control_precisely_how_autonomously_ai_agents_may_w_ffe0a1")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.t("tr.mode_ask_safe_743d86"), m.strings.t("tr.ideal_for_understanding_and_reviewing_the_agent_an_ec0016")),
                                    (m.strings.t("tr.mode_smart_semi_automatic_d2f027"), m.strings.t("tr.read_and_search_operations_run_uninterrupted_befor_45f18f")),
                                    (m.strings.t("tr.mode_auto_fully_automatic_8e6109"), m.strings.t("tr.planner_coder_and_reviewer_autonomously_complete_m_be8e11")),
                                    (m.strings.t("tr.role_breakdown_d1ac77"), m.strings.t("tr.the_planner_breaks_the_task_into_clear_steps_the_c_e7f8e8")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    5 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.t("tr.terminal_build_workflows_a7e7e1")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("tr.use_full_shell_power_directly_inside_the_editor_wi_0ffe4a")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.t("tr.integrated_pty_terminal_08df56"), m.strings.t("tr.a_real_shell_session_is_available_at_the_bottom_to_b6fd5f")),
                                    (m.strings.t("tr.async_background_commands_083d01"), m.strings.t("tr.long_running_tasks_like_model_downloads_or_builds__fbbcc2")),
                                    ("Direkte Fehlerkontrolle", "Compiler-Meldungen und Warnungen erscheinen unmittelbar im Terminal, sodass du Zeilennummern und Dateinamen sofort wiederfindest."),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    6 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.t("tr.back_to_overview_f5e3f9")).color(crate::ui::theme::current(ui.ctx()).accent))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Debuggen & Tests").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.t("tr.isolate_bugs_systematically_and_trace_execution_fl_8762fa")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (keys, desc) in [
                                    (m.strings.t("tr.f5_start_continue_abe8f6"), m.strings.t("tr.starts_the_debugger_or_continues_execution_to_the__591da4")),
                                    (m.strings.t("tr.f10_step_over_c24178"), m.strings.t("tr.executes_the_current_line_without_stepping_into_ca_bfb3cc")),
                                    (m.strings.t("tr.f11_step_into_279308"), m.strings.t("tr.steps_directly_into_the_called_function_to_inspect_1c2203")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(keys).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).accent));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
        _ => {}
    }
}
