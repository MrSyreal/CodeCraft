use super::super::prefs::IdePrefs;
use super::super::widgets::{matches_setting, setting_card};
use super::SectionCtx;
use crate::agent::AgentRole;
use crate::model::CodeCraftModel;
use eframe::egui;

const ALL_ROLES: &[(&str, AgentRole)] = &[
    ("Planner", AgentRole::Planner),
    ("Architect", AgentRole::Architect),
    ("Coder", AgentRole::Coder),
    ("Debugger", AgentRole::Debugger),
    ("Tester", AgentRole::Tester),
    ("Reviewer", AgentRole::Reviewer),
    ("Docs", AgentRole::Docs),
];

fn parse_roles_csv(csv: &str) -> Vec<AgentRole> {
    let mut out = Vec::new();
    for part in csv.split(',') {
        let key = part.trim();
        if let Some((_, r)) = ALL_ROLES.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)) {
            if !out.contains(r) {
                out.push(*r);
            }
        }
    }
    if out.is_empty() {
        out.push(AgentRole::Coder);
    }
    out
}

fn roles_to_csv(roles: &[AgentRole]) -> String {
    roles
        .iter()
        .filter_map(|r| ALL_ROLES.iter().find(|(_, candidate)| candidate == r).map(|(n, _)| *n))
        .collect::<Vec<_>>()
        .join(",")
}

fn apply_preset(m: &mut CodeCraftModel, p: &mut IdePrefs, preset: &str) {
    p.multi_ai_preset = preset.to_string();
    match preset {
        "pipeline" => {
            m.agent_pipeline_mode = true;
            m.active_roles = vec![AgentRole::Planner, AgentRole::Coder, AgentRole::Reviewer];
            m.active_role = AgentRole::Planner;
        }
        "discourse" => {
            p.multi_ai_debate_rounds = p.multi_ai_debate_rounds.max(2);
            p.multi_ai_use_all_models = true;
            m.agent_pipeline_mode = true;
            m.active_roles = vec![AgentRole::Architect, AgentRole::Reviewer, AgentRole::Coder];
            m.active_role = AgentRole::Architect;
        }
        "workshop" => {
            p.multi_ai_debate_rounds = p.multi_ai_debate_rounds.max(2);
            p.multi_ai_use_all_models = true;
            p.multi_ai_auto_verify = true;
            p.qa_worktree_isolation = true;
            m.agent_pipeline_mode = true;
            m.active_roles = vec![
                AgentRole::Planner,
                AgentRole::Coder,
                AgentRole::Tester,
                AgentRole::Reviewer,
            ];
            m.active_role = AgentRole::Planner;
        }
        _ => {
            m.agent_pipeline_mode = false;
            m.active_roles = vec![AgentRole::Coder];
            m.active_role = AgentRole::Coder;
        }
    }
    p.multi_ai_roles = roles_to_csv(&m.active_roles);
}

