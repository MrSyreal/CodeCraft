use eframe::egui::{self, Color32, Margin, RichText, Stroke};
use crate::completions::ALL_LANGUAGES;
use crate::model::{BottomTab, CodeCraftModel, StatusQuickPickMode};

const BG_STATUS: Color32 = Color32::from_rgb(24, 24, 24);
const BG_POPUP: Color32 = Color32::from_rgb(31, 31, 31);
const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const ZOOM_BLUE: Color32 = Color32::from_rgb(44, 138, 189);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);
const TEXT_MUTED: Color32 = Color32::from_rgb(150, 150, 150);
const GREEN_OK: Color32 = Color32::from_rgb(78, 201, 176);


const ALL_ENCODINGS: &[(&str, &str)] = &[
    ("UTF-8", "Standard (empfohlen)"),
    ("UTF-8 with BOM", "UTF-8 mit Byte Order Mark"),
    ("ISO 8859-1", "Westeuropäisch (Latin-1)"),
    ("Windows 1252", "Westeuropäisch (Windows)"),
    ("UTF-16 LE", "Unicode Little Endian"),
    ("UTF-16 BE", "Unicode Big Endian"),
    ("ASCII", "7-Bit ASCII"),
];

fn open_quick_pick(m: &mut CodeCraftModel, mode: StatusQuickPickMode, initial_query: &str) {
    if m.quick_pick_mode.as_ref() == Some(&mode) {
        m.quick_pick_mode = None;
        m.quick_pick_query.clear();
        m.quick_pick_selected = 0;
    } else {
        m.quick_pick_mode = Some(mode);
        m.quick_pick_query = initial_query.to_string();
        m.quick_pick_selected = 0;
    }
}

fn push_notification(m: &mut CodeCraftModel, level: &str, text: String) {
    if text.trim().is_empty() {
        return;
    }
    if m.notifications.last().map(|(_, t)| t.as_str()) == Some(text.as_str()) {
        return;
    }
    m.notifications.push((level.to_string(), text));
    if m.notifications.len() > 40 {
        m.notifications.remove(0);
    }
}

fn status_item(ui: &mut egui::Ui, text: &str, color: Color32, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, color);
    let pad_x = 6.0;
    let size = egui::vec2(galley.size().x + pad_x * 2.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, BG_HOVER);
        }
        let pos = egui::pos2(rect.left() + pad_x, rect.center().y - galley.size().y * 0.5);
        ui.painter().galley(pos, galley, color);
    }
    if !tooltip.is_empty() {
        resp.on_hover_text(tooltip)
    } else {
        resp
    }
}

fn paint_remote_badge(ui: &mut egui::Ui, active: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(30.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active || resp.hovered() {
            BG_HOVER
        } else {
            BG_STATUS
        };
        ui.painter().rect_filled(rect, egui::Rounding::ZERO, fill);
        let c = rect.center();
        let stroke = Stroke::new(1.3_f32, TEXT_BRIGHT);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y - 3.5), egui::pos2(c.x - 1.0, c.y)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 1.0, c.y), egui::pos2(c.x - 4.5, c.y + 3.5)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 4.5, c.y - 3.5), egui::pos2(c.x + 1.0, c.y)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 1.0, c.y), egui::pos2(c.x + 4.5, c.y + 3.5)], stroke);
    }
    resp.on_hover_text(tooltip)
}

fn paint_launchpad_widget(ui: &mut egui::Ui, label: &str, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, TEXT_BRIGHT);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(22.0 + galley.size().x + 8.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, BG_HOVER);
        }
        let cx = rect.left() + 11.0;
        let cy = rect.center().y;
        let s = Stroke::new(1.15_f32, TEXT_BRIGHT);
        // Raketen-Silhouette
        ui.painter().line_segment([egui::pos2(cx - 3.5, cy + 3.5), egui::pos2(cx + 3.5, cy - 3.5)], s);
        ui.painter().line_segment([egui::pos2(cx + 3.5, cy - 3.5), egui::pos2(cx + 3.5, cy + 0.5)], s);
        ui.painter().line_segment([egui::pos2(cx + 3.5, cy - 3.5), egui::pos2(cx - 0.5, cy - 3.5)], s);
        ui.painter().circle_filled(egui::pos2(cx - 3.5, cy + 3.5), 1.3, ACCENT_BLUE);

        let pos = egui::pos2(rect.left() + 21.0, cy - galley.size().y * 0.5);
        ui.painter().galley(pos, galley, TEXT_BRIGHT);
    }
    resp.on_hover_text(tooltip)
}

