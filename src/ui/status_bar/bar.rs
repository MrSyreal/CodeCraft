use eframe::egui::{self, Margin, RichText, Stroke};
use crate::model::{BottomTab, CodeCraftModel, StatusQuickPickMode};

use super::notifications::render_notifications_panel;
use super::quick_pick::render_quick_pick_overlay;
use super::widgets::*;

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
                .fill(crate::ui::theme::current(ctx).bg_chrome)
                .inner_margin(Margin::symmetric(0.0, 0.0))
                .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ctx).border)),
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                if (lsp_errs > 0 || lsp_warns > 0)
                    && ui
                    .add(
                        egui::Button::new(
                            egui::RichText::new("✦ Fix")
                                .size(11.0)
                                .color(egui::Color32::from_rgb(255, 214, 102)),
                        )
                        .frame(false),
                    )
                    .on_hover_text(m.strings.t("status.fix_lsp_with_ai"))
                    .clicked()
                {
                    crate::workspace_tools::send_errors_to_agent(m);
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
                        .on_hover_text(format!("{} {}", m.strings.t("status.run_in_terminal"), run_cmd))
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
                    .on_hover_text(m.strings.t("status.open_qa_tooltip"))
                    .clicked()
                {
                    crate::model::open_self_test(m);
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
                        if m.status_autocomplete { crate::ui::theme::current(ui.ctx()).accent } else { crate::ui::theme::current(ui.ctx()).text_muted },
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
                        if term_running { GREEN_OK } else { crate::ui::theme::current(ui.ctx()).text_muted },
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                                ui.label(format!("{} {}", m.strings.t("status.auto_import"), m.status_auto_import));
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
                                    if ui.link(m.strings.t("status.change_language")).clicked() {
                                        ui.memory_mut(|mem| mem.close_popup());
                                        open_quick_pick(m, StatusQuickPickMode::LanguageMode, "");
                                    }
                                });
                            });
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label(format!("{} {}", m.strings.t("status.type_checking"), m.status_type_check));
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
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
                        crate::ui::theme::current(ui.ctx()).text_bright,
                        m.strings.tr("Go to Line/Column", "Gehe zu Zeile/Spalte"),
                    )
                    .clicked()
                    {
                        open_quick_pick(m, StatusQuickPickMode::GoToLine, ":");
                    }

                    // 9. Zoom-Lupe (mit − / + / Zurücksetzen / ⚙ Popup wie gewohnt)
                    let zoom_id = ui.make_persistent_id("status_zoom_popup");
                    let zoom_tip = format!("Zoom: {}%", (100 + m.ui_zoom_level * 10).clamp(60, 200));
                    let sbx = crate::sandbox::active_backend();
                    let has_ws = m.workspace_root.is_some();
                    let trusted = m.workspace_root.as_deref().map(crate::sandbox::trust::is_workspace_trusted).unwrap_or(false);
                    let state_txt = if !has_ws {
                        m.strings.tr("No Folder", "Kein Ordner")
                    } else if trusted {
                        m.strings.tr("Trusted", "Vertraut")
                    } else {
                        m.strings.tr("Restricted", "Gesperrt")
                    };
                    let sbx_lbl = format!("Sandbox: {} ({})", sbx.label(), state_txt);
                    let sbx_tip = if !has_ws {
                        m.strings.tr(
                            "Open a workspace folder first to toggle Workspace Trust.",
                            "Öffne zuerst einen Ordner, um das Workspace-Vertrauen umzuschalten.",
                        ).to_string()
                    } else {
                        m.strings.tf(if trusted { "sandbox.status.trusted_tip" } else { "sandbox.status.restricted_tip" }, &[("backend", sbx.label())])
                    };
                    let sbx_col = if trusted {
                        egui::Color32::from_rgb(130, 210, 150)
                    } else if has_ws {
                        egui::Color32::from_rgb(235, 190, 100)
                    } else {
                        crate::ui::theme::current(ui.ctx()).text_muted
                    };
                    if ui.add(egui::Button::new(RichText::new(sbx_lbl).size(11.0).color(sbx_col)).frame(false)).on_hover_text(sbx_tip).clicked() {
                        if let Some(ws) = m.workspace_root.clone() {
                            let ws_s = ws.display().to_string();
                            let r = if trusted {
                                crate::sandbox::trust::revoke_workspace_trust(&ws).map(|_| m.strings.tf("sandbox.trust.revoked", &[("path", &ws_s)]))
                            } else {
                                crate::sandbox::trust::trust_workspace(&ws).map(|_| m.strings.tf("sandbox.trust.granted", &[("path", &ws_s)]))
                            };
                            if let Ok(msg) = r { m.status_message = msg; }
                        } else {
                            m.status_message = m.strings.tr(
                                "No workspace open — open a folder first to set trust.",
                                "Kein Ordner geöffnet — bitte zuerst einen Ordner öffnen, um Vertrauen zu setzen.",
                            ).to_string();
                        }
                    }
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
