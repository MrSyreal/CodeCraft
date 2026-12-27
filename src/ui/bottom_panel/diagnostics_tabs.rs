use eframe::egui::{self, Color32, RichText};
use crate::diagnostics::DiagnosticSeverity;
use crate::model::CodeCraftModel;

pub(super) fn render_problems(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let is_en = m.strings.tr("en", "de") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    m.lsp.poll();
    if m.build_diagnostics.poll() {
        let (errs, warns) = m.build_diagnostics.counts();
        m.status_message = if is_en { format!("Build finished ({} errors, {} warnings)",
            errs, warns
        ) } else { format!("Build abgeschlossen ({} Fehler, {} Warnungen)",
            errs, warns
        ) };
    }

    let theme = crate::ui::theme::current(ui.ctx());
    let (errs, warns) = m.build_diagnostics.counts();

    let ws_dir = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
    let profiles = crate::diagnostics::discover_build_profiles(&ws_dir);
    if m.build_diagnostics.selected_profile >= profiles.len() {
        m.build_diagnostics.selected_profile = 0;
    }

    ui.horizontal(|ui| {
        let sel_label = profiles
            .get(m.build_diagnostics.selected_profile)
            .map(|p| p.label.as_str())
            .unwrap_or("Build");
        egui::ComboBox::from_id_salt("build_profile_selector")
            .width(145.0)
            .selected_text(sel_label)
            .show_ui(ui, |ui| {
                for (idx, prof) in profiles.iter().enumerate() {
                    ui.selectable_value(&mut m.build_diagnostics.selected_profile, idx, &prof.label)
                        .on_hover_text(&prof.command);
                }
            });

        if ui
            .small_button(t("Run", "Ausführen"))
            .on_hover_text(t("Run selected build/test profile & parse errors", "Gewähltes Build-/Test-Profil starten & Fehler parsen"))
            .clicked()
        {
            if let Some(prof) = profiles.get(m.build_diagnostics.selected_profile) {
                m.build_diagnostics.start_build(ws_dir.clone(), prof.command.clone());
                m.status_message = format!("Profil gestartet: {} ({})", prof.label, prof.command);
            }
        }
        if !m.build_diagnostics.items.is_empty() && ui.small_button("Leeren").clicked() {
            m.build_diagnostics.items.clear();
        }
        ui.separator();
        if m.build_diagnostics.running {
            ui.label(RichText::new(t("Build running...", "Build läuft...")).color(Color32::from_rgb(229, 192, 123)).size(12.0));
        } else {
            ui.label(
                RichText::new(if is_en { format!("Errors: {}  |  Warnings: {}  |  LSP: {}", errs, warns, m.lsp.language) } else { format!("Fehler: {}  |  Warnungen: {}  |  LSP: {}", errs, warns, m.lsp.language) })
                    .color(theme.text_muted)
                    .size(12.0),
            );
        }
    });
    ui.separator();

    if m.build_diagnostics.items.is_empty() && m.lsp.diagnostics.is_empty() {
        ui.label(RichText::new(t("No problems detected.", "Keine Probleme erkannt.")).color(theme.text_muted));
        return;
    }

    let mut jump_target: Option<(std::path::PathBuf, usize)> = None;
    let mut explain_target: Option<String> = None;
    let ws = m.workspace_root.clone();

    egui::ScrollArea::vertical().id_salt("problems_list_scroll").show(ui, |ui| {
        for item in &m.build_diagnostics.items {
            let (sev_tag, color) = match item.severity {
                DiagnosticSeverity::Error => ("[ERR]", Color32::from_rgb(244, 135, 113)),
                DiagnosticSeverity::Warning => ("[WARN]", Color32::from_rgb(229, 192, 123)),
                DiagnosticSeverity::Info | DiagnosticSeverity::Hint => ("[INFO]", theme.text_muted),
            };
            let rel_display = ws
                .as_ref()
                .and_then(|root| item.file.strip_prefix(root).ok())
                .unwrap_or(&item.file)
                .display();
            let loc = match item.col {
                Some(c) => format!("{}:{}:{}", rel_display, item.line, c),
                None => format!("{}:{}", rel_display, item.line),
            };
            let code_part = item
                .code
                .as_deref()
                .map(|c| format!("[{}] ", c))
                .unwrap_or_default();
            let label = format!("{} {}{} — {}", sev_tag, code_part, item.message, loc);

            ui.horizontal(|ui| {
                if ui
                    .selectable_label(false, RichText::new(&label).color(color).size(12.0))
                    .on_hover_text(t("Click to open file at this line", "Klicken zum Öffnen der Datei an dieser Zeile"))
                    .clicked()
                {
                    jump_target = Some((item.file.clone(), item.line));
                }
                if ui
                    .small_button(t("Explain", "Erklären"))
                    .on_hover_text(t("Explain error simply in AI chat", "Fehler einfach im KI-Chat erklären lassen"))
                    .clicked()
                {
                    let tip = item
                        .suggestion
                        .as_deref()
                        .map(|s| format!(" Compiler-Tipp: {}", s))
                        .unwrap_or_default();
                    explain_target = Some(if is_en { format!("Explain this compiler error simply and clearly (root cause + how I can fix it myself): {} ({}).{}",
                        label, loc, tip
                    ) } else { format!("Erkläre mir diesen Compiler-Fehler einfach und verständlich (Ursache + wie ich ihn selbst beheben kann): {} ({}).{}",
                        label, loc, tip
                    ) });
                }
            });
            if let Some(hint) = &item.suggestion {
                ui.horizontal(|ui| {
                    ui.add_space(18.0);
                    ui.label(RichText::new(format!("Tipp: {}", hint)).color(theme.text_muted).size(11.5));
                });
            }
        }

        if !m.lsp.diagnostics.is_empty() {
            let mut clicked_diag: Option<String> = None;
            for diag in &m.lsp.diagnostics {
                if ui
                    .selectable_label(
                        false,
                        RichText::new(format!("[LSP] {}", diag))
                            .color(Color32::from_rgb(244, 135, 113))
                            .size(12.0),
                    )
                    .on_hover_text("LSP-Diagnose")
                    .clicked()
                {
                    clicked_diag = Some(diag.clone());
                }
            }
            if let Some(d) = clicked_diag {
                m.status_message = format!("LSP-Problem: {}", d);
            }
        }
    });

    if let Some((path, line)) = jump_target {
        let ctx = ui.ctx().clone();
        crate::controller::open_file_at_line(m, &ctx, &path, Some(line));
    }
    if let Some(prompt) = explain_target {
        crate::controller::send_agent_message(m, Some(prompt));
        m.status_message = t("AI explanation requested for compiler error.", "KI-Erklärung für Compiler-Fehler angefordert.").to_string();
    }
}