fn paint_problems_widget(ui: &mut egui::Ui, errors: usize, warnings: usize, tooltip: &str) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let width = 62.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, BG_HOVER);
        }
        let cy = rect.center().y;
        let err_col = if errors > 0 { Color32::from_rgb(244, 135, 113) } else { TEXT_BRIGHT };
        let warn_col = if warnings > 0 { Color32::from_rgb(204, 167, 0) } else { TEXT_BRIGHT };

        let ex = rect.left() + 10.0;
        let estroke = Stroke::new(1.15_f32, err_col);
        ui.painter().circle_stroke(egui::pos2(ex, cy), 4.6, estroke);
        ui.painter().line_segment([egui::pos2(ex - 1.8, cy - 1.8), egui::pos2(ex + 1.8, cy + 1.8)], estroke);
        ui.painter().line_segment([egui::pos2(ex + 1.8, cy - 1.8), egui::pos2(ex - 1.8, cy + 1.8)], estroke);
        ui.painter().text(egui::pos2(ex + 7.5, cy), egui::Align2::LEFT_CENTER, errors.to_string(), font.clone(), err_col);

        let wx = ex + 26.0;
        let wstroke = Stroke::new(1.15_f32, warn_col);
        ui.painter().line_segment([egui::pos2(wx, cy - 4.6), egui::pos2(wx - 4.6, cy + 4.0)], wstroke);
        ui.painter().line_segment([egui::pos2(wx, cy - 4.6), egui::pos2(wx + 4.6, cy + 4.0)], wstroke);
        ui.painter().line_segment([egui::pos2(wx - 4.6, cy + 4.0), egui::pos2(wx + 4.6, cy + 4.0)], wstroke);
        ui.painter().text(egui::pos2(wx + 7.5, cy), egui::Align2::LEFT_CENTER, warnings.to_string(), font, warn_col);
    }
    resp.on_hover_text(tooltip)
}

fn paint_zoom_badge(ui: &mut egui::Ui, zoom_level: i32, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if zoom_level != 0 {
            if resp.hovered() { Color32::from_rgb(60, 160, 215) } else { ZOOM_BLUE }
        } else if resp.hovered() {
            BG_HOVER
        } else {
            BG_STATUS
        };
        ui.painter().rect_filled(rect.shrink2(egui::vec2(1.0, 1.0)), egui::Rounding::same(2.0), fill);
        let c = rect.center();
        let fg = if zoom_level != 0 { Color32::WHITE } else { TEXT_BRIGHT };
        let s = Stroke::new(1.25_f32, fg);
        let lc = egui::pos2(c.x - 1.5, c.y - 1.5);
        ui.painter().circle_stroke(lc, 4.2, s);
        ui.painter().line_segment([egui::pos2(lc.x + 3.0, lc.y + 3.0), egui::pos2(c.x + 5.2, c.y + 5.2)], s);
        // kleines Plus in der Lupe
        ui.painter().line_segment([egui::pos2(lc.x - 2.0, lc.y), egui::pos2(lc.x + 2.0, lc.y)], Stroke::new(1.0_f32, fg));
        ui.painter().line_segment([egui::pos2(lc.x, lc.y - 2.0), egui::pos2(lc.x, lc.y + 2.0)], Stroke::new(1.0_f32, fg));
    }
    resp.on_hover_text(tooltip)
}

