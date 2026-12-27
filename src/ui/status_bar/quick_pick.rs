use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::completions::ALL_LANGUAGES;
use crate::model::{BottomTab, CodeCraftModel, StatusQuickPickMode};

use super::widgets::*;

pub(super) fn render_quick_pick_overlay(ctx: &egui::Context, m: &mut CodeCraftModel) {
    let Some(mode) = m.quick_pick_mode.clone() else {
        return;
    };

    // Escape schließt die obere Quick-Pick-Leiste
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        m.quick_pick_mode = None;
        m.quick_pick_query.clear();
        return;
    }

    let (title, hint) = match mode {
        StatusQuickPickMode::RemoteWindow => (
            m.strings.tr("Open a Remote Window", "Remotefenster öffnen"),
            m.strings.tr("Select an option to open a Remote Window", "Wählen Sie eine Option zum Öffnen eines Remotefensters aus."),
        ),
        StatusQuickPickMode::Launchpad => (
            "CodeCraft Launchpad",
            m.strings.tr("Select module or action...", "Modul oder Aktion auswählen..."),
        ),
        StatusQuickPickMode::GoToLine => (
            m.strings.tr("Go to Line/Column", "Gehe zu Zeile/Spalte"),
            m.strings.tr("Type :line or :line:col and press Enter", "Zeile (:13) oder Zeile:Spalte (:13:25) eingeben und Enter drücken"),
        ),
        StatusQuickPickMode::Indentation => (
            m.strings.tr("Select Action (Indentation)", "Aktion auswählen (Einzug)"),
            m.strings.tr("Filter indentation options...", "Einzugsoptionen filtern..."),
        ),
        StatusQuickPickMode::Encoding => (
            m.strings.tr("Select File Encoding", "Dateikodierung auswählen"),
            m.strings.tr("Filter encoding...", "Kodierung filtern..."),
        ),
        StatusQuickPickMode::EndOfLine => (
            m.strings.tr("Select End of Line Sequence", "Zeilenendesequenz auswählen"),
            m.strings.tr("LF or CRLF...", "LF oder CRLF..."),
        ),
        StatusQuickPickMode::LanguageMode => (
            m.strings.tr("Select Language Mode", "Sprachmodus auswählen"),
            m.strings.tr("Type language (Python, C++, Rust, ...)...", "Sprache eingeben (Python, C++, Rust, ...)..."),
        ),
        StatusQuickPickMode::AiQuickMenu => (
            "CodeCraft AI",
            m.strings.tr("Select AI action...", "KI-Aktion auswählen..."),
        ),
    };

    // Einträge für den aktuellen Modus aufbauen: (Id, Label, Detail/Shortcut)
    let raw_items: Vec<(String, String, String)> = match mode {
        StatusQuickPickMode::RemoteWindow => vec![
            ("tunnel".into(), "Tunnel".into(), "Remote CLI".into()),
            ("ssh".into(), "SSH".into(), "ssh user@host im Terminal".into()),
            ("devcontainer".into(), "Dev Container".into(), "Container-Workspace".into()),
            ("codespace".into(), "GitHub Codespace".into(), "Cloud-Umgebung".into()),
            ("remoterepo".into(), "Remote Repository".into(), "Git-Repo klonen".into()),
        ],
        StatusQuickPickMode::Launchpad => vec![
            ("gitlens".into(), m.strings.t("status.qp.gitlens_title").into(), "Branch, Commits & Diff".into()),
            ("ai_agents".into(), "CodeCraft KI-Agenten".into(), "Chat & Code-Assistent".into()),
            ("terminal".into(), m.strings.t("status.qp.terminal_title").into(), m.strings.t("status.qp.terminal_desc").into()),
            ("problems".into(), m.strings.t("status.qp.problems_title").into(), m.strings.t("status.qp.problems_desc").into()),
            ("settings".into(), m.strings.t("status.qp.settings_title").into(), m.strings.t("status.qp.settings_desc").into()),
        ],
        StatusQuickPickMode::GoToLine => {
            let clean = m.quick_pick_query.trim().trim_start_matches(':');
            let parts: Vec<&str> = clean.split(':').collect();
            let line_opt = parts.first().and_then(|s| s.parse::<usize>().ok());
            let col_opt = parts.get(1).and_then(|s| s.parse::<usize>().ok());
            let preview = match (line_opt, col_opt) {
                (Some(l), Some(c)) => format!("Springe zu Zeile {}, Spalte {}", l, c),
                (Some(l), None) => format!("Springe zu Zeile {}", l),
                _ => "Beispiel: :13 oder :13:25".to_string(),
            };
            vec![("goto".into(), preview, "Enter".into())]
        }
        StatusQuickPickMode::Indentation => vec![
            ("sp2".into(), "Einzug mithilfe von Leerzeichen (2)".into(), "Spaces: 2".into()),
            ("sp4".into(), "Einzug mithilfe von Leerzeichen (4)".into(), "Spaces: 4".into()),
            ("sp8".into(), "Einzug mithilfe von Leerzeichen (8)".into(), "Spaces: 8".into()),
            ("tb2".into(), "Einzug mithilfe von Tabstopps (2)".into(), "Tabs: 2".into()),
            ("tb4".into(), "Einzug mithilfe von Tabstopps (4)".into(), "Tabs: 4".into()),
            ("detect".into(), "Einzug aus Inhalt erkennen".into(), "Automatisch".into()),
        ],
        StatusQuickPickMode::Encoding => ALL_ENCODINGS
            .iter()
            .map(|(name, desc)| ((*name).to_string(), (*name).to_string(), (*desc).to_string()))
            .collect(),
        StatusQuickPickMode::EndOfLine => vec![
            ("lf".into(), "LF".into(), "Unix / Linux / macOS (\\n)".into()),
            ("crlf".into(), "CRLF".into(), "Windows (\\r\\n)".into()),
        ],
        StatusQuickPickMode::LanguageMode => ALL_LANGUAGES
            .iter()
            .map(|(name, ext)| ((*name).to_string(), (*name).to_string(), format!(".{}", ext)))
            .collect(),
        StatusQuickPickMode::AiQuickMenu => vec![
            ("settings".into(), m.strings.tr("Open settings", "Einstellungen öffnen").into(), "".into()),
            ("chat".into(), m.strings.tr("Open chat", "KI-Chat umschalten").into(), "Ctrl + L".into()),
            (
                "autocomplete".into(),
                if m.status_autocomplete {
                    m.strings.tr("Disable autocomplete", "Autocomplete deaktivieren").into()
                } else {
                    m.strings.tr("Enable autocomplete", "Autocomplete aktivieren").into()
                },
                "Ctrl + K, A".into(),
            ),
            ("terminal".into(), m.strings.tr("Toggle Terminal", "Terminal umschalten").into(), "Ctrl + `".into()),
        ],
    };

    let q_lower = m.quick_pick_query.trim().to_ascii_lowercase();
    let filtered: Vec<(String, String, String)> = if matches!(mode, StatusQuickPickMode::GoToLine) || q_lower.is_empty() {
        raw_items
    } else {
        raw_items
            .into_iter()
            .filter(|(_, lbl, det)| {
                lbl.to_ascii_lowercase().contains(&q_lower) || det.to_ascii_lowercase().contains(&q_lower)
            })
            .collect()
    };

    if !filtered.is_empty() && m.quick_pick_selected >= filtered.len() {
        m.quick_pick_selected = filtered.len() - 1;
    }

    let mut chosen_id: Option<String> = None;
    let mut close_now = false;

    egui::Area::new(egui::Id::new("ide_status_quick_pick"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 34.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(crate::ui::theme::current(ctx).bg_chrome)
                .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(Margin::same(8.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 6.0),
                    blur: 18.0,
                    spread: 2.0,
                    color: Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_width(540.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).size(11.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                close_now = true;
                            }
                        });
                    });
                    ui.add_space(4.0);

                    let input_id = ui.make_persistent_id("ide_qp_input");
                    let edit_resp = ui.add(
                        egui::TextEdit::singleline(&mut m.quick_pick_query)
                            .id(input_id)
                            .desired_width(524.0)
                            .hint_text(hint),
                    );
                    edit_resp.request_focus();

                    // Pfeiltasten & Enter
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) && !filtered.is_empty() {
                        m.quick_pick_selected = (m.quick_pick_selected + 1) % filtered.len();
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) && !filtered.is_empty() {
                        m.quick_pick_selected = if m.quick_pick_selected == 0 {
                            filtered.len() - 1
                        } else {
                            m.quick_pick_selected - 1
                        };
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        if let Some((id, _, _)) = filtered.get(m.quick_pick_selected) {
                            chosen_id = Some(id.clone());
                        }
                    }

                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .max_height(280.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            for (idx, (id, label, detail)) in filtered.iter().enumerate() {
                                let selected = idx == m.quick_pick_selected;
                                let (rect, resp) = ui.allocate_exact_size(egui::vec2(520.0, 26.0), egui::Sense::click());
                                if ui.is_rect_visible(rect) {
                                    if selected {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).accent);
                                    } else if resp.hovered() {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), crate::ui::theme::current(ui.ctx()).hover_bg);
                                    }
                                    let pal = crate::ui::theme::current(ui.ctx());
                                    let fg = if selected { crate::ui::theme::contrast_on(pal.accent) } else { pal.text_bright };
                                    ui.painter().text(
                                        egui::pos2(rect.left() + 10.0, rect.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        label,
                                        egui::FontId::proportional(12.5),
                                        fg,
                                    );
                                    if !detail.is_empty() {
                                        ui.painter().text(
                                            egui::pos2(rect.right() - 10.0, rect.center().y),
                                            egui::Align2::RIGHT_CENTER,
                                            detail,
                                            egui::FontId::proportional(11.0),
                                            if selected { crate::ui::theme::contrast_on(pal.accent) } else { pal.text_muted },
                                        );
                                    }
                                }
                                if resp.hovered() {
                                    m.quick_pick_selected = idx;
                                }
                                if resp.clicked() {
                                    chosen_id = Some(id.clone());
                                }
                            }
                        });
                });
        });

    if let Some(id) = chosen_id {
        match mode {
            StatusQuickPickMode::RemoteWindow => {
                m.show_bottom_panel = true;
                m.bottom_tab = BottomTab::Terminal;
                match id.as_str() {
                    "ssh" => {
                        m.active_pty_mut().send_bytes(b"ssh ");
                        m.status_message = "Remote SSH im Terminal vorbereitet (ssh user@host).".to_string();
                    }
                    "remoterepo" => {
                        m.active_pty_mut().send_bytes(b"git clone ");
                        m.status_message = "Remote Repository: git clone im Terminal bereit.".to_string();
                    }
                    other => {
                        m.status_message = format!("{} {}", m.strings.t("status.qp.remote_selected"), other);
                    }
                }
            }
            StatusQuickPickMode::Launchpad => match id.as_str() {
                "gitlens" => {
                    m.show_bottom_panel = true;
                    m.bottom_tab = BottomTab::Terminal;
                    m.active_pty_mut().send_line("git status -sb && git log -n 5 --oneline");
                    m.status_message = m.strings.t("status.qp.launchpad_gitlens").to_string();
                }
                "ai_agents" => {
                    m.show_right_chat = true;
                    m.status_message = m.strings.t("status.qp.launchpad_agents").to_string();
                }
                "terminal" => {
                    m.show_bottom_panel = true;
                    m.bottom_tab = BottomTab::Terminal;
                }
                "problems" => {
                    m.show_bottom_panel = true;
                    m.bottom_tab = BottomTab::Problems;
                }
                "settings" => {
                    m.show_settings = true;
                }
                _ => {}
            },
            StatusQuickPickMode::GoToLine => {
                let (line_opt, col) = {
                    let clean = m.quick_pick_query.trim().trim_start_matches(':');
                    let parts: Vec<&str> = clean.split(':').collect();
                    let l = parts.first().and_then(|s| s.parse::<usize>().ok());
                    let c = parts.get(1).and_then(|s| s.parse::<usize>().ok()).unwrap_or(1);
                    (l, c)
                };
                if let Some(line) = line_opt {
                    let target = line.max(1);
                    crate::controller::jump_to_line_1based(m, ctx, target);
                    m.status_message = format!("Gesprungen zu Zeile {}, Spalte {}", target, col);
                }
            }
            StatusQuickPickMode::Indentation => match id.as_str() {
                "sp2" => {
                    m.status_use_tabs = false;
                    m.status_indent_spaces = 2;
                }
                "sp4" => {
                    m.status_use_tabs = false;
                    m.status_indent_spaces = 4;
                }
                "sp8" => {
                    m.status_use_tabs = false;
                    m.status_indent_spaces = 8;
                }
                "tb2" => {
                    m.status_use_tabs = true;
                    m.status_indent_spaces = 2;
                }
                "tb4" => {
                    m.status_use_tabs = true;
                    m.status_indent_spaces = 4;
                }
                "detect" => detect_indent_from_active_tab(m),
                _ => {}
            },
            StatusQuickPickMode::Encoding => {
                m.status_encoding = id.clone();
                m.status_message = format!("Kodierung gesetzt auf {}", id);
            }
            StatusQuickPickMode::EndOfLine => {
                m.status_crlf = id == "crlf";
                let eol = if m.status_crlf { "CRLF" } else { "LF" };
                m.status_message = format!("Zeilenendesequenz gesetzt auf {}", eol);
            }
            StatusQuickPickMode::LanguageMode => {
                if id == "Automatisch erkennen" {
                    m.status_language_override = None;
                    m.status_message = "Sprachmodus: Automatisch erkennen".to_string();
                } else {
                    m.status_language_override = Some(id.clone());
                    m.status_message = format!("Sprachmodus gesetzt auf {}", id);
                }
            }
            StatusQuickPickMode::AiQuickMenu => match id.as_str() {
                "settings" => {
                    m.show_settings = true;
                    m.settings_search = "agent".to_string();
                }
                "chat" => {
                    m.show_right_chat = !m.show_right_chat;
                }
                "autocomplete" => {
                    m.status_autocomplete = !m.status_autocomplete;
                    m.status_message = if m.status_autocomplete {
                        "KI-Autocomplete aktiviert.".to_string()
                    } else {
                        "KI-Autocomplete deaktiviert.".to_string()
                    };
                }
                "terminal" => {
                    m.show_bottom_panel = !m.show_bottom_panel;
                    m.bottom_tab = BottomTab::Terminal;
                }
                _ => {}
            },
        }
        close_now = true;
    }

    if close_now {
        m.quick_pick_mode = None;
        m.quick_pick_query.clear();
        m.quick_pick_selected = 0;
    }
}

