mod my_providers_tab;
mod ollama;
mod ollama_tab;
mod presets_tab;
mod profiles;

use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;
use crate::ui::clipboard_menu::attach_text_edit_context_menu;

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_api_dialog {
        let mut open_api = true;
        let mut close_api = false;

        if m.selected_api_idx >= m.llm_profiles.len() {
            m.selected_api_idx = 0;
        }

        let is_en = m.strings.tr("en", "de") == "en";
        let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
        let installed_id = egui::Id::new("cc_ollama_installed_cache");
        let confirm_del_id = egui::Id::new("cc_ollama_confirm_delete");
        let model_filter_id = egui::Id::new("cc_ollama_model_filter");

        let mut installed_models: Vec<ollama::InstalledOllamaModel> =
            ctx.data(|d| d.get_temp::<Vec<ollama::InstalledOllamaModel>>(installed_id))
                .unwrap_or_default();
        let mut confirm_delete: Option<String> =
            ctx.data(|d| d.get_temp::<String>(confirm_del_id));
        let mut model_filter: String =
            ctx.data(|d| d.get_temp::<String>(model_filter_id))
                .unwrap_or_default();
        let sub_tab_id = egui::Id::new("cc_my_providers_sub_tab");
        let mut sub_tab: u8 = ctx.data(|d| d.get_temp::<u8>(sub_tab_id)).unwrap_or(0);

        if installed_models.is_empty() {
            let ollama_base = m
                .llm_profiles
                .iter()
                .find(|p| p.kind == crate::llm::LlmProviderKind::Ollama)
                .map(|p| p.base_url.as_str())
                .unwrap_or("http://127.0.0.1:11434");
            installed_models = ollama::fetch_installed_ollama_models(ollama_base);
            if !installed_models.is_empty() {
                ctx.data_mut(|d| {
                                                d.insert_temp(installed_id, installed_models.clone());
                                                for srv in profiles::LOCAL_SERVERS {
                                                    d.remove::<bool>(egui::Id::new(("cc_bin_installed", srv.bin)));
                                                }
                                            });
            }
        }

        let active_name = m
            .llm_profiles
            .get(m.active_llm_profile)
            .map(|p| format!("{} ({})", p.name, p.model))
            .unwrap_or_else(|| "-".into());

        egui::Window::new(t("AI Providers & Models", "KI-Anbieter & Modelle"))
            .collapsible(true)
            .resizable(true)
            .open(&mut open_api)
            .default_width(640.0)
            .default_height(560.0)
            .show(ctx, |ui| {
                let theme = crate::ui::theme::current(ui.ctx());

                // Kopfzeile: Primär-/Fallback-Routing + Status-Pills
                egui::Frame::none()
                    .fill(theme.bg_input)
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::symmetric(10.0, 7.0))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                RichText::new(format!("{}: {}", t("Primary", "Primär"), active_name))
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::from_rgb(137, 209, 133)),
                            );
                            ui.separator();
                            ui.label(RichText::new("Fallback:").size(11.5).color(theme.text_muted));
                            let fb_resp = ui.add(
                                egui::TextEdit::singleline(&mut m.fallback_model)
                                    .desired_width(155.0)
                                    .hint_text(t("e.g. qwen2.5-coder:7b", "z. B. qwen2.5-coder:7b")),
                            );
                            attach_text_edit_context_menu(&fb_resp, &mut m.fallback_model, is_en);
                            egui::ComboBox::from_id_salt("cc_fallback_pick")
                                .selected_text("▾")
                                .width(32.0)
                                .height(240.0)
                                .show_ui(ui, |ui| {
                                    ui.set_max_height(220.0);
                                    if ui.selectable_label(m.fallback_model.is_empty(), t("(no fallback)", "(kein Fallback)")).clicked() {
                                        m.fallback_model.clear();
                                    }
                                    for item in &installed_models {
                                        if ui.selectable_label(m.fallback_model == item.name, &item.name).clicked() {
                                            m.fallback_model = item.name.clone();
                                        }
                                    }
                                    for mdl in &m.available_models {
                                        if !installed_models.iter().any(|i| &i.name == mdl)
                                            && ui.selectable_label(m.fallback_model == *mdl, mdl).clicked()
                                        {
                                            m.fallback_model = mdl.clone();
                                        }
                                    }
                                });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{}: {}", t("Local", "Lokal"), installed_models.len()))
                                        .size(11.0)
                                        .color(theme.text_muted),
                                );
                            });
                        });
                    });

                ui.add_space(6.0);

                // Klare 3-Tab-Navigation
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.api_dialog_tab, 0, t("  My Providers  ", "  Meine Provider  "));
                    ui.selectable_value(&mut m.api_dialog_tab, 1, m.strings.tr("  + Add (Presets)  ", "  + Hinzufügen (Presets)  "));
                    ui.selectable_value(&mut m.api_dialog_tab, 2, format!("  {} ({})  ", t("Local AI", "Lokale KI"), installed_models.len()));
                });
                ui.separator();

                let remove_idx = egui::ScrollArea::vertical()
                    .id_salt("api_dialog_scroll")
                    .max_height(400.0)
                    .show(ui, |ui| {
                        match m.api_dialog_tab {
                            0 => my_providers_tab::render(ui, ctx, m, &mut sub_tab, &installed_models, is_en),
                            1 => { presets_tab::render(ui, ctx, m, is_en); None }
                            _ => { ollama_tab::render(
        ui,
        ctx,
        m,
        ollama_tab::OllamaTabState {
            installed_models: &mut installed_models,
            installed_id,
            model_filter: &mut model_filter,
            confirm_delete: &mut confirm_delete,
        },
        is_en,
    ); None }
                        }
                    })
                    .inner;

                ctx.data_mut(|d| {
                    d.insert_temp(sub_tab_id, sub_tab);
                    d.insert_temp(model_filter_id, model_filter);
                    if let Some(ref del) = confirm_delete {
                        d.insert_temp(confirm_del_id, del.clone());
                    } else {
                        d.remove::<String>(confirm_del_id);
                    }
                });

                if let Some(idx) = remove_idx {
                    if m.llm_profiles.len() > 1 {
                        m.llm_profiles.remove(idx);
                        if m.selected_api_idx >= m.llm_profiles.len() {
                            m.selected_api_idx = m.llm_profiles.len() - 1;
                        }
                        if m.active_llm_profile >= m.llm_profiles.len() {
                            m.active_llm_profile = 0;
                        }
                    }
                }

                ui.add_space(8.0);
                ui.separator();
                if !m.api_test_status.is_empty() {
                    let is_ok = m.api_test_status.starts_with('✔');
                    let is_err = m.api_test_status.starts_with('✖');
                    let (bg, border, fg) = if is_ok {
                        (
                            Color32::from_rgb(28, 46, 34),
                            Color32::from_rgb(80, 190, 115),
                            Color32::from_rgb(165, 235, 185),
                        )
                    } else if is_err {
                        (
                            Color32::from_rgb(52, 28, 30),
                            Color32::from_rgb(225, 95, 95),
                            Color32::from_rgb(255, 185, 185),
                        )
                    } else {
                        (
                            theme.bg_input,
                            theme.accent,
                            theme.text_bright,
                        )
                    };
                    let mut clear_status = false;
                    egui::Frame::none()
                        .fill(bg)
                        .stroke(Stroke::new(1.0_f32, border))
                        .rounding(Rounding::same(4.0))
                        .inner_margin(Margin::same(8.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Status:").strong().size(11.0).color(fg));
                                let status_resp = ui.add(
                                    egui::Label::new(RichText::new(&m.api_test_status).size(11.0).color(fg))
                                        .selectable(true),
                                );
                                status_resp.context_menu(|ui| {
                                    if ui.button(t("Copy Status", "Status kopieren")).clicked() {
                                        ui.ctx().copy_text(m.api_test_status.clone());
                                        ui.close_menu();
                                    }
                                    if ui.button(t("Clear Status", "Status leeren")).clicked() {
                                        clear_status = true;
                                        ui.close_menu();
                                    }
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("✕").clicked() {
                                        clear_status = true;
                                    }
                                });
                            });
                        });
                    if clear_status {
                        m.api_test_status.clear();
                    }
                }

                let job_log_id = egui::Id::new("cc_install_job_log");
                let job_pid_id = egui::Id::new("cc_install_job_pid");
                let job_rx_id = egui::Id::new("cc_install_job_rx");

                if let Some(holder) = ctx.data(|d| d.get_temp::<std::sync::Arc<ollama::InstallRx>>(job_rx_id)) {
                    if let Ok(rx) = holder.0.lock() {
                        let mut log = ctx.data(|d| d.get_temp::<String>(job_log_id)).unwrap_or_default();
                        while let Ok(line) = rx.try_recv() {
                            log.push_str(&line);
                            if !line.ends_with('\n') {
                                log.push('\n');
                            }
                            if log.len() > 24_000 {
                                let drop_n = log.len() - 24_000;
                                log.drain(..drop_n);
                            }
                        }
                        ctx.data_mut(|d| d.insert_temp(job_log_id, log));
                    }
                }

                let active_pid: Option<u32> = ctx.data(|d| d.get_temp::<u32>(job_pid_id));
                let job_log: String = ctx.data(|d| d.get_temp::<String>(job_log_id)).unwrap_or_default();
                if job_log.contains("[fertig:") {
                    ctx.data_mut(|d| d.remove::<u32>(job_pid_id));
                }
                if active_pid.is_some() {
                    ctx.request_repaint_after(std::time::Duration::from_millis(200));
                }
                if active_pid.is_some() || !job_log.trim().is_empty() {
                    ui.add_space(4.0);
                    egui::Frame::none()
                        .fill(theme.bg_input)
                        .rounding(Rounding::same(4.0))
                        .inner_margin(Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new(t("Installation Log (read-only)", "Installations-Log (schreibgeschützt)")).strong().size(10.5));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if let Some(pid) = active_pid {
                                        if ui.small_button(t("Cancel", "Abbrechen")).clicked() {
                                            let _ = std::process::Command::new("kill")
                                                .args(["-TERM", &pid.to_string()])
                                                .status();
                                            ctx.data_mut(|d| d.remove::<u32>(job_pid_id));
                                            m.api_test_status = format!("{} (PID {}).", t("Installation cancelled", "Installation abgebrochen"), pid);
                                        }
                                    } else if ui.small_button(t("Clear Log", "Log leeren")).clicked() {
                                        ctx.data_mut(|d| d.remove::<String>(job_log_id));
                                    }
                                });
                            });
                            egui::ScrollArea::vertical()
                                .id_salt("cc_install_log_scroll")
                                .max_height(90.0)
                                .stick_to_bottom(true)
                                .show(ui, |ui| {
                                    let mut view = job_log.clone();
                                    ui.add(
                                        egui::TextEdit::multiline(&mut view)
                                            .font(egui::TextStyle::Monospace)
                                            .desired_width(f32::INFINITY)
                                            .interactive(false),
                                    );
                                });
                        });
                }

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(m.strings.tr("Save", "Speichern")).color(crate::ui::theme::contrast_on(theme.accent)),
                            )
                            .fill(theme.accent),
                        )
                        .clicked()
                    {
                        let _ = crate::llm::save_profiles(&m.llm_profiles);
                        m.api_test_status = m.strings.tr("Providers saved.", "Provider gespeichert.").to_string();
                    }
                    if ui.button(m.strings.close()).clicked() {
                        close_api = true;
                    }
                });
            });

        if close_api || !open_api {
            m.show_api_dialog = false;
        }
    }
}