fn paint_bell_icon(ui: &mut egui::Ui, has_unread: bool, dnd: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(26.0, 22.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, egui::Rounding::ZERO, BG_HOVER);
        }
        let c = rect.center();
        let stroke = Stroke::new(1.2_f32, TEXT_BRIGHT);
        ui.painter().line_segment([egui::pos2(c.x - 4.5, c.y + 3.0), egui::pos2(c.x + 4.5, c.y + 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 3.5, c.y + 3.0), egui::pos2(c.x - 2.5, c.y - 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x + 3.5, c.y + 3.0), egui::pos2(c.x + 2.5, c.y - 3.0)], stroke);
        ui.painter().line_segment([egui::pos2(c.x - 2.5, c.y - 3.0), egui::pos2(c.x + 2.5, c.y - 3.0)], stroke);
        ui.painter().circle_filled(egui::pos2(c.x, c.y + 4.8), 1.2, TEXT_BRIGHT);
        if dnd {
            ui.painter().line_segment([egui::pos2(c.x - 5.0, c.y - 4.5), egui::pos2(c.x + 5.0, c.y + 4.5)], Stroke::new(1.3_f32, Color32::from_rgb(244, 135, 113)));
        } else if has_unread {
            ui.painter().circle_filled(egui::pos2(c.x + 4.2, c.y - 3.5), 2.3, ACCENT_BLUE);
        }
    }
    resp.on_hover_text(tooltip)
}

fn detect_language_label(m: &CodeCraftModel) -> String {
    if let Some(ov) = &m.status_language_override {
        return ov.clone();
    }
    let Some(tab) = m.tabs.get(m.active_tab) else {
        return "Plain Text".to_string();
    };
    let ext = tab
        .path
        .as_ref()
        .and_then(|p| p.extension().and_then(|e| e.to_str()))
        .or_else(|| tab.title.rsplit('.').next())
        .unwrap_or("")
        .to_ascii_lowercase();
    for (name, e) in ALL_LANGUAGES {
        if *e == ext && *e != "auto" {
            return (*name).to_string();
        }
    }
    if ext == "h" || ext == "hpp" || ext == "cc" {
        return "C++".to_string();
    }
    if ext == "bash" || ext == "zsh" {
        return "Shell Script (Bash)".to_string();
    }
    "Plain Text".to_string()
}

fn detect_indent_from_active_tab(m: &mut CodeCraftModel) {
    let Some(tab) = m.tabs.get(m.active_tab) else {
        m.status_message = m.strings.tr("No active file.", "Keine aktive Datei.").to_string();
        return;
    };
    let mut tabs_cnt = 0usize;
    let mut sp2_cnt = 0usize;
    let mut sp4_cnt = 0usize;
    for line in tab.content.lines().take(250) {
        if line.starts_with('\t') {
            tabs_cnt += 1;
        } else if line.starts_with("    ") {
            sp4_cnt += 1;
        } else if line.starts_with("  ") {
            sp2_cnt += 1;
        }
    }
    if tabs_cnt > sp4_cnt && tabs_cnt > sp2_cnt {
        m.status_use_tabs = true;
        m.status_message = m.strings.tr("Detected indentation: Tabs", "Einzug erkannt: Tabstopps").to_string();
    } else if sp2_cnt > sp4_cnt {
        m.status_use_tabs = false;
        m.status_indent_spaces = 2;
        m.status_message = m.strings.tr("Detected indentation: 2 Spaces", "Einzug erkannt: 2 Leerzeichen").to_string();
    } else {
        m.status_use_tabs = false;
        m.status_indent_spaces = 4;
        m.status_message = m.strings.tr("Detected indentation: 4 Spaces", "Einzug erkannt: 4 Leerzeichen").to_string();
    }
}

