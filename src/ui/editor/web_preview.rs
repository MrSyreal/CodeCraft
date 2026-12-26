use eframe::egui::{self, Color32, RichText};
use crate::model::CodeCraftModel;

use super::*;

#[allow(unused_variables)]
pub(super) fn render_split_preview(ui: &mut egui::Ui, m: &mut CodeCraftModel, active_idx: usize, fname: &str) {
    #[allow(unused_mut, unused_variables)]
    let mut layouter = |ui: &egui::Ui, string: &str, wrap_width: f32| {
        let mut job = crate::highlight::highlight_to_layout_job(string, fname, 13.5);
        job.wrap.max_width = wrap_width;
        ui.fonts(|f| f.layout_job(job))
    };
                                let tab = &mut m.tabs[active_idx];
                                ui.columns(2, |cols| {
                                    egui::ScrollArea::both().id_salt("split_code").show(&mut cols[0], |ui| {
                                        let avail_sz = ui.available_size();
                                        let te_output = egui::TextEdit::multiline(&mut tab.content)
                                            .desired_width(avail_sz.x)
                                            .min_size(avail_sz)
                                            .font(egui::FontId::monospace(13.5))
                                            .frame(false)
                                            .code_editor()
                                            .layouter(&mut layouter)
                                            .show(ui);
                                        if let Some(cr) = te_output.cursor_range {
                                            let (ln, col) = crate::completions::cursor_line_col(&tab.content, cr.primary.ccursor.index);
                                            m.editor_cursor_line = ln;
                                            m.editor_cursor_col = col;
                                            let c1 = cr.primary.ccursor.index;
                                            let c2 = cr.secondary.ccursor.index;
                                            if c1 != c2 {
                                                let (s, e) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
                                                m.editor_selected_text = tab.content.chars().skip(s).take(e - s).collect();
                                            } else if te_output.response.has_focus() {
                                                m.editor_selected_text.clear();
                                            }
                                        }
                                        let ac_lang = crate::completions::detect_language(
                                            m.status_language_override.as_deref(),
                                            tab.path.as_deref(),
                                            &tab.title,
                                        );
                                        let lsp_items = if m.status_autocomplete && te_output.response.has_focus() {
                                            m.lsp.sync_and_complete(
                                                ui.ctx(),
                                                &ac_lang,
                                                m.workspace_root.as_deref(),
                                                tab.path.as_deref(),
                                                &tab.content,
                                                m.editor_cursor_line,
                                                m.editor_cursor_col,
                                                true,
                                            )
                                        } else {
                                            Vec::new()
                                        };
                                        if crate::completions::render_autocomplete(
                                            ui.ctx(),
                                            &te_output,
                                            &mut tab.content,
                                            &ac_lang,
                                            m.status_autocomplete,
                                            &mut m.autocomplete_selected,
                                            &mut m.autocomplete_dismissed_prefix,
                                            &lsp_items,
                                        ) {
                                                                                        tab.dirty = true;
                                        }
                                        if crate::editor_actions::handle_editor_enhancements(
                                            ui.ctx(),
                                            &te_output,
                                            &mut tab.content,
                                            &ac_lang,
                                        ) {
                                            
                                            tab.dirty = true;
                                        }
                                        let inline_diags = m.lsp.diagnostics_for_file(tab.path.as_deref());
                                        crate::editor_actions::render_inline_error_lens(ui, &te_output, &inline_diags);
                                        let r = te_output.response;
                                        if r.changed() {
                                            tab.sync_rope();
                                        }
                                    });
                                    egui::ScrollArea::vertical().id_salt("split_prev").show(&mut cols[1], |ui| {
                                        ui.label(RichText::new("Live-Vorschau (Text-Extrakt)").color(ACCENT_BLUE).strong());
                                        ui.separator();
                                        let mut in_tag = false;
                                        let mut plain = String::new();
                                    for ch in tab.content.chars() {
                                            match ch {
                                                '<' => in_tag = true,
                                                '>' => { in_tag = false; plain.push(' '); }
                                                _ if !in_tag => plain.push(ch),
                                                _ => {}
                                            }
                                        }
                                        ui.label(RichText::new(plain.trim()).size(18.0).color(Color32::WHITE));
                                    });
                                });
                            
}

#[allow(unused_variables)]
pub(super) fn render_full_preview(ui: &mut egui::Ui, m: &mut CodeCraftModel, active_idx: usize) {
                                egui::ScrollArea::vertical().id_salt("full_prev").show(ui, |ui| {
                                    ui.label(RichText::new(m.strings.tr("Preview (use 'Open in Browser' for CSS/JS)", "Vorschau (für CSS/JS 'Im Browser öffnen' nutzen)")).color(TEXT_MUTED).size(11.5));
                                    ui.separator();
                                    let mut in_tag = false;
                                    let mut plain = String::new();
                                    let tab = &m.tabs[active_idx];
                                    for ch in tab.content.chars() {
                                        match ch {
                                            '<' => in_tag = true,
                                            '>' => { in_tag = false; plain.push(' '); }
                                            _ if !in_tag => plain.push(ch),
                                            _ => {}
                                        }
                                    }
                                    ui.label(RichText::new(plain.trim()).size(22.0).color(Color32::WHITE));
                                });
                            
}
