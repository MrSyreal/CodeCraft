use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;
use crate::self_test::*;

use super::qa_card_frame;

pub(super) struct AiTabState<'a> {
    pub active_tab: &'a mut u8,
    pub custom_note: &'a mut String,
    pub audit_auto_fix: &'a mut bool,
    pub sel_count: usize,
    pub sel_tokens: usize,
    pub trigger_custom_prompt: &'a mut bool,
    pub trigger_self_optimize: &'a mut bool,
    pub trigger_auto_guard: &'a mut bool,
    pub trigger_ai: &'a mut Option<AiAuditFocus>,
}

pub(super) fn render_ai_tab(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    state: &mut AiTabState<'_>,
) {
    let is_en = m.strings.t("tr.en_9cfefe") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };

    egui::ScrollArea::vertical()
        .id_salt("qa_ai_tab_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let card_w = (ui.available_width() - 28.0_f32).max(260.0_f32);

            // Karte 1: Individueller Änderungs- & Audit-Wunsch
            qa_card_frame(ctx).show(ui, |ui| {
                ui.set_width(card_w);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("Custom Change & Audit Request", "Individueller Änderungs- & Audit-Wunsch")).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(t("Select files →", "Dateien wählen →")).clicked() {
                            (*state.active_tab) = 2;
                        }
                        ui.label(
                            RichText::new(if is_en { format!("Context: {} file(s) (~{} tokens)",
                                state.sel_count, state.sel_tokens
                            ) } else { format!("Kontext: {} Datei(en) (~{} Tokens)",
                                state.sel_count, state.sel_tokens
                            ) })
                            .size(11.0_f32)
                            .color(Color32::from_rgb(155, 165, 180)),
                        );
                    });
                });
                ui.add_space(6.0_f32);
                let note_resp = ui.add(
                    egui::TextEdit::multiline(state.custom_note)
                        .desired_rows(3)
                        .desired_width(card_w)
                        .hint_text(t("e.g. 'Check selected files for security issues' or 'Propose splitting render_composer'...", "z. B. 'Prüfe die ausgewählten Dateien auf Sicherheitslücken' oder 'Schlage eine Aufteilung von render_composer vor'...")),
                );
                crate::ui::clipboard_menu::attach_text_edit_context_menu(
                    &note_resp,
                    state.custom_note,
                    false,
                );
                ui.add_space(6.0_f32);
                ui.horizontal_wrapped(|ui| {
                    let has_note = !state.custom_note.trim().is_empty();
                    if ui
                        .add_enabled(
                            has_note && m.self_test_report.is_some(),
                            egui::Button::new(
                                RichText::new("▶ Individuelles QA-Prompt senden")
                                    .strong()
                                    .color(Color32::from_rgb(255, 214, 102)),
                            ),
                        )
                        .clicked()
                    {
                        (*state.trigger_custom_prompt) = true;
                    }
                    if has_note && ui.button("× Leeren").clicked() {
                        state.custom_note.clear();
                    }
                    ui.label(
                        RichText::new(t("Note: Text entered here is also sent as focus for presets & Self-Optimize.", "Hinweis: Text hier wird auch bei Presets & Self-Optimize als Fokus mitgesendet."))
                            .size(10.5_f32)
                            .color(Color32::from_rgb(145, 145, 145)),
                    );
                });
            });

            ui.add_space(10.0_f32);

            // Karte 2: Automatik & Guard
            qa_card_frame(ctx).show(ui, |ui| {
                ui.set_width(card_w);
                ui.label(RichText::new("Automatik & Schutz").strong());
                ui.add_space(6.0_f32);
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(
                            m.self_test_report.is_some(),
                            egui::Button::new(
                                RichText::new("⚡ Selbst-Optimierung (KI)")
                                    .strong()
                                    .color(Color32::from_rgb(120, 230, 160)),
                            ),
                        )
                        .on_hover_text("Sammelt Clippy-Warnungen, Code-Smells & Performance-Hotspots und setzt genau eine sichere Verbesserung um")
                        .clicked()
                    {
                        (*state.trigger_self_optimize) = true;
                    }
                    if m.last_agent_changeset.is_some()
                        && ui
                            .button(
                                RichText::new("✓ Auto-Verify & Guard")
                                    .monospace()
                                    .color(Color32::from_rgb(130, 195, 255)),
                            )
                            .on_hover_text(t("Verifies the last agent ChangeSet with cargo check + self-test and automatically rolls back on failure", "Prüft das letzte Agent-ChangeSet mit cargo check + Self-Test und rollt bei Fehler automatisch zurück"))
                            .clicked()
                    {
                        (*state.trigger_auto_guard) = true;
                    }
                });
            });

            ui.add_space(10.0_f32);

            // Karte 3: Gezielte KI-Audits (2 gleichmäßige Spalten statt engem Grid)
            qa_card_frame(ctx).show(ui, |ui| {
                ui.set_width(card_w);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("Gezielte KI-Audits (Presets)").strong());
                    ui.add_space(10.0_f32);
                    ui.selectable_value(
                        state.audit_auto_fix,
                        true,
                        RichText::new(t("⚡ Analyze + Apply Top-1", "⚡ Analyse + Top-1 umsetzen")).color(Color32::from_rgb(120, 230, 160)),
                    );
                    ui.selectable_value(
                        state.audit_auto_fix,
                        false,
                        t("Analysis Only (Plan)", "Nur Analyse (Plan)"),
                    );
                });
                ui.add_space(8.0_f32);
                let presets = [
                    (
                        AiAuditFocus::Full,
                        t("Full Audit to AI", "Gesamt-Audit an KI"),
                        t("Complete overview of report, gaps and next steps", "Vollständiger Überblick über Report, Lücken und nächste Schritte"),
                        Color32::from_rgb(255, 214, 102),
                    ),
                    (
                        AiAuditFocus::Layout,
                        "Layout optimieren",
                        t("Checks panel proportions, window sizes and responsiveness", "Prüft Panel-Proportionen, Fenstergrößen und Responsiveness"),
                        Color32::from_rgb(220, 225, 235),
                    ),
                    (
                        AiAuditFocus::SettingsAndGaps,
                        t("Settings & Gaps", "Einstellungen & Lücken"),
                        "Findet fehlende oder unverdrahtete Optionen im Einstellungsfenster",
                        Color32::from_rgb(220, 225, 235),
                    ),
                    (
                        AiAuditFocus::AgentChat,
                        "Agent-Chat verbessern",
                        "Analysiert Tool-Loop, Streaming, Prompting und Chat-UX",
                        Color32::from_rgb(220, 225, 235),
                    ),
                    (
                        AiAuditFocus::PublicReadiness,
                        "Public-Readiness",
                        "Prüft Feature-Gates (#[cfg(feature = \"maintainer-qa\")]) & Release-Tauglichkeit",
                        Color32::from_rgb(220, 225, 235),
                    ),
                    (
                        AiAuditFocus::Security,
                        "Sicherheit & Guardrails",
                        t("Checks shell filter, path safety, secret guard, API keys & prompt injection", "Prüft Shell-Filter, Path-Safety, Secret-Guard, API-Keys & Prompt-Injection"),
                        Color32::from_rgb(244, 165, 130),
                    ),
                    (
                        AiAuditFocus::Performance,
                        "Performance & Render-Loop",
                        t("Finds per-frame egui allocations, slow checks & 20k-line bottlenecks", "Findet Frame-Allokationen in egui, langsame Checks & 20k-Zeilen-Engpässe"),
                        Color32::from_rgb(130, 205, 255),
                    ),
                    (
                        AiAuditFocus::Refactoring,
                        t("Refactoring & Modularity", "Refactoring & Modularität"),
                        t("Analyzes functions > 120 lines, large files, .unwrap() & #[allow] smells", "Analysiert Funktionen > 120 Z., große Dateien, .unwrap() & #[allow]-Smells"),
                        Color32::from_rgb(195, 175, 245),
                    ),
                    (
                        AiAuditFocus::EditorLsp,
                        "Editor, LSP & IntelliSense",
                        t("Checks autocomplete, Unicode cursor, tabs, error lens & LSP stability", "Prüft Autocomplete, Unicode-Cursor, Tabs, Error-Lens & LSP-Stabilität"),
                        Color32::from_rgb(150, 225, 185),
                    ),
                    (
                        AiAuditFocus::UxI18n,
                        "UX, Shortcuts & DE/EN (i18n)",
                        t("Finds missing translations, shortcut conflicts & missing font glyphs", "Findet fehlende Übersetzungen, Shortcut-Konflikte & fehlende Schrift-Glyphen"),
                        Color32::from_rgb(240, 210, 145),
                    ),
                    (
                        AiAuditFocus::GitDiffSync,
                        "Git, Diff & Sync-Hub",
                        t("Checks Git status, diff engine, ChangeSet rollbacks & LAN/Internet sync", "Prüft Git-Status, Diff-Engine, ChangeSet-Rollbacks & LAN/Internet-Sync"),
                        Color32::from_rgb(165, 215, 255),
                    ),
                    (
                        AiAuditFocus::BuildTerminalDebug,
                        "Build, Terminal & Debug (DAP)",
                        t("Checks build profiles, diagnostics parser, PTY terminal & DAP debugger", "Prüft Build-Profile, Diagnostics-Parser, PTY-Terminal & DAP-Debugger"),
                        Color32::from_rgb(175, 230, 165),
                    ),
                    (
                        AiAuditFocus::TestCoverage,
                        t("Test Coverage & Edge Cases", "Test-Abdeckung & Edge-Cases"),
                        t("Finds untested paths & proposes new deterministic self-test checks", "Findet ungetestete Pfade & schlägt neue deterministische Self-Test-Checks vor"),
                        Color32::from_rgb(215, 190, 255),
                    ),
                    (
                        AiAuditFocus::ErrorStability,
                        t("Error Handling & Stability", "Fehlerbehandlung & Stabilität"),
                        t("Finds .unwrap()/panic! traps, silent errors & potential thread/lock deadlocks", "Sucht .unwrap()/panic!-Fallen, stille Fehler & mögliche Thread-/Lock-Deadlocks"),
                        Color32::from_rgb(250, 175, 160),
                    ),
                ];
                for pair in presets.chunks(2) {
                    ui.columns(2, |cols| {
                        for (col_idx, (focus, title, desc, col)) in pair.iter().enumerate() {
                            let col_ui = &mut cols[col_idx];
                            if col_ui
                                .add_enabled(
                                    m.self_test_report.is_some(),
                                    egui::Button::new(RichText::new(*title).strong().color(*col)),
                                )
                                .clicked()
                            {
                                (*state.trigger_ai) = Some(*focus);
                            }
                            col_ui.label(
                                RichText::new(*desc)
                                    .size(11.0_f32)
                                    .color(Color32::from_rgb(155, 160, 170)),
                            );
                            col_ui.add_space(6.0_f32);
                        }
                    });
                }
                ui.add_space(6.0_f32);
                ui.separator();
                ui.add_space(4.0_f32);
                let avail_locales = crate::i18n::Strings::available_locales();
                let locale_summary: String = avail_locales
                    .iter()
                    .map(|(c, name)| format!("{c} ({name})"))
                    .collect::<Vec<_>>()
                    .join(", ");
                ui.label(
                    RichText::new(t(
                        "AI Translations (JSON Locale Packs)",
                        "KI-Übersetzungen (JSON-Sprachpakete)",
                    ))
                    .strong()
                    .size(12.0_f32)
                    .color(Color32::from_rgb(240, 210, 145)),
                );
                ui.label(
                    RichText::new(if is_en {
                        format!("Loaded packs: {locale_summary}")
                    } else {
                        format!("Geladene Pakete: {locale_summary}")
                    })
                    .size(10.5_f32)
                    .color(Color32::from_rgb(155, 160, 170)),
                );
                ui.add_space(4.0_f32);
                let code_id = egui::Id::new("qa_new_locale_code");
                let mut target_code = ctx
                    .data(|d| d.get_temp::<String>(code_id))
                    .unwrap_or_else(|| "fr".to_string());
                let mut i18n_ai_req: Option<(String, &'static str)> = None;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .button(t("🌐 Migrate UI → JSON", "🌐 UI → JSON migrieren"))
                        .on_hover_text(t(
                            "Let the AI migrate remaining hardcoded UI strings into assets/locales/en.json & de.json",
                            "Lässt die KI verbleibende hartkodierte UI-Texte in assets/locales/en.json & de.json überführen",
                        ))
                        .clicked()
                    {
                        let prompt = if is_en {
                            "Inspect src/ui/ and assets/locales/en.json + de.json. Pick one UI file with remaining hardcoded German/English strings, move those strings into both assets/locales/en.json and assets/locales/de.json with clean dot-separated keys (100% key parity), and update the Rust file to use m.strings.t(\"...\") / m.strings.tf(...). Verify with cargo test afterwards.".to_string()
                        } else {
                            "Prüfe src/ui/ sowie assets/locales/en.json und assets/locales/de.json. Wähle eine UI-Datei mit noch hartkodierten deutschen/englischen Strings, überführe sie mit sauberen Punkt-Keys (100 % Key-Parität) in beide JSON-Sprachpakete und stelle die Rust-Datei auf m.strings.t(\"...\") / m.strings.tf(...) um. Danach mit cargo test verifizieren.".to_string()
                        };
                        i18n_ai_req = Some((
                            prompt,
                            t(
                                "AI migration (UI → JSON locales) sent to agent.",
                                "KI-Migration (UI → JSON-Sprachpakete) an Agenten gesendet.",
                            ),
                        ));
                    }
                    ui.separator();
                    ui.label(RichText::new("Code:").size(11.0_f32));
                    ui.add(
                        egui::TextEdit::singleline(&mut target_code)
                            .desired_width(48.0_f32)
                            .hint_text("fr / es"),
                    );
                    let clean_code = target_code
                        .trim()
                        .to_lowercase()
                        .chars()
                        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                        .collect::<String>();
                    if ui
                        .add_enabled(
                            !clean_code.is_empty(),
                            egui::Button::new(t(
                                "✦ Generate Locale Pack",
                                "✦ Sprachpaket per KI erstellen",
                            )),
                        )
                        .on_hover_text(t(
                            "Generates a complete JSON locale pack with 100% key parity based on assets/locales/en.json",
                            "Erstellt auf Basis von assets/locales/en.json ein vollständiges JSON-Sprachpaket mit 100 % Key-Parität",
                        ))
                        .clicked()
                    {
                        let prompt = if is_en {
                            format!(
                                "Read assets/locales/en.json and generate a complete, natural translation for locale '{clean_code}' as a valid JSON key-value file at ~/.config/codecraft/locales/{clean_code}.json (or assets/locales/{clean_code}.json). Keep 100% identical keys, update meta.code/meta.name/meta.native_name, and preserve all {{placeholder}} tokens."
                            )
                        } else {
                            format!(
                                "Lies assets/locales/en.json ein und erstelle eine vollständige, natürliche Übersetzung für den Sprachcode '{clean_code}' als valides Key-Value-JSON unter ~/.config/codecraft/locales/{clean_code}.json (oder assets/locales/{clean_code}.json). Behalte 100 % identische Keys bei, aktualisiere meta.code/meta.name/meta.native_name und erhalte alle {{Platzhalter}}."
                            )
                        };
                        i18n_ai_req = Some((
                            prompt,
                            t(
                                "AI locale pack generation sent to agent.",
                                "KI-Erstellung des Sprachpakets an Agenten gesendet.",
                            ),
                        ));
                    }
                });
                ctx.data_mut(|d| d.insert_temp(code_id, target_code));
                if let Some((prompt, status)) = i18n_ai_req {
                    crate::controller::send_agent_message(m, Some(prompt));
                    m.status_message = status.to_string();
                }
            });
        });
    #[cfg(feature = "maintainer-qa")]
    super::snippet_audit_ui::render_snippet_audit_section(ui, m);
}