fn render_quick_pick_overlay(ctx: &egui::Context, m: &mut CodeCraftModel) {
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
            ("gitlens".into(), "GitLens / Git-Verlauf".into(), "Branch, Commits & Diff".into()),
            ("ai_agents".into(), "CodeCraft KI-Agenten".into(), "Chat & Code-Assistent".into()),
            ("terminal".into(), "Integriertes Terminal".into(), "Lokale Shell starten".into()),
            ("problems".into(), "Probleme & Diagnose".into(), "Fehler & Warnungen prüfen".into()),
            ("settings".into(), "Module & Einstellungen".into(), "Konfiguration öffnen".into()),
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

    egui::Area::new(egui::Id::new("vscode_status_quick_pick"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 34.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_POPUP)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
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
                        ui.label(RichText::new(title).size(11.5).color(TEXT_MUTED));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                close_now = true;
                            }
                        });
                    });
                    ui.add_space(4.0);

                    let input_id = ui.make_persistent_id("vscode_qp_input");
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
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), BG_SELECT);
                                    } else if resp.hovered() {
                                        ui.painter().rect_filled(rect, egui::Rounding::same(3.0), BG_HOVER);
                                    }
                                    let fg = if selected { Color32::WHITE } else { TEXT_BRIGHT };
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
                                            if selected { Color32::from_rgb(200, 225, 255) } else { TEXT_MUTED },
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
                        m.status_message = format!("Remotefenster-Option gewählt: {}", other);
                    }
                }
            }
            StatusQuickPickMode::Launchpad => match id.as_str() {
                "gitlens" => {
                    m.show_bottom_panel = true;
                    m.bottom_tab = BottomTab::Terminal;
                    m.active_pty_mut().send_line("git status -sb && git log -n 5 --oneline");
                    m.status_message = "Launchpad: GitLens / Git-Übersicht geöffnet.".to_string();
                }
                "ai_agents" => {
                    m.show_right_chat = true;
                    m.status_message = "Launchpad: KI-Agenten geöffnet.".to_string();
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

fn render_notifications_panel(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.notifications_open {
        return;
    }
    egui::Area::new(egui::Id::new("vscode_notifications_panel"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-8.0, -28.0))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_POPUP)
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(69, 69, 69)))
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(Margin::same(10.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 4.0),
                    blur: 14.0,
                    spread: 1.0,
                    color: Color32::from_black_alpha(150),
                })
                .show(ui, |ui| {
                    ui.set_width(380.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(m.strings.tr("Notifications", "Benachrichtigungen"))
                                .strong()
                                .size(12.5)
                                .color(Color32::WHITE),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("⌄").on_hover_text(m.strings.tr("Hide Notifications", "Benachrichtigungen ausblenden")).clicked() {
                                m.notifications_open = false;
                            }
                            let dnd_lbl = if m.notifications_dnd { "🔕" } else { "🔔" };
                            if ui.small_button(dnd_lbl).on_hover_text(m.strings.tr("Toggle Do Not Disturb", "Nicht stören umschalten")).clicked() {
                                m.notifications_dnd = !m.notifications_dnd;
                            }
                            if ui.small_button("🗑").on_hover_text(m.strings.tr("Clear All Notifications", "Alle Benachrichtigungen löschen")).clicked() {
                                m.notifications.clear();
                                m.status_message.clear();
                            }
                        });
                    });
                    ui.separator();
                    if m.notifications.is_empty() {
                        ui.label(
                            RichText::new(m.strings.tr("No new notifications.", "Keine neuen Benachrichtigungen."))
                                .color(TEXT_MUTED)
                                .size(11.5),
                        );
                    } else {
                        egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                            let mut remove_idx: Option<usize> = None;
                            for (idx, (lvl, msg)) in m.notifications.iter().enumerate().rev() {
                                ui.horizontal(|ui| {
                                    let (ic, col) = match lvl.as_str() {
                                        "error" => ("⊗", Color32::from_rgb(244, 135, 113)),
                                        "warn" => ("⚠", Color32::from_rgb(204, 167, 0)),
                                        _ => ("ℹ", ACCENT_BLUE),
                                    };
                                    ui.label(RichText::new(ic).color(col).size(12.0));
                                    ui.label(RichText::new(msg).color(TEXT_BRIGHT).size(11.5));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            remove_idx = Some(idx);
                                        }
                                    });
                                });
                                ui.separator();
                            }
                            if let Some(i) = remove_idx {
                                m.notifications.remove(i);
                            }
                        });
                    }
                });
        });
}

