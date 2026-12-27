use eframe::egui::{self, Color32, Margin, RichText, Rounding};
use crate::controller;
use crate::model::CodeCraftModel;
use crate::ui::clipboard_menu::attach_text_edit_context_menu;
use super::{ollama, profiles};

pub(super) struct OllamaTabState<'a> {
    pub(super) installed_models: &'a mut Vec<ollama::InstalledOllamaModel>,
    pub(super) installed_id: egui::Id,
    pub(super) model_filter: &'a mut String,
    pub(super) confirm_delete: &'a mut Option<String>,
}

pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    state: OllamaTabState<'_>,
    is_en: bool,
) {
    let OllamaTabState {
        installed_models,
        installed_id,
        model_filter,
        confirm_delete,
    } = state;
    let theme = crate::ui::theme::current(ui.ctx());
let ollama_installed = ollama::is_binary_installed_cached(ctx, "ollama");

if !ollama_installed {
    ui.label(RichText::new(m.strings.tr("Ollama is not installed on this system yet.", "Ollama ist auf diesem System noch nicht installiert.")).color(theme.text_bright));
    ui.add_space(6.0);
    if ui
        .add(
            egui::Button::new(
                RichText::new(m.strings.tr("⬇ Install Ollama now", "⬇ Ollama jetzt installieren"))
                    .color(crate::ui::theme::contrast_on(theme.accent)),
            )
            .fill(theme.accent),
        )
        .clicked()
    {
        controller::start_terminal_command_async(m, "curl -fsSL https://ollama.com/install.sh | sh");
    }
} else {
    ui.horizontal(|ui| {
        ui.label(RichText::new(m.strings.tr("[OK] Ollama installed", "[OK] Ollama installiert")).strong().color(Color32::from_rgb(80, 200, 120)));
        if ui.button(m.strings.start_server()).clicked() {
            controller::start_terminal_command_async(
                m,
                "nohup ollama serve >/tmp/ollama.log 2>&1 & echo 'Ollama gestartet (Log: /tmp/ollama.log)'",
            );
        }
        if ui.button(m.strings.tr("↻ Reload list", "↻ Liste neu laden")).clicked() {
            let ollama_base = m
                .llm_profiles
                .iter()
                .find(|p| p.kind == crate::llm::LlmProviderKind::Ollama)
                .map(|p| p.base_url.as_str())
                .unwrap_or("http://127.0.0.1:11434");
            *installed_models = ollama::fetch_installed_ollama_models(ollama_base);
            ctx.data_mut(|d| d.insert_temp(installed_id, installed_models.clone()));
            m.api_test_status = format!("✔ {} {}", installed_models.len(), m.strings.tr("installed Ollama models loaded.", "installierte Ollama-Modelle geladen."));
        }
    });
    ui.add_space(6.0);
    ui.label(RichText::new(m.strings.tr("Local Servers & Runtimes (1-Click Install):", "Lokale Server & Runtimes (1-Klick-Installation):")).strong().size(11.5));
    ui.horizontal_wrapped(|ui| {
        for srv in profiles::LOCAL_SERVERS {
            let present = ollama::is_binary_installed_cached(ctx, srv.bin);
            let lbl = if present {
                format!("[OK] {} {}", srv.name, m.strings.tr("installed", "installiert"))
            } else {
                format!("⬇ {} {}", m.strings.tr("Install", "Installieren:"), srv.name)
            };
            if ui.small_button(lbl).on_hover_text(ollama::localize_catalog_hint(srv.hint, is_en)).clicked() {
                ollama::spawn_tracked_install_job(ctx, m, srv.name, srv.install_cmd);
                m.api_test_status = format!("⏳ {}: {}", m.strings.tr("Server install started", "Server-Installation gestartet"), srv.name);
            }
        }
    });

    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Filter:");
        let f_resp = ui.add(
            egui::TextEdit::singleline(model_filter)
                .desired_width(220.0)
                .hint_text(m.strings.tr("e.g. qwen, coder, deepseek...", "z. B. qwen, coder, deepseek...")),
        );
        attach_text_edit_context_menu(&f_resp, model_filter, is_en);
    });

    ui.add_space(6.0);
    ui.label(RichText::new(format!("{} ({}):", m.strings.tr("Installed Models", "Installierte Modelle"), installed_models.len())).strong().size(11.5));
    ui.add_space(3.0);

    let filter_lc = model_filter.trim().to_ascii_lowercase();
    let filtered: Vec<&ollama::InstalledOllamaModel> = installed_models
        .iter()
        .filter(|item| filter_lc.is_empty() || item.name.to_ascii_lowercase().contains(&filter_lc))
        .collect();

    if filtered.is_empty() {
        ui.label(RichText::new(m.strings.tr("No installed models found (start server or click '↻ Reload list').", "Keine installierten Modelle gefunden (Server starten oder '↻ Liste neu laden' klicken).")).size(11.0).color(theme.text_muted));
    } else {
        for item in filtered {
            egui::Frame::none()
                .fill(theme.bg_input)
                .rounding(Rounding::same(4.0))
                .inner_margin(Margin::symmetric(8.0, 4.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let lbl_resp = ui.add(
                            egui::Label::new(
                                RichText::new(&item.name)
                                    .monospace()
                                    .size(11.5)
                                    .color(theme.text_bright),
                            )
                            .sense(egui::Sense::click()),
                        );
                        lbl_resp.context_menu(|ui| {
                            if ui.button(m.strings.tr("Copy tag", "Tag kopieren")).clicked() {
                                ui.ctx().copy_text(item.name.clone());
                                ui.close_menu();
                            }
                            if ui.button(m.strings.tr("Set as Primary", "Als Primär setzen")).clicked() {
                                if let Some(prof) = m.llm_profiles.get_mut(m.active_llm_profile) {
                                    prof.model = item.name.clone();
                                }
                                ui.close_menu();
                            }
                            if ui.button(m.strings.tr("Set as Fallback", "Als Fallback setzen")).clicked() {
                                m.fallback_model = item.name.clone();
                                ui.close_menu();
                            }
                        });
                        if !item.size_label.is_empty() {
                            ui.label(RichText::new(&item.size_label).size(10.5).color(theme.text_muted));
                        }
                        if !item.meta_label.is_empty() {
                            ui.label(RichText::new(&item.meta_label).size(10.0).color(theme.text_muted));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let is_del_armed = confirm_delete.as_deref() == Some(item.name.as_str());
                            if is_del_armed {
                                if ui.small_button(m.strings.tr("Confirm", "Bestätigen")).clicked() {
                                    controller::start_terminal_command_async(
                                        m,
                                        &format!("ollama rm {}", item.name),
                                    );
                                    *confirm_delete = None;
                                }
                            } else if ui.small_button("🗑").on_hover_text(m.strings.tr("Delete model", "Modell löschen")).clicked() {
                                *confirm_delete = Some(item.name.clone());
                            }
                            if ui.small_button("Fallback").clicked() {
                                m.fallback_model = item.name.clone();
                                m.api_test_status = format!("✔ Fallback: {}", item.name);
                            }
                            if ui.small_button(m.strings.tr("Primary", "Primär")).clicked() {
                                if let Some(prof) = m.llm_profiles.get_mut(m.active_llm_profile) {
                                    prof.model = item.name.clone();
                                    m.api_test_status = format!("✔ {}: {}", m.strings.tr("Primary", "Primär"), item.name);
                                }
                            }
                        });
                    });
                });
            ui.add_space(2.0);
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(RichText::new(m.strings.tr("All Popular LLMs & Installed Tags (1-Click Pull):", "Alle bekannten LLMs & installierte Tags (1-Klick-Pull):")).strong().size(11.5));
    let filter_lc_cat = model_filter.trim().to_ascii_lowercase();
    let extra_installed: Vec<&ollama::InstalledOllamaModel> = installed_models
        .iter()
        .filter(|it| {
            let in_catalog = profiles::POPULAR_OLLAMA_CATALOG.iter().any(|(_, entries)| {
                entries.iter().any(|(tag, _)| *tag == it.name)
            });
            let matches = filter_lc_cat.is_empty()
                || it.name.to_ascii_lowercase().contains(&filter_lc_cat);
            !in_catalog && matches
        })
        .collect();
    if !extra_installed.is_empty() {
        ui.add_space(4.0);
        ui.label(RichText::new(m.strings.tr("Installed locally (not in default catalog)", "Lokal installiert (nicht im Standard-Katalog)")).size(10.5).color(Color32::from_rgb(137, 209, 133)));
        ui.horizontal_wrapped(|ui| {
            for it in extra_installed {
                let _ = ui.add_enabled(false, egui::Button::new(format!("[OK] {} ({})", it.name, m.strings.tr("Installed", "Installiert"))).small());
            }
        });
    }
    for (group, entries) in profiles::POPULAR_OLLAMA_CATALOG {
        let visible_entries: Vec<(&str, &str)> = entries
            .iter()
            .copied()
            .filter(|(tag, hint)| {
                filter_lc_cat.is_empty()
                    || tag.to_ascii_lowercase().contains(&filter_lc_cat)
                    || hint.to_ascii_lowercase().contains(&filter_lc_cat) || ollama::localize_catalog_hint(hint, true).to_ascii_lowercase().contains(&filter_lc_cat)
            })
            .collect();
        if visible_entries.is_empty() {
            continue;
        }
        ui.add_space(4.0);
        let group_label = match *group {
            "Coding & Agenten" => m.strings.tr("Coding & Agents", "Coding & Agenten"),
            "Reasoning & Math" => m.strings.tr("Reasoning & Math", "Reasoning & Mathe"),
            "Allround, Chat & Vision" => m.strings.tr("Allround, Chat & Vision", "Allround, Chat & Vision"),
            "Schnell, Leicht & Spezial" => m.strings.tr("Fast, Light & Specialized", "Schnell, Leicht & Spezial"),
            other => other,
        };
        ui.label(RichText::new(group_label).size(10.5).color(theme.text_muted));
        ui.horizontal_wrapped(|ui| {
            for (model_tag, hint) in visible_entries {
                let already = installed_models.iter().any(|i| i.name == model_tag);
                let btn_txt = if already {
                    format!("[OK] {} ({})", model_tag, m.strings.tr("Installed", "Installiert"))
                } else {
                    format!("⬇ {}", model_tag)
                };
                if ui
                    .add_enabled(!already, egui::Button::new(btn_txt).small())
                    .on_hover_text(ollama::localize_catalog_hint(hint, is_en))
                    .clicked()
                {
                    ollama::spawn_tracked_install_job(ctx, m, model_tag, &format!("ollama pull {}", model_tag));
                    m.api_test_status = format!("⏳ {}: ollama pull {}", m.strings.tr("Download started", "Download gestartet"), model_tag);
                }
            }
        });
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(m.strings.custom_model_tag());
        let pull_resp = ui.add(
            egui::TextEdit::singleline(&mut m.pull_model_input)
                .desired_width(210.0)
                .hint_text(m.strings.tr("e.g. mistral:latest", "z. B. mistral:latest")),
        );
        attach_text_edit_context_menu(&pull_resp, &mut m.pull_model_input, is_en);
        if ui.button(m.strings.pull()).clicked() {
            let tag = m.pull_model_input.trim().to_string();
            if !tag.is_empty() {
                ollama::spawn_tracked_install_job(ctx, m, &tag, &format!("ollama pull {}", tag));
                m.pull_model_input.clear();
            }
        }
    });
}
}
