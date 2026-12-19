use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::commands::Command;
use crate::controller;
use crate::model::CodeCraftModel;

const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.show_goto_line {
        let mut close = false;
        egui::Window::new("Gehe zu Zeile...")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, [0.0, 90.0])
            .show(ctx, |ui| {
                ui.label(m.strings.enter_line_number());
                let r = ui.text_edit_singleline(&mut m.goto_line_input);
                if (r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) || ui.button(m.strings.jump()).clicked() {
                    if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                        m.status_message = format!("Gesprungen zu Zeile {}", line_no);
                    }
                    close = true;
                }
                if ui.button(m.strings.cancel()).clicked() {
                    close = true;
                }
            });
        if close {
            m.show_goto_line = false;
        }
    }





    if m.show_api_dialog {
        let mut close_api = false;
        let mut remove_idx: Option<usize> = None;

        if m.selected_api_idx >= m.llm_profiles.len() {
            m.selected_api_idx = 0;
        }

        egui::Window::new("KI-Anbieter & Modelle")
            .collapsible(false)
            .resizable(true)
            .default_width(540.0)
            .show(ctx, |ui| {
                // Klare 3-Tab-Navigation
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut m.api_dialog_tab, 0, "  Meine Provider  ");
                    ui.selectable_value(&mut m.api_dialog_tab, 1, m.strings.tr("  + Add (Presets)  ", "  + Hinzufügen (Presets)  "));
                    ui.selectable_value(&mut m.api_dialog_tab, 2, "  Lokale KI (Ollama)  ");
                });
                ui.separator();

                match m.api_dialog_tab {
                    0 => {
                        // Kompakte Provider-Liste oben
                        ui.label(RichText::new(m.strings.tr("Select a profile to edit:", "Wähle ein Profil zum Bearbeiten:")).size(11.0).color(TEXT_MUTED));
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            for (idx, p) in m.llm_profiles.iter().enumerate() {
                                let ready = p.is_ready();
                                let dot = if ready { "●" } else { "○" };
                                let label = format!("{} {} [{}]", dot, p.name, p.kind_badge());
                                let is_sel = m.selected_api_idx == idx;
                                let btn = egui::Button::new(
                                    RichText::new(label)
                                        .size(11.5)
                                        .color(if is_sel {
                                            Color32::WHITE
                                        } else if ready {
                                            Color32::from_rgb(137, 209, 133)
                                        } else {
                                            TEXT_MUTED
                                        }),
                                )
                                .fill(if is_sel { ACCENT_BLUE } else { Color32::from_rgb(40, 42, 48) });
                                if ui.add(btn).clicked() {
                                    m.selected_api_idx = idx;
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(4.0);

                        // Nur das ausgewählte Profil im Formular anzeigen
                        let profiles_len = m.llm_profiles.len();
                        if let Some(p) = m.llm_profiles.get_mut(m.selected_api_idx) {
                            let is_sel_idx = m.selected_api_idx;
                            egui::Frame::none()
                                .fill(Color32::from_rgb(34, 36, 42))
                                .rounding(Rounding::same(6.0))
                                .inner_margin(Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let status_txt = if p.is_ready() {
                                            RichText::new("● Einsatzbereit").size(11.0).color(Color32::from_rgb(80, 200, 120))
                                        } else {
                                            RichText::new("○ API-Key fehlt").size(11.0).color(Color32::from_rgb(230, 170, 80))
                                        };
                                        ui.label(RichText::new(&p.name).strong().size(13.0).color(TEXT_BRIGHT));
                                        ui.add_space(8.0);
                                        ui.label(status_txt);
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if profiles_len > 1 && ui.small_button("🗑 Entfernen").clicked() {
                                                remove_idx = Some(is_sel_idx);
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                    egui::Grid::new("selected_api_grid")
                                        .num_columns(2)
                                        .spacing([12.0, 6.0])
                                        .show(ui, |ui| {
                                            ui.label(m.strings.name_label());
                                            ui.text_edit_singleline(&mut p.name);
                                            ui.end_row();

                                            ui.label(m.strings.type_label());
                                            egui::ComboBox::from_id_salt("selected_api_kind")
                                                .selected_text(p.kind_badge())
                                                .show_ui(ui, |ui| {
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Ollama, "Ollama");
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::OpenAiCompat, "OpenAI-API");
                                                    ui.selectable_value(&mut p.kind, crate::llm::LlmProviderKind::Anthropic, "Anthropic");
                                                });
                                            ui.end_row();

                                            ui.label(m.strings.base_url_label());
                                            ui.text_edit_singleline(&mut p.base_url);
                                            ui.end_row();

                                            ui.label(m.strings.model_label());
                                            ui.text_edit_singleline(&mut p.model);
                                            ui.end_row();

                                            ui.label(m.strings.env_var_label());
                                            ui.text_edit_singleline(&mut p.api_key_env);
                                            ui.end_row();

                                            ui.label(m.strings.api_key_label());
                                            ui.add(egui::TextEdit::singleline(&mut p.api_key).password(true).hint_text("optional, falls ENV-Var gesetzt"));
                                            ui.end_row();
                                        });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui.button(m.strings.test_connection()).clicked() {
                                            match crate::llm::test_profile_connection(p) {
                                                Ok(msg) => m.api_test_status = format!("✔ {}: {}", p.name, msg),
                                                Err(err) => m.api_test_status = format!("✖ {}: {}", p.name, err),
                                            }
                                        }
                                        if ui.button(m.strings.set_active_in_chat()).clicked() {
                                            m.active_llm_profile = is_sel_idx;
                                            m.api_test_status = format!("✔ '{}' ist jetzt im Chat aktiv.", p.name);
                                        }
                                    });
                                });
                        }
                    }

                    1 => {
                        ui.label(RichText::new(m.strings.tr("Click a provider to add it to your list:", "Klicke auf einen Anbieter, um ihn zu deiner Liste hinzuzufügen:")).size(11.5).color(TEXT_BRIGHT));
                        ui.add_space(8.0);
                        for preset in crate::llm::preset_profiles() {
                            egui::Frame::none()
                                .fill(Color32::from_rgb(34, 36, 42))
                                .rounding(Rounding::same(5.0))
                                .inner_margin(Margin::symmetric(10.0, 6.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(RichText::new(&preset.name).strong().color(TEXT_BRIGHT));
                                            ui.label(RichText::new(format!("{} · {}", preset.kind_badge(), preset.model)).size(10.5).color(TEXT_MUTED));
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if ui
                                                .add(egui::Button::new(RichText::new(m.strings.tr("+ Add", "+ Hinzufügen")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                                .clicked()
                                            {
                                                m.llm_profiles.push(preset);
                                                m.selected_api_idx = m.llm_profiles.len() - 1;
                                                m.api_dialog_tab = 0;
                                                m.api_test_status = m.strings.tr("Preset added — enter your API key here & click Save.", "Preset hinzugefügt — trage hier deinen API-Key ein & klicke auf Speichern.").into();
                                            }
                                        });
                                    });
                                });
                            ui.add_space(4.0);
                        }
                        ui.add_space(4.0);
                        if ui.button(m.strings.add_openai_profile()).clicked() {
                            m.llm_profiles.push(crate::llm::LlmProviderProfile {
                                name: "Neuer Provider".into(),
                                kind: crate::llm::LlmProviderKind::OpenAiCompat,
                                base_url: "http://127.0.0.1:1234/v1".into(),
                                model: "local-model".into(),
                                api_key_env: String::new(),
                                api_key: String::new(),
                            });
                            m.selected_api_idx = m.llm_profiles.len() - 1;
                            m.api_dialog_tab = 0;
                        }
                    }

                    _ => {
                        let ollama_installed = std::process::Command::new("which")
                            .arg("ollama")
                            .output()
                            .map(|o| o.status.success())
                            .unwrap_or(false);

                        if !ollama_installed {
                            ui.label(RichText::new("Ollama ist auf diesem System noch nicht installiert.").color(TEXT_BRIGHT));
                            ui.add_space(6.0);
                            if ui
                                .add(egui::Button::new(RichText::new("⬇ Ollama jetzt installieren").color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                .clicked()
                            {
                                controller::start_terminal_command_async(m, "curl -fsSL https://ollama.com/install.sh | sh");
                            }
                        } else {
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("● Ollama ist installiert").strong().color(Color32::from_rgb(80, 200, 120)));
                                if ui.button(m.strings.start_server()).clicked() {
                                    controller::start_terminal_command_async(
                                        m,
                                        "nohup ollama serve >/tmp/ollama.log 2>&1 & echo 'Ollama gestartet (Log: /tmp/ollama.log)'",
                                    );
                                }
                            });
                            ui.add_space(8.0);
                            ui.label(RichText::new("Schnell-Download beliebter Modelle:").size(11.5).color(TEXT_BRIGHT));
                            ui.horizontal_wrapped(|ui| {
                                for model in ["qwen2.5-coder:7b", "gemma2:9b", "llama3", "deepseek-r1:14b"] {
                                    if ui.button(format!("⬇ {}", model)).clicked() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", model));
                                    }
                                }
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(m.strings.custom_model_tag());
                                ui.add(
                                    egui::TextEdit::singleline(&mut m.pull_model_input)
                                        .desired_width(210.0)
                                        .hint_text("z. B. mistral:latest"),
                                );
                                if ui.button(m.strings.pull()).clicked() {
                                    let tag = m.pull_model_input.trim().to_string();
                                    if !tag.is_empty() {
                                        controller::start_terminal_command_async(m, &format!("ollama pull {}", tag));
                                        m.pull_model_input.clear();
                                    }
                                }
                            });
                        }
                    }
                }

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
                    ui.label(RichText::new(&m.api_test_status).size(11.0).color(ACCENT_BLUE));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(m.strings.tr("Save", "Speichern")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                        .clicked()
                    {
                        match crate::llm::save_profiles(&m.llm_profiles) {
                            Ok(()) => m.api_test_status = "✔ Gespeichert in ~/.config/codecraft/providers.json".into(),
                            Err(e) => m.api_test_status = format!("✖ Speicherfehler: {}", e),
                        }
                    }
                    if ui.button(m.strings.close()).clicked() {
                        close_api = true;
                    }
                });
            });

        if close_api {
            m.show_api_dialog = false;
        }
    }

    if m.show_port_dialog {
        let mut close_port = false;
        let mut add_port = false;
        egui::Window::new("Port weiterleiten")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                egui::Grid::new("add_port_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(m.strings.port_hint());
                    ui.text_edit_singleline(&mut m.new_port_input);
                    ui.end_row();

                    ui.label(m.strings.name_optional_label());
                    ui.text_edit_singleline(&mut m.new_port_label);
                    ui.end_row();
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(egui::Button::new(RichText::new(m.strings.tr("Add", "Hinzufügen")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                        .clicked()
                    {
                        add_port = true;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_port = true;
                    }
                });
            });
        if add_port {
            if let Ok(port_num) = m.new_port_input.trim().parse::<u16>() {
                let label = if m.new_port_label.trim().is_empty() {
                    format!("Dienst {}", port_num)
                } else {
                    m.new_port_label.trim().to_string()
                };
                let addr = format!("127.0.0.1:{}", port_num);
                let active = std::net::TcpStream::connect_timeout(
                    &addr.parse().unwrap(),
                    std::time::Duration::from_millis(120),
                )
                .is_ok();
                m.forwarded_ports.push(crate::model::ForwardedPort {
                    port: port_num,
                    label,
                    active,
                });
                m.new_port_input.clear();
                m.new_port_label.clear();
                close_port = true;
            }
        }
        if close_port {
            m.show_port_dialog = false;
        }
    }

    if m.show_docs_menu {
        let mut close_docs = false;
        let mut open_name: Option<&str> = None;
        egui::Window::new("CodeCraft Dokumentation")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(RichText::new(m.strings.tr("Open directly as a tab in the editor:", "Direkt als Tab im Editor öffnen:")).size(11.0).color(TEXT_MUTED));
                ui.add_space(4.0);
                for (file, desc) in [
                    ("README.md", m.strings.tr("Project overview & quickstart", "Projekt-Übersicht & Schnellstart")),
                    ("ARCHITECTURE.md", "Aufbau der src/-Module"),
                    ("EXTENSIONS.md", "Open VSX, .vsix & lokale Plugins"),
                    ("AGENTS.md", "Agenten-Loop & Tool-Schema"),
                ] {
                    ui.horizontal(|ui| {
                        if ui.button(file).clicked() {
                            open_name = Some(file);
                            close_docs = true;
                        }
                        ui.label(RichText::new(desc).size(10.5).color(TEXT_MUTED));
                    });
                }
                ui.add_space(6.0);
                if ui.button(m.strings.close()).clicked() {
                    close_docs = true;
                }
            });
        if let Some(f) = open_name {
            controller::open_doc_file(m, f);
        }
        if close_docs {
            m.show_docs_menu = false;
        }
    }

    if m.show_new_ext_dialog {
        let mut close_dialog = false;
        let mut create_now = false;
        egui::Window::new("Neue CodeCraft-Erweiterung")
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(m.strings.tr("Creates a local plugin scaffold in ~/.codecraft/extensions/<id>/ (incl. package.json & README.md):", "Legt ein lokales Plugin-Grundgerüst in ~/.codecraft/extensions/<id>/ an (inkl. package.json & README.md):"))
                        .size(11.0)
                        .color(TEXT_MUTED),
                );
                ui.label(
                    RichText::new("• snippet → snippets.json   • theme → theme.json   • mcp → Agenten-/Tool-Basis")
                        .size(10.5)
                        .color(ACCENT_BLUE),
                );
                ui.add_space(6.0);
                egui::Grid::new("new_ext_grid").num_columns(2).spacing([8.0, 6.0]).show(ui, |ui| {
                    ui.label(m.strings.name_label());
                    ui.text_edit_singleline(&mut m.new_ext_name);
                    ui.end_row();

                    ui.label(m.strings.id_folder_label());
                    ui.text_edit_singleline(&mut m.new_ext_id);
                    ui.end_row();

                    ui.label(m.strings.type_label());
                    ui.horizontal(|ui| {
                        for k in ["snippet", "theme", "mcp"] {
                            ui.selectable_value(&mut m.new_ext_kind, k.to_string(), k);
                        }
                    });
                    ui.end_row();

                    ui.label(m.strings.description_label());
                    ui.text_edit_singleline(&mut m.new_ext_desc);
                    ui.end_row();
                });

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(m.strings.create()).clicked() {
                        create_now = true;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_dialog = true;
                    }
                });
            });

        if create_now {
            let id = m.new_ext_id.trim().to_string();
            let name = m.new_ext_name.trim().to_string();
            let kind = m.new_ext_kind.clone();
            let desc = m.new_ext_desc.trim().to_string();
            if !id.is_empty() && !name.is_empty() {
                if controller::create_extension_scaffold(m, &id, &name, &kind, &desc).is_ok() {
                    m.ext_search_query = "@installed".to_string();
                    close_dialog = true;
                }
            }
        }
        if close_dialog {
            m.show_new_ext_dialog = false;
        }
    }

    if let Some(ext_name) = m.active_ext_detail.clone() {
        let mut close_ext = false;
        egui::Window::new(format!("Erweiterung: {}", ext_name))
            .collapsible(false)
            .resizable(true)
            .default_width(420.0)
            .show(ctx, |ui| {
                if let Some(ext) = m.extensions.iter_mut().find(|e| e.name == ext_name) {
                    ui.label(RichText::new(&ext.name).size(18.0).strong().color(Color32::WHITE));
                    ui.add(egui::Label::new(RichText::new(&ext.description).color(TEXT_BRIGHT)).wrap());
                    ui.add_space(10.0);
                    let btn_label = if ext.installed { "Deinstallieren" } else { "Installieren (.vsix)" };
                    if ui.add(egui::Button::new(RichText::new(btn_label).color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        ext.installed = !ext.installed;
                        m.status_message = if ext.installed {
                            format!("Erweiterung '{}' aktiviert.", ext.name)
                        } else {
                            format!("Erweiterung '{}' entfernt.", ext.name)
                        };
                    }
                }
                ui.add_space(8.0);
                if ui.button(m.strings.close()).clicked() {
                    close_ext = true;
                }
            });
        if close_ext {
            m.active_ext_detail = None;
        }
    }

    if m.git.show_clone_dialog {
        let mut close_clone = false;
        egui::Window::new(m.strings.tr("Clone Repository", "Repository klonen"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .show(ctx, |ui| {
                ui.label(m.strings.git_url_label());
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_url).hint_text("https://github.com/user/repo.git"));
                ui.add_space(6.0);
                ui.label(m.strings.target_folder_label());
                ui.add_sized([340.0, 22.0], egui::TextEdit::singleline(&mut m.git.clone_target).hint_text("/home/rene/projekte/mein-repo"));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.add(egui::Button::new(RichText::new("Klonen").color(Color32::WHITE)).fill(BG_BUTTON_BLUE)).clicked() {
                        let url = m.git.clone_url.clone();
                        let target = m.git.clone_target.clone();
                        match m.git.clone_repo(&url, &target) {
                            Ok(path) => {
                                m.status_message = format!("Geklont: {}", path.display());
                                close_clone = true;
                            }
                            Err(e) => {
                                m.git.last_output = e;
                            }
                        }
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        close_clone = true;
                    }
                });
            });
        if close_clone {
            m.git.show_clone_dialog = false;
        }
    }

    // Befehlspalette (Strg+Umschalt+P)
    if m.show_palette {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            m.show_palette = false;
        }
        let mut chosen_cmd: Option<Command> = None;
        egui::Window::new("Befehlspalette")
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 52.0))
            .fixed_size(egui::vec2(480.0, 300.0))
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(37, 37, 38))
                    .rounding(Rounding::same(6.0))
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .inner_margin(Margin::same(10.0)),
            )
            .show(ctx, |ui| {
                let edit = ui.add_sized(
                    [ui.available_width(), 26.0],
                    egui::TextEdit::singleline(&mut m.palette_query)
                        .hint_text(m.strings.tr("Type a command… (Esc to close)", "Befehl eingeben… (Esc zum Schließen)")),
                );
                edit.request_focus();

                let q = m.palette_query.trim().to_lowercase();
                let entries: Vec<_> = Command::palette_entries()
                    .into_iter()
                    .filter(|(label, _, _)| q.is_empty() || label.to_lowercase().contains(&q))
                    .collect();

                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some((_, _, cmd)) = entries.first() {
                        chosen_cmd = Some(cmd.clone());
                    }
                }

                ui.add_space(6.0);
                ui.separator();
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    if entries.is_empty() {
                        ui.label(RichText::new("Keine passenden Befehle gefunden.").color(TEXT_MUTED).size(12.0));
                    }
                    for (label, shortcut, cmd) in entries {
                        let resp = ui
                            .horizontal(|ui| {
                                ui.label(RichText::new(label).color(TEXT_BRIGHT).size(12.5));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.monospace(RichText::new(shortcut).color(TEXT_MUTED).size(11.0));
                                });
                            })
                            .response
                            .interact(egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        if resp.clicked() {
                            chosen_cmd = Some(cmd);
                        }
                    }
                });
            });

        if let Some(cmd) = chosen_cmd {
            m.show_palette = false;
            m.palette_query.clear();
            controller::execute_command(m, cmd, ctx);
        }
    }

    if m.show_about {
        let mut open = m.show_about;
        egui::Window::new(m.strings.tr("About CodeCraft", "Über CodeCraft"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("CodeCraft IDE").size(18.0).strong().color(ACCENT_BLUE));
                ui.label(RichText::new("Version 0.1.0 · Native Rust / egui").size(12.0).color(TEXT_MUTED));
                ui.label(RichText::new("Autor: MrSyreal · ArtCraft Suite").size(12.0).color(TEXT_BRIGHT));
                ui.hyperlink_to("GitHub: github.com/MrSyreal/codecraft", "https://github.com/MrSyreal/codecraft");
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(6.0);
                let ws_str = m
                    .workspace_root
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| m.strings.tr("No folder opened", "Kein Ordner geöffnet").into());
                ui.label(RichText::new(format!("Workspace: {}", ws_str)).size(12.0).color(TEXT_BRIGHT));
                ui.label(RichText::new(format!("LSP-Server: {}", m.lsp.language)).size(12.0).color(TEXT_BRIGHT));
                ui.label(RichText::new(format!("LLM-Endpunkt: {}", m.active_endpoint_info)).size(12.0).color(TEXT_BRIGHT));
                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(m.strings.close()).clicked() {
                        m.show_about = false;
                    }
                });
            });
        if !open {
            m.show_about = false;
        }
    }


    if let Some(close_i) = m.pending_close_tab {
        let mut keep_open = true;
        let tab_title = m.tabs.get(close_i)
            .and_then(|t| t.path.as_ref())
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unbenannt".into());
        egui::Window::new(m.strings.tr("Unsaved Changes", "Ungespeicherte Änderungen"))
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new(format!("'{}' {}.", tab_title, m.strings.tr("has unsaved changes", "hat ungespeicherte Änderungen"))).size(13.0).color(TEXT_BRIGHT));
                ui.label(RichText::new(m.strings.tr("Do you want to save the file before closing?", "Möchtest du die Datei vor dem Schließen speichern?")).size(12.0).color(TEXT_MUTED));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button(m.strings.save_and_close()).clicked() {
                        if let Some(tab) = m.tabs.get(close_i) {
                            if let Some(p) = tab.path.as_deref() {
                                let _ = std::fs::write(p, &tab.content);
                                m.status_message = format!("Gespeichert: {}", tab_title);
                            }
                        }
                        if close_i < m.tabs.len() {
                            m.tabs.remove(close_i);
                        }
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                        m.pending_close_tab = None;
                    }
                    if ui.button(m.strings.discard()).clicked() {
                        if close_i < m.tabs.len() {
                            m.tabs.remove(close_i);
                        }
                        if m.active_tab >= m.tabs.len() && !m.tabs.is_empty() {
                            m.active_tab = m.tabs.len() - 1;
                        }
                        m.pending_close_tab = None;
                    }
                    if ui.button(m.strings.cancel()).clicked() {
                        m.pending_close_tab = None;
                    }
                });
            });
        if !keep_open {
            m.pending_close_tab = None;
        }
    }

    if m.show_goto_line {
        let mut open = m.show_goto_line;
        egui::Window::new("Gehe zu Zeile (Strg+G)")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 90.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut m.goto_line_input)
                            .hint_text("Zeilennummer...")
                            .desired_width(140.0),
                    );
                    resp.request_focus();
                    let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button(m.strings.jump()).clicked() || enter {
                        if let Ok(line_no) = m.goto_line_input.trim().parse::<usize>() {
                            let target = line_no.max(1);
                            m.status_message = format!("Sprung zu Zeile {}", target);
                        }
                        m.show_goto_line = false;
                    }
                });
            });
        if !open {
            m.show_goto_line = false;
        }
    }


}