pub(super) fn render(
    ui: &mut egui::Ui,
    _ctx: &egui::Context,
    m: &mut CodeCraftModel,
    p: &mut IdePrefs,
    def: &IdePrefs,
    sc: SectionCtx<'_>,
) -> usize {
    if sc.cat != 0 && sc.cat != 6 {
        return 0;
    }
    let mut shown = 0usize;
    let title = m.strings.t("settings.multi_ai.title").to_string();
    let desc = m.strings.t("settings.multi_ai.desc").to_string();
    if matches_setting(
        sc.q,
        &title,
        &[
            "ai", "multi", "diskurs", "discourse", "preset", "pipeline", "workshop",
            "runden", "rounds", "agent", "write", "models", "prompt", "rollen", "roles", "qa", "test", "hygiene", "report", "build", "fail", "auto", "ollama", "worktree", "sandbox", "isolation",
        ],
    ) {
        let mut reset = false;
        let modified = p.multi_ai_preset != def.multi_ai_preset
            || p.multi_ai_debate_rounds != def.multi_ai_debate_rounds
            || p.multi_ai_use_all_models != def.multi_ai_use_all_models
            || p.multi_ai_auto_verify != def.multi_ai_auto_verify
            || p.multi_ai_max_write_ops != def.multi_ai_max_write_ops
            || p.multi_ai_roles != def.multi_ai_roles
            || p.multi_ai_discourse_prompt != def.multi_ai_discourse_prompt
            || p.multi_ai_consensus_prompt != def.multi_ai_consensus_prompt
            || p.multi_ai_custom_role_prompt != def.multi_ai_custom_role_prompt
            || p.qa_fail_fast != def.qa_fail_fast
            || p.qa_write_report != def.qa_write_report
            || p.qa_check_hygiene != def.qa_check_hygiene
            || p.qa_check_build != def.qa_check_build
            || p.qa_check_tests != def.qa_check_tests
            || p.qa_max_file_lines != def.qa_max_file_lines
            || p.qa_custom_build_cmd != def.qa_custom_build_cmd
            || p.qa_custom_test_cmd != def.qa_custom_test_cmd
            || p.qa_worktree_isolation != def.qa_worktree_isolation;

        let lbl_preset = m.strings.t("settings.multi_ai.preset").to_string();
        let lbl_fast = m.strings.t("settings.multi_ai.preset_fast").to_string();
        let lbl_pipe = m.strings.t("settings.multi_ai.preset_pipeline").to_string();
        let lbl_disc = m.strings.t("settings.multi_ai.preset_discourse").to_string();
        let lbl_work = m.strings.t("settings.multi_ai.preset_workshop").to_string();
        let lbl_rounds = m.strings.t("settings.multi_ai.debate_rounds").to_string();
        let lbl_all = m.strings.t("settings.multi_ai.use_all_models").to_string();
        let lbl_verify = m.strings.t("settings.multi_ai.auto_verify").to_string();
        let lbl_writes = m.strings.t("settings.multi_ai.max_write_ops").to_string();
        let lbl_roles = m.strings.t("settings.multi_ai.roles").to_string();
        let lbl_prompts = m.strings.t("settings.multi_ai.prompts_heading").to_string();
        let lbl_p_disc = m.strings.t("settings.multi_ai.discourse_prompt").to_string();
        let lbl_p_cons = m.strings.t("settings.multi_ai.consensus_prompt").to_string();
        let lbl_p_cust = m.strings.t("settings.multi_ai.custom_role_prompt").to_string();
        let lbl_hint = m.strings.t("settings.multi_ai.prompt_hint").to_string();
        let lbl_ff = m.strings.t("settings.qa.fail_fast").to_string();
        let lbl_rep = m.strings.t("settings.qa.write_report").to_string();
        let lbl_r_off = m.strings.t("settings.qa.report_off").to_string();
        let lbl_r_fail = m.strings.t("settings.qa.report_on_fail").to_string();
        let lbl_r_all = m.strings.t("settings.qa.report_always").to_string();
        let lbl_qa_sec = m.strings.t("settings.qa.section").to_string();
        let lbl_qa_hyg = m.strings.t("settings.qa.check_hygiene").to_string();
        let lbl_qa_bld = m.strings.t("settings.qa.check_build").to_string();
        let lbl_qa_tst = m.strings.t("settings.qa.check_tests").to_string();
        let lbl_qa_lines = m.strings.t("settings.qa.max_file_lines").to_string();
        let lbl_qa_cbld = m.strings.t("settings.qa.custom_build").to_string();
        let lbl_qa_ctst = m.strings.t("settings.qa.custom_test").to_string();
        let lbl_qa_wt = m.strings.t("settings.qa.worktree_isolation").to_string();
        let lbl_adv_sec = m.strings.t("settings.multi_ai.advisor_section").to_string();
        let lbl_adv_best = m.strings.t("settings.multi_ai.advisor_best").to_string();
        let lbl_adv_inst = m.strings.t("settings.multi_ai.advisor_install").to_string();
        let lbl_adv_scan = m.strings.t("settings.multi_ai.advisor_rescan").to_string();
        let lbl_adv_ok = m.strings.t("settings.multi_ai.advisor_all_good").to_string();
        let is_en = m.strings.t("tr.en_9cfefe") == "en";

        shown += setting_card(
            ui,
            "multiAi.options",
            &title,
            &desc,
            modified,
            sc.only_modified,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(&lbl_preset);
                    for (id, label) in [
                        ("fast", lbl_fast.as_str()),
                        ("pipeline", lbl_pipe.as_str()),
                        ("discourse", lbl_disc.as_str()),
                        ("workshop", lbl_work.as_str()),
                    ] {
                        if ui.selectable_label(p.multi_ai_preset == id, label).clicked() {
                            apply_preset(m, p, id);
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(&lbl_rounds);
                    ui.add(egui::Slider::new(&mut p.multi_ai_debate_rounds, 1..=4));
                });
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut p.multi_ai_use_all_models, &lbl_all);
                    ui.checkbox(&mut p.multi_ai_auto_verify, &lbl_verify);
                    ui.checkbox(&mut p.qa_fail_fast, &lbl_ff);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(&lbl_rep);
                    for (id, label) in [
                        ("off", lbl_r_off.as_str()),
                        ("on_fail", lbl_r_fail.as_str()),
                        ("always", lbl_r_all.as_str()),
                    ] {
                        if ui.selectable_label(p.qa_write_report == id, label).clicked() {
                            p.qa_write_report = id.to_string();
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(&lbl_writes);
                    ui.add(egui::Slider::new(&mut p.multi_ai_max_write_ops, 1..=100));
                });

                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(&lbl_roles);
                    let mut active = parse_roles_csv(&p.multi_ai_roles);
                    let mut changed = false;
                    for (name, role) in ALL_ROLES {
                        let mut is_on = active.contains(role);
                        if ui.selectable_label(is_on, *name).clicked() {
                            is_on = !is_on;
                            if is_on {
                                active.push(*role);
                            } else if active.len() > 1 {
                                active.retain(|r| r != role);
                            }
                            changed = true;
                        }
                    }
                    if changed {
                        p.multi_ai_roles = roles_to_csv(&active);
                        m.active_roles = active.clone();
                        m.active_role = active[0];
                    }
                });

                ui.add_space(4.0);
                egui::CollapsingHeader::new(&lbl_adv_sec)
                    .id_salt("multi_ai_advisor_hdr")
                    .default_open(true)
                    .show(ui, |ui| {
                        let rep = crate::controller::agent::model_advisor::analyze_model_coverage(
                            &m.llm_profiles,
                            &m.available_models,
                            &p.multi_ai_preset,
                            &p.multi_ai_roles,
                            is_en,
                        );
                        let badge_col = match rep.level {
                            crate::controller::agent::model_advisor::CoverageLevel::Good => egui::Color32::from_rgb(78, 195, 115),
                            crate::controller::agent::model_advisor::CoverageLevel::Warn => egui::Color32::from_rgb(230, 180, 70),
                            crate::controller::agent::model_advisor::CoverageLevel::Missing => egui::Color32::from_rgb(225, 85, 85),
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(badge_col, &rep.summary);
                            if ui.small_button(format!("↻ {}", lbl_adv_scan)).clicked() {
                                let cfg = m.agents_config.for_role(&m.active_role).clone();
                                m.available_models = crate::controller::discover_models(&cfg, &m.agents_config.discovery_urls);
                            }
                        });
                        if let Some(best) = &rep.best_auto_pick {
                            ui.label(format!("✦ {} {}", lbl_adv_best, best));
                        }
                        if rep.recommendations.is_empty() {
                            ui.colored_label(badge_col, format!("✓ {}", lbl_adv_ok));
                        } else {
                            for rec in &rep.recommendations {
                                ui.horizontal_wrapped(|ui| {
                                    ui.strong(&rec.model);
                                    ui.label(format!("[{}] — {}", rec.role_hint, rec.reason));
                                    if ui.small_button(format!("⬇ {}", lbl_adv_inst)).clicked() {
                                        crate::controller::start_terminal_command_async(m, &rec.pull_cmd);
                                    }
                                });
                            }
                        }
                    });
                egui::CollapsingHeader::new(&lbl_qa_sec)
                    .id_salt("workspace_qa_rules_hdr")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.checkbox(&mut p.qa_worktree_isolation, &lbl_qa_wt);
                        ui.horizontal_wrapped(|ui| {
                            ui.checkbox(&mut p.qa_check_hygiene, &lbl_qa_hyg);
                            ui.checkbox(&mut p.qa_check_build, &lbl_qa_bld);
                            ui.checkbox(&mut p.qa_check_tests, &lbl_qa_tst);
                        });
                        ui.horizontal(|ui| {
                            ui.label(&lbl_qa_lines);
                            ui.add(egui::Slider::new(&mut p.qa_max_file_lines, 0..=2000));
                        });
                        ui.horizontal(|ui| {
                            ui.label(&lbl_qa_cbld);
                            ui.text_edit_singleline(&mut p.qa_custom_build_cmd);
                        });
                        ui.horizontal(|ui| {
                            ui.label(&lbl_qa_ctst);
                            ui.text_edit_singleline(&mut p.qa_custom_test_cmd);
                        });
                    });
                egui::CollapsingHeader::new(&lbl_prompts)
                    .id_salt("multi_ai_prompts_hdr")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label(&lbl_p_disc);
                        ui.add(
                            egui::TextEdit::multiline(&mut p.multi_ai_discourse_prompt)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .hint_text(&lbl_hint),
                        );
                        ui.label(&lbl_p_cons);
                        ui.add(
                            egui::TextEdit::multiline(&mut p.multi_ai_consensus_prompt)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .hint_text(&lbl_hint),
                        );
                        ui.label(&lbl_p_cust);
                        ui.add(
                            egui::TextEdit::multiline(&mut p.multi_ai_custom_role_prompt)
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .hint_text(&lbl_hint),
                        );
                    });
            },
        );

        if reset {
            p.multi_ai_preset = def.multi_ai_preset.clone();
            p.multi_ai_debate_rounds = def.multi_ai_debate_rounds;
            p.multi_ai_use_all_models = def.multi_ai_use_all_models;
            p.multi_ai_auto_verify = def.multi_ai_auto_verify;
            p.multi_ai_max_write_ops = def.multi_ai_max_write_ops;
            p.multi_ai_roles = def.multi_ai_roles.clone();
            p.multi_ai_discourse_prompt.clear();
            p.multi_ai_consensus_prompt.clear();
            p.multi_ai_custom_role_prompt.clear();
            p.qa_fail_fast = def.qa_fail_fast;
            p.qa_write_report = def.qa_write_report.clone();
            p.qa_check_hygiene = def.qa_check_hygiene;
            p.qa_check_build = def.qa_check_build;
            p.qa_check_tests = def.qa_check_tests;
            p.qa_max_file_lines = def.qa_max_file_lines;
            p.qa_custom_build_cmd.clear();
            p.qa_custom_test_cmd.clear();
            p.qa_worktree_isolation = def.qa_worktree_isolation;
            apply_preset(m, p, &def.multi_ai_preset);
        }
    }
    shown
}