pub fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    // Zoom-Faktor live anwenden
    let target_zoom = (1.0 + (m.ui_zoom_level as f32) * 0.1).clamp(0.6, 2.0);
    if (ctx.zoom_factor() - target_zoom).abs() > 0.01 {
        ctx.set_zoom_factor(target_zoom);
    }

    // Neue Statusmeldungen automatisch in den Benachrichtigungsverlauf loggen
    if !m.status_message.is_empty() && m.status_message != m.last_logged_status {
        let msg = m.status_message.clone();
        m.last_logged_status = msg.clone();
        let lvl = if msg.to_ascii_lowercase().contains("error") || msg.to_ascii_lowercase().contains("fehler") {
            "error"
        } else if msg.to_ascii_lowercase().contains("warn") {
            "warn"
        } else {
            "info"
        };
        push_notification(m, lvl, msg);
    }

    // Obere Quick-Pick-Leiste & Benachrichtigungs-Center rendern
    render_quick_pick_overlay(ctx, m);
    render_notifications_panel(ctx, m);

    egui::TopBottomPanel::bottom("status_bar")
        .exact_height(22.0)
        .frame(
            egui::Frame::none()
                .fill(BG_STATUS)
                .inner_margin(Margin::symmetric(0.0, 0.0))
                .stroke(Stroke::new(1.0_f32, BORDER)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal_centered(|ui| {
                // --- LINKER BEREICH ---
                // 1. Remotefenster (><)
                let remote_active = m.quick_pick_mode == Some(StatusQuickPickMode::RemoteWindow);
                if paint_remote_badge(
                    ui,
                    remote_active,
                    m.strings.tr("Open a Remote Window", "Remotefenster öffnen"),
                )
                .clicked()
                {
                    open_quick_pick(m, StatusQuickPickMode::RemoteWindow, "");
                }

                // 2. Launchpad (GitLens, Module, KI-Agenten)
                if paint_launchpad_widget(
                    ui,
                    "Launchpad",
                    m.strings.tr("CodeCraft Launchpad (GitLens, Modules, Agents)", "CodeCraft Launchpad (GitLens, Module, Agenten)"),
                )
                .clicked()
                {
                    open_quick_pick(m, StatusQuickPickMode::Launchpad, "");
                }

                // 3. Git-Branch
                if !m.git.branch.is_empty() {
                    let branch_txt = format!("⎇ {}", m.git.branch);
                    if status_item(
                        ui,
                        &branch_txt,
                        TEXT_BRIGHT,
                        m.strings.tr("Git Branch · Open Git Overview", "Git-Branch · Git-Übersicht öffnen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::Launchpad, "git");
                    }
                }

                // 4. Probleme (⊗ 0  ⚠ 0 -> öffnet Panel direkt im Tab "Probleme")
                let (lsp_errs, lsp_warns) = m.lsp.diagnostic_counts();
                if paint_problems_widget(
                    ui,
                    lsp_errs,
                    lsp_warns,
                    m.strings.tr("Problems · Click to open Problems Panel", "Probleme · Klick öffnet Tab Probleme"),
                )
                .clicked()
                {
                    if m.show_bottom_panel && matches!(m.bottom_tab, BottomTab::Problems) {
                        m.show_bottom_panel = false;
                    }
                if lsp_errs > 0 || lsp_warns > 0 {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("✦ Fix")
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(255, 214, 102)),
                            )
                            .frame(false),
                        )
                        .on_hover_text("Aktuelle LSP-Fehler direkt an den KI-Agenten zum Fixen senden")
                        .clicked()
                    {
                        crate::workspace_tools::send_errors_to_agent(m);
                    }
                }
                if let Some((run_label, run_cmd)) = crate::workspace_tools::detect_run_command(m) {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(format!("▶ {}", run_label))
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(115, 210, 130)),
                            )
                            .frame(false),
                        )
                        .on_hover_text(format!("Im Terminal ausführen: {}", run_cmd))
                        .clicked()
                    {
                        crate::controller::start_terminal_command_async(m, &run_cmd);
                    }
                }
                if ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("🧪 QA")
                                .size(11.0)
                                .color(egui::Color32::from_rgb(160, 210, 255)),
                        )
                        .frame(false),
                    )
                    .on_hover_text("CodeCraft komplett durchtesten & KI-Optimierungsvorschläge anfordern (Strg+Alt+T)")
                    .clicked()
                {
                } else {
                        m.show_bottom_panel = true;
                        m.bottom_tab = BottomTab::Problems;
                    }
                }

                // --- RECHTER BEREICH (right-to-left) ---
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // 1. Benachrichtigungen (Glocke)
                    if paint_bell_icon(
                        ui,
                        !m.notifications.is_empty(),
                        m.notifications_dnd,
                        m.strings.tr("Notifications", "Benachrichtigungen"),
                    )
                    .clicked()
                    {
                        m.notifications_open = !m.notifications_open;
                    }

                    // 2. KI-Agent / Continue-Eintrag (öffnet obere KI-Quick-Pick-Leiste)
                    let agent_label = {
                        let cfg = m.agents_config.for_role(&m.active_role);
                        let icon = if m.status_autocomplete { "✓" } else { "⊘" };
                        format!("{} {} · {}", icon, m.active_role.label(), cfg.model)
                    };
                    if status_item(
                        ui,
                        &agent_label,
                        if m.status_autocomplete { ACCENT_BLUE } else { TEXT_MUTED },
                        m.strings.tr("CodeCraft AI Actions", "CodeCraft KI-Aktionen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::AiQuickMenu, "");
                    }

                    // 3. Aktives Terminal-Badge
                    m.ensure_terminal_session();
                    let term_idx = m.active_terminal;
                    let term_running = m.terminals[term_idx].pty.running;
                    let term_title = m.terminals[term_idx].title.clone();
                    if status_item(
                        ui,
                        &format!(">_ {}", term_title),
                        if term_running { GREEN_OK } else { TEXT_MUTED },
                        m.strings.tr("Toggle Integrated Terminal", "Integriertes Terminal umschalten"),
                    )
                    .clicked()
                    {
                        if m.show_bottom_panel && matches!(m.bottom_tab, BottomTab::Terminal) {
                            m.show_bottom_panel = false;
                        } else {
                            m.show_bottom_panel = true;
                            m.bottom_tab = BottomTab::Terminal;
                        }
                    }

                    // 4. Sprachmodus (Sprachname -> Quick-Pick aller Sprachen; `{ }` -> Sprachserver-Popup)
                    let lang = detect_language_label(m);
                    if status_item(
                        ui,
                        &lang,
                        TEXT_BRIGHT,
                        m.strings.tr("Select Language Mode", "Sprachmodus auswählen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::LanguageMode, "");
                    }

                    let ls_id = ui.make_persistent_id("status_lang_server_popup");
                    let ls_resp = status_item(
                        ui,
                        "{ }",
                        TEXT_BRIGHT,
                        m.strings.tr("Language Server Status", "Sprachserver-Status"),
                    );
                    if ls_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(ls_id));
                    }
                    egui::popup::popup_above_or_below_widget(
                        ui,
                        ls_id,
                        &ls_resp,
                        egui::AboveOrBelow::Above,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui: &mut egui::Ui| {
                            ui.set_min_width(300.0);
                            ui.horizontal(|ui| {
                                ui.label(format!("Autoimport-Vervollständigungen: {}", m.status_auto_import));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let lbl = if m.status_auto_import { "Ausschalten" } else { "Einschalten" };
                                    if ui.link(lbl).clicked() {
                                        m.status_auto_import = !m.status_auto_import;
                                    }
                                });
                            });
                            ui.separator();
                            let lsp_state = m.lsp.server_status(&lang);
                            ui.label(format!("Sprachserver: {}", lsp_state));
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(format!("Sprachmodus: {}", lang));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.link("Sprache ändern").clicked() {
                                        ui.memory_mut(|mem| mem.close_popup());
                                        open_quick_pick(m, StatusQuickPickMode::LanguageMode, "");
                                    }
                                });
                            });
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(format!("Typüberprüfung: {}", m.status_type_check));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.link("Modus wechseln").clicked() {
                                        m.status_type_check = match m.status_type_check.as_str() {
                                            "strict" => "basic".to_string(),
                                            "basic" => "off".to_string(),
                                            _ => "strict".to_string(),
                                        };
                                    }
                                });
                            });
                        },
                    );

                    // 5. Zeilenende (LF / CRLF -> Quick-Pick oben)
                    let eol_txt = if m.status_crlf { "CRLF" } else { "LF" };
                    if status_item(
                        ui,
                        eol_txt,
                        TEXT_BRIGHT,
                        m.strings.tr("Select End of Line Sequence", "Zeilenendesequenz auswählen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::EndOfLine, "");
                    }

                    // 6. Kodierung (UTF-8 -> Quick-Pick oben)
                    let enc = m.status_encoding.clone();
                    if status_item(
                        ui,
                        &enc,
                        TEXT_BRIGHT,
                        m.strings.tr("Select Encoding", "Kodierung auswählen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::Encoding, "");
                    }

                    // 7. Einzug (Leerzeichen: 4 / Tabgröße: 4 -> Quick-Pick oben)
                    let indent_txt = if m.status_use_tabs {
                        format!("{}: {}", m.strings.tr("Tab Size", "Tabgröße"), m.status_indent_spaces)
                    } else {
                        format!("{}: {}", m.strings.tr("Spaces", "Leerzeichen"), m.status_indent_spaces)
                    };
                    if status_item(
                        ui,
                        &indent_txt,
                        TEXT_BRIGHT,
                        m.strings.tr("Select Indentation", "Einzug auswählen"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::Indentation, "");
                    }

                    // 8. Cursor-Position (Zeile X, Spalte Y -> Quick-Pick ":" oben)
                    let (ln, col) = if m.show_bottom_panel && matches!(m.bottom_tab, BottomTab::Terminal) {
                        m.terminals[term_idx].pty.cursor_pos()
                    } else if m.tabs.get(m.active_tab).is_some() {
                        (m.editor_cursor_line.max(1), m.editor_cursor_col.max(1))
                    } else {
                        (1, 1)
                    };
                    let pos_txt = format!(
                        "{} {}, {} {}",
                        m.strings.tr("Ln", "Zeile"),
                        ln,
                        m.strings.tr("Col", "Spalte"),
                        col
                    );
                    if status_item(
                        ui,
                        &pos_txt,
                        TEXT_BRIGHT,
                        m.strings.tr("Go to Line/Column", "Gehe zu Zeile/Spalte"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::GoToLine, ":");
                    }

                    // 9. Zoom-Lupe (mit − / + / Zurücksetzen / ⚙ Popup wie in VS Code)
                    let zoom_id = ui.make_persistent_id("status_zoom_popup");
                    let zoom_tip = format!("Zoom: {}%", (100 + m.ui_zoom_level * 10).clamp(60, 200));
                    let zoom_resp = paint_zoom_badge(ui, m.ui_zoom_level, &zoom_tip);
                    if zoom_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(zoom_id));
                    }
                    egui::popup::popup_above_or_below_widget(
                        ui,
                        zoom_id,
                        &zoom_resp,
                        egui::AboveOrBelow::Above,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui: &mut egui::Ui| {
                            ui.horizontal(|ui| {
                                if ui.button("−").clicked() {
                                    m.ui_zoom_level = (m.ui_zoom_level - 1).clamp(-4, 10);
                                }
                                ui.label(RichText::new(format!("{}", m.ui_zoom_level)).strong().size(12.5));
                                if ui.button("+").clicked() {
                                    m.ui_zoom_level = (m.ui_zoom_level + 1).clamp(-4, 10);
                                }
                                ui.add_space(6.0);
                                if ui.button(m.strings.tr("Reset", "Zurücksetzen")).clicked() {
                                    m.ui_zoom_level = 0;
                                }
                                if ui.button("⚙").on_hover_text(m.strings.tr("Zoom Settings", "Zoom-Einstellungen")).clicked() {
                                    m.show_settings = true;
                                    m.settings_search = "zoom".to_string();
                                    ui.memory_mut(|mem| mem.close_popup());
                                }
                            });
                        },
                    );
                });
            });
        });
}
