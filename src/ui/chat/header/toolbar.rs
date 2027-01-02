use eframe::egui::{self, Color32, RichText, Rounding};
use crate::controller;
use crate::model::CodeCraftModel;

#[allow(unused_imports)]
use super::super::*;

pub(super) fn render_toolbar(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };

    let header_w = ui.available_width();
    let is_hamburger_hdr = header_w < 155.0;
    let w_learn = if m.learning_mode { 98.0 } else { 82.0 };
    let w_docs = if m.web_docs_enabled { 84.0 } else { 68.0 };
    let item_widths = [32.0, 26.0, w_learn, w_docs, 36.0, 32.0, 26.0, 26.0];
    let total_all: f32 = 52.0 + item_widths.iter().sum::<f32>();

    let mut visible_count = 0usize;
    if !is_hamburger_hdr {
        if header_w >= total_all {
            visible_count = item_widths.len();
        } else {
            let budget = (header_w - 52.0 - 34.0).max(0.0);
            let mut used = 0.0_f32;
            for w in item_widths {
                if used + w <= budget {
                    used += w;
                    visible_count += 1;
                } else {
                    break;
                }
            }
        }
    }
    let show_history = visible_count >= 1;
    let show_new_chat = visible_count >= 2;
    let show_learn = visible_count >= 3;
    let show_docs = visible_count >= 4;
    let show_api = visible_count >= 5;
    let show_qa = visible_count >= 6;
    let show_cfg = visible_count >= 7;
    let show_reload = visible_count >= 8;
    let has_overflow_hdr = !is_hamburger_hdr && visible_count < item_widths.len();

    let mut toggle_learn = false;
    let mut toggle_docs = false;
    let mut do_reload = false;
    let mut do_open_agents = false;
    let mut do_open_qa = false;
    let mut do_toggle_api = false;
    let mut do_new_session = false;
    let mut switch_to: Option<String> = None;
    let mut delete_id: Option<String> = None;

    ui.horizontal(|ui| {
        ui.label(
            RichText::new(m.strings.t("tr.chat_55dcdf"))
                .strong()
                .size(13.0)
                .color(crate::ui::theme::current(ui.ctx()).text_bright),
        );
        if show_learn {
            let learn_label = if m.learning_mode {
                RichText::new(m.strings.t("tr.learn_on_2ac184")).size(10.5).color(Color32::WHITE)
            } else {
                RichText::new(m.strings.t("tr.learn_2f1a3e")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted)
            };
            let mut learn_btn = egui::Button::new(learn_label).rounding(Rounding::same(3.0));
            if m.learning_mode {
                learn_btn = learn_btn.fill(crate::ui::theme::current(ui.ctx()).accent);
            }
            if ui
                .add(learn_btn)
                .on_hover_text(m.strings.t("tr.guided_learn_mode_simple_explanations_socratic_hin_cdeaa3"))
                .clicked()
            {
                toggle_learn = true;
            }
        }
        if show_docs {
            let docs_label = if m.web_docs_enabled {
                RichText::new(m.strings.t("tr.docs_on_a61d13")).size(10.5).color(Color32::WHITE)
            } else {
                RichText::new(m.strings.t("tr.docs_d319b2")).size(10.5).color(crate::ui::theme::current(ui.ctx()).text_muted)
            };
            let mut docs_btn = egui::Button::new(docs_label).rounding(Rounding::same(3.0));
            if m.web_docs_enabled {
                docs_btn = docs_btn.fill(Color32::from_rgb(46, 125, 92));
            }
            if ui
                .add(docs_btn)
                .on_hover_text(m.strings.t("tr.opt_in_allows_read_only_fetch_docs_for_trusted_doc_f4eef9"))
                .clicked()
            {
                toggle_docs = true;
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if is_hamburger_hdr || has_overflow_hdr {
                let menu_tip = if is_hamburger_hdr {
                    m.strings.t("tr.chat_menu_df285a")
                } else {
                    m.strings.t("tr.more_chat_options_b0978a")
                };
                let menu_id = ui.make_persistent_id("cc_chat_header_overflow");
                let menu_resp = if is_hamburger_hdr {
                    crate::ui::theme::chrome_icon_button(ui, "☰", false, menu_tip)
                } else {
                    crate::ui::theme::chrome_dots_button(ui, menu_tip)
                };
                if menu_resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(menu_id));
                }
                egui::popup_below_widget(
                    ui,
                    menu_id,
                    &menu_resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        crate::ui::theme::chrome_popup_style(ui);
                        ui.set_min_width(220.0);
                        if !show_new_chat
                            && ui.button(m.strings.t("tr.new_chat_session_426d3b")).clicked()
                        {
                            do_new_session = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if !show_history {
                            ui.menu_button(m.strings.t("tr.chat_history_f4e7cd"), |ui| {
                                if m.chat_sessions.is_empty() {
                                    ui.label(
                                        RichText::new(m.strings.t("tr.no_saved_sessions_yet_bb3eb9"))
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
                                            if crate::ui::theme::chrome_close_button(ui, t("Clear session", "Sitzung löschen")).clicked() {
                                                delete_id = Some(sess.id.clone());
                                            }
                                        });
                                    }
                                }
                            });
                        }
                        if (!show_new_chat || !show_history) && (!show_learn || !show_docs) {
                            ui.separator();
                        }
                        if !show_learn {
                            let learn_txt = if m.learning_mode {
                                m.strings.t("tr.learning_mode_on_8c8572")
                            } else {
                                m.strings.t("tr.learning_mode_off_e706c4")
                            };
                            if ui.button(learn_txt).clicked() {
                                toggle_learn = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                        if !show_docs {
                            let docs_txt = if m.web_docs_enabled {
                                m.strings.t("tr.web_docs_on_78f4fe")
                            } else {
                                m.strings.t("tr.web_docs_off_a637a6")
                            };
                            if ui.button(docs_txt).clicked() {
                                toggle_docs = true;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                        if (!show_learn || !show_docs) && (!show_api || !show_qa || !show_cfg || !show_reload) {
                            ui.separator();
                        }
                        if !show_api
                            && ui.button(m.strings.t("tr.api_providers_keys_6f17df")).clicked()
                        {
                            do_toggle_api = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if !show_qa && ui.button("QA & Self-Test (Strg+Alt+T)").clicked() {
                            do_open_qa = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if !show_cfg
                            && ui.button(m.strings.t("tr.open_agents_json_49435b")).clicked()
                        {
                            do_open_agents = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                        if !show_reload
                            && ui.button(m.strings.t("tr.reload_agents_json_c46a9d")).clicked()
                        {
                            do_reload = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
            }

            if show_reload
                && crate::ui::theme::chrome_icon_button(
                    ui,
                    "↻",
                    false,
                    m.strings.t("tr.reload_agents_json_1bcf02"),
                )
                .clicked()
            {
                do_reload = true;
            }
            if show_cfg
                && crate::ui::theme::chrome_icon_button(
                    ui,
                    "⚙",
                    false,
                    m.strings.t("tr.open_agents_json_in_editor_f46612"),
                )
                .clicked()
            {
                do_open_agents = true;
            }
            if show_qa
                && crate::ui::theme::chrome_icon_button(
                    ui,
                    "QA",
                    false,
                    t("Open QA & Parity Audit Self-Test (Ctrl+Alt+T)", "QA & Parity-Audit-Self-Test öffnen (Strg+Alt+T)"),
                )
                .clicked()
            {
                do_open_qa = true;
            }
            if show_api
                && crate::ui::theme::chrome_icon_button(
                    ui,
                    "API",
                    false,
                    m.strings.t("tr.manage_api_providers_keys_644c31"),
                )
                .clicked()
            {
                do_toggle_api = true;
            }
            if show_new_chat
                && crate::ui::theme::chrome_plus_button(
                    ui,
                    m.strings.t("tr.start_new_chat_session_5235ab"),
                )
                .clicked()
            {
                do_new_session = true;
            }
            if show_history {
                let hist_id = ui.make_persistent_id("cc_chat_history_popup");
                let hist_resp = crate::ui::theme::chrome_icon_button(
                    ui,
                    "🕒",
                    false,
                    m.strings.t("tr.saved_chat_sessions_for_this_workspace_ce4149"),
                );
                if hist_resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(hist_id));
                }
                egui::popup_below_widget(
                    ui,
                    hist_id,
                    &hist_resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        crate::ui::theme::chrome_popup_style(ui);
                        ui.set_min_width(225.0);
                        ui.label(
                            RichText::new(m.strings.t("tr.workspace_chat_history_a3565a"))
                                .strong()
                                .size(11.5),
                        );
                        ui.separator();
                        if m.chat_sessions.is_empty() {
                            ui.label(
                                RichText::new(m.strings.t("tr.no_saved_sessions_yet_bb3eb9"))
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
                                        ui.memory_mut(|mem| mem.close_popup());
                                    }
                                    if crate::ui::theme::chrome_close_button(ui, t("Clear session", "Sitzung löschen")).clicked() {
                                        delete_id = Some(sess.id.clone());
                                    }
                                });
                            }
                        }
                    },
                );
            }
        });
    });

    if toggle_learn {
        m.learning_mode = !m.learning_mode;
        m.status_message = if m.learning_mode {
            t("Learn Mode enabled (explanations & Socratic hints).", "Lern-Modus aktiviert (Erklärungen & Socratic Hints).").into()
        } else {
            "Profi-Modus aktiv (Lern-Modus aus).".into()
        };
    }
    if toggle_docs {
        m.web_docs_enabled = !m.web_docs_enabled;
        m.status_message = if m.web_docs_enabled {
            "Web-Doku-Zugriff (fetch_docs, Allowlist) aktiviert.".into()
        } else {
            "Web-Doku-Zugriff deaktiviert (100 % offline).".into()
        };
    }
    if do_reload {
        controller::reload_agents_config(m);
    }
    if do_open_agents {
        controller::open_doc_file(m, "agents.json");
    }
    if do_open_qa {
        crate::model::open_self_test(m);
    }
    if do_toggle_api {
        m.show_api_dialog = !m.show_api_dialog;
    }
    if do_new_session {
        crate::chat_sessions::start_new_session(m);
        m.status_message = m.strings.t("tr.new_chat_session_started_b4df0c").into();
    }
    if let Some(id) = switch_to {
        crate::chat_sessions::switch_session(m, &id);
        m.status_message = m.strings.t("tr.chat_session_loaded_26e749").into();
    }
    if let Some(id) = delete_id {
        crate::chat_sessions::delete_session(m, &id);
        m.status_message = m.strings.t("tr.chat_session_deleted_2941ed").into();
    }
}
