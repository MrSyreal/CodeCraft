use std::path::PathBuf;
use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;

pub(super) fn render_references_tab(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
) {
    let pal = crate::ui::theme::current(ctx);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!(
                "{} ({})",
                m.strings.tr("References & Implementations", "Referenzen & Implementierungen"),
                m.lsp_references.len()
            ))
            .strong()
            .size(12.0)
            .color(pal.text_bright),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button("↻ LSP")
                .on_hover_text(m.strings.tr("Restart active LSP server", "Aktiven LSP-Server neu starten"))
                .clicked()
            {
                let lang = m
                    .tabs
                    .get(m.active_tab)
                    .and_then(|t| t.path.as_deref())
                    .map(|p| crate::completions::detect_language(None, Some(p), ""))
                    .unwrap_or_else(|| m.lsp.language.clone());
                let slug = crate::completions::language_slug(&lang);
                m.lsp.restart_server(slug);
                m.status_message = format!("LSP '{}' neu gestartet.", slug);
            }
            if !m.lsp_references.is_empty()
                && ui
                    .small_button(m.strings.tr("Clear", "Leeren"))
                    .clicked()
            {
                m.lsp_references.clear();
            }
        });
    });
    ui.separator();

    if m.lsp_references.is_empty() {
        ui.label(
            RichText::new(m.strings.tr(
                "No references loaded. Press Shift+F12 on a symbol in the editor.",
                "Keine Referenzen geladen. Drücke Shift+F12 auf einem Symbol im Editor.",
            ))
            .size(11.5)
            .color(pal.text_muted),
        );
        return;
    }

    let ws = m.workspace_root.clone();
    let mut jump: Option<(PathBuf, usize, usize)> = None;

    egui::ScrollArea::vertical()
        .id_salt("bottom_references_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for (path, ln, col) in &m.lsp_references {
                let shown = ws
                    .as_deref()
                    .and_then(|w| path.strip_prefix(w).ok())
                    .unwrap_or(path.as_path());
                let preview = std::fs::read_to_string(path)
                    .ok()
                    .and_then(|txt| txt.lines().nth(ln.saturating_sub(1)).map(|l| l.trim().to_string()))
                    .unwrap_or_default();
                let short_preview: String = preview.chars().take(90).collect();

                ui.horizontal(|ui| {
                    let loc = format!("{}:{}:{}", shown.display(), ln, col);
                    if ui
                        .selectable_label(
                            false,
                            RichText::new(loc).monospace().size(11.5).color(pal.accent),
                        )
                        .clicked()
                    {
                        jump = Some((path.clone(), *ln, *col));
                    }
                    if !short_preview.is_empty() {
                        ui.label(
                            RichText::new(short_preview)
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(185, 190, 198)),
                        );
                    }
                });
            }
        });

    if let Some((path, ln, col)) = jump {
        crate::controller::open_file_at_line(m, ctx, &path, Some(ln));
        m.pending_jump = Some((path, ln, col));
    }
}