pub(super) fn render_output(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    m.build_diagnostics.poll();
    let theme = crate::ui::theme::current(ui.ctx());

    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("Status: {}", m.status_message)).color(theme.text_bright));
        if !m.build_diagnostics.last_command.is_empty() {
            ui.separator();
            let status_txt = if m.build_diagnostics.running {
                m.strings.tr("running...", "läuft...").to_string()
            } else {
                let code = m.build_diagnostics.exit_code.map(|c| c.to_string()).unwrap_or_else(|| "-".into());
                let dur = m.build_diagnostics.last_duration_ms.map(|ms| format!(" ({} ms)", ms)).unwrap_or_default();
                format!("Exit {}{}", code, dur)
            };
            ui.label(
                RichText::new(format!("$ {}  [{}]", m.build_diagnostics.last_command, status_txt))
                    .color(theme.text_muted)
                    .size(11.5),
            );
        }
    });
    ui.separator();

    egui::ScrollArea::vertical().id_salt("build_output_scroll").show(ui, |ui| {
        let out = if m.build_diagnostics.raw_output.is_empty() {
            "Noch keine Build-Ausgabe. Starte 'Build' oder 'Check / Test' im Probleme-Tab."
        } else {
            &m.build_diagnostics.raw_output
        };
        ui.label(RichText::new(out).monospace().size(11.5).color(theme.text_bright));
    });
}

pub(super) fn render_debug_console(ui: &mut egui::Ui) {
    ui.label(RichText::new("Keine aktive Debug-Sitzung.").color(crate::ui::theme::current(ui.ctx()).text_muted));
}
