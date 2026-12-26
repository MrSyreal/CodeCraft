use std::sync::mpsc::{channel, Receiver};
use std::thread;

use eframe::egui::{self, Color32, RichText};

use crate::model::CodeCraftModel;

#[derive(Default)]
pub struct InlineEditState {
    pub open: bool,
    pub tab_idx: usize,
    pub lang: String,
    pub byte_start: usize,
    pub byte_end: usize,
    pub original_snippet: String,
    pub instruction: String,
    pub busy: bool,
    pub proposal: Option<String>,
    pub error: Option<String>,
    pub rx: Option<Receiver<Result<String, String>>>,
}

pub(super) fn char_idx_to_byte(text: &str, char_idx: usize) -> usize {
    text.char_indices()
        .nth(char_idx)
        .map(|(b, _)| b)
        .unwrap_or(text.len())
}

pub(super) fn line_byte_range(text: &str, line_1based: usize) -> (usize, usize) {
    let target = line_1based.saturating_sub(1);
    let mut offset = 0usize;
    for (idx, seg) in text.split_inclusive('\n').enumerate() {
        let len = seg.len();
        if idx == target {
            let trimmed_len = seg.trim_end_matches(['\r', '\n']).len();
            return (offset, offset + trimmed_len);
        }
        offset += len;
    }
    (text.len(), text.len())
}

pub(crate) fn extract_inline_code(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find("```") {
        let after_open = &trimmed[start + 3..];
        let body = after_open
            .find('\n')
            .map(|i| &after_open[i + 1..])
            .unwrap_or(after_open);
        if let Some(end) = body.rfind("```") {
            return body[..end].trim_matches(['\r', '\n']).to_string();
        }
    }
    trimmed.to_string()
}

pub(crate) fn apply_inline_replacement(
    content: &str,
    byte_start: usize,
    byte_end: usize,
    replacement: &str,
) -> Option<String> {
    if byte_start > byte_end
        || byte_end > content.len()
        || !content.is_char_boundary(byte_start)
        || !content.is_char_boundary(byte_end)
    {
        return None;
    }
    let mut out = String::with_capacity(content.len() - (byte_end - byte_start) + replacement.len());
    out.push_str(&content[..byte_start]);
    out.push_str(replacement);
    out.push_str(&content[byte_end..]);
    Some(out)
}

pub(super) fn open_inline_edit(
    state: &mut InlineEditState,
    tab_idx: usize,
    lang: &str,
    content: &str,
    sel_char_range: Option<std::ops::Range<usize>>,
    cursor_line_1based: usize,
) {
    let (byte_start, byte_end) = match sel_char_range {
        Some(r) if r.start < r.end => (
            char_idx_to_byte(content, r.start),
            char_idx_to_byte(content, r.end),
        ),
        _ => line_byte_range(content, cursor_line_1based),
    };
    let snippet = content
        .get(byte_start..byte_end)
        .unwrap_or("")
        .to_string();

    *state = InlineEditState {
        open: true,
        tab_idx,
        lang: lang.to_string(),
        byte_start,
        byte_end,
        original_snippet: snippet,
        instruction: String::new(),
        busy: false,
        proposal: None,
        error: None,
        rx: None,
    };
}

fn start_inline_request(m: &mut CodeCraftModel) {
    let instr = m.inline_edit.instruction.trim().to_string();
    if instr.is_empty() || m.inline_edit.busy {
        return;
    }
    let Some(mut profile) = m.llm_profiles.get(m.active_llm_profile).cloned() else {
        m.inline_edit.error = Some("Kein aktives LLM-Profil ausgewählt.".into());
        return;
    };
    if profile.model.trim().is_empty() || profile.model == "auto" {
        if let Some(first_model) = m.available_models.first() {
            profile.model = first_model.clone();
        }
    }

    let lang = m.inline_edit.lang.clone();
    let snippet = m.inline_edit.original_snippet.clone();
    let messages = vec![
        crate::llm::ChatMessage {
            role: "system".into(),
            content: "Du bist ein präziser Inline-Code-Editor. Gib AUSSCHLIESSLICH den fertigen Ersatz-Code zurück — ohne Erklärungen, ohne Einleitung und ohne Markdown-Fences.".into(),
        },
        crate::llm::ChatMessage {
            role: "user".into(),
            content: format!(
                "Sprache: {}\nAufgabe: {}\n\nAktueller Code:\n{}",
                lang, instr, snippet
            ),
        },
    ];

    let (tx, rx) = channel();
    m.inline_edit.rx = Some(rx);
    m.inline_edit.busy = true;
    m.inline_edit.error = None;
    m.inline_edit.proposal = None;

    thread::spawn(move || {
        let res = crate::llm::send_chat_request(&profile, &messages)
            .map(|raw| extract_inline_code(&raw));
        let _ = tx.send(res);
    });
}

pub(super) fn render_inline_edit_overlay(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.inline_edit.open {
        return;
    }

    // Hintergrund-Antwort pollen
    let mut incoming: Option<Result<String, String>> = None;
    let mut disconnected = false;
    if let Some(rx) = &m.inline_edit.rx {
        match rx.try_recv() {
            Ok(res) => incoming = Some(res),
            Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint(),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => disconnected = true,
        }
    }
    if let Some(res) = incoming {
        m.inline_edit.busy = false;
        m.inline_edit.rx = None;
        match res {
            Ok(code) => m.inline_edit.proposal = Some(code),
            Err(e) => m.inline_edit.error = Some(e),
        }
    } else if disconnected {
        m.inline_edit.busy = false;
        m.inline_edit.rx = None;
    }

    let mut open = true;
    let mut do_submit = false;
    let mut do_apply = false;
    let mut do_close = false;

    egui::Window::new(m.strings.tr("Inline Edit (Ctrl+K)", "Inline-Edit (Strg+K)"))
        .collapsible(false)
        .default_width(520.0)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 88.0])
        .open(&mut open)
        .show(ctx, |ui| {
            let preview_orig: String = m.inline_edit.original_snippet.chars().take(240).collect();
            ui.label(
                RichText::new(format!("Auswahl ({}):", m.inline_edit.lang))
                    .size(11.0)
                    .color(crate::ui::theme::current(ui.ctx()).text_muted),
            );
            egui::Frame::none()
                .fill(Color32::from_rgb(28, 30, 34))
                .inner_margin(egui::Margin::same(6.0))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(if preview_orig.is_empty() {
                            "(leere Zeile — neuer Code wird eingefügt)"
                        } else {
                            preview_orig.as_str()
                        })
                        .monospace()
                        .size(11.5)
                        .color(Color32::from_rgb(185, 195, 205)),
                    );
                });

            ui.add_space(6.0);
            let resp = ui.add_sized(
                [ui.available_width(), 24.0],
                egui::TextEdit::singleline(&mut m.inline_edit.instruction)
                    .hint_text(m.strings.tr(
                        "Describe the change (e.g. add error handling)…",
                        "Änderung beschreiben (z. B. Fehlerbehandlung ergänzen)…",
                    )),
            );
            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && !m.inline_edit.busy {
                do_submit = true;
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                do_close = true;
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        !m.inline_edit.busy && !m.inline_edit.instruction.trim().is_empty(),
                        egui::Button::new(m.strings.tr("✦ Generate", "✦ Generieren")),
                    )
                    .clicked()
                {
                    do_submit = true;
                }
                if m.inline_edit.busy {
                    ui.spinner();
                    ui.label(RichText::new("Generiere…").size(11.5));
                }
                if ui.button(m.strings.tr("Cancel", "Abbrechen")).clicked() {
                    do_close = true;
                }
            });

            if let Some(err) = &m.inline_edit.error {
                ui.add_space(4.0);
                ui.label(RichText::new(err).color(Color32::from_rgb(240, 120, 110)).size(11.5));
            }

            if let Some(prop) = &m.inline_edit.proposal {
                ui.add_space(6.0);
                ui.separator();
                ui.label(
                    RichText::new(m.strings.tr("Proposed replacement:", "Vorgeschlagene Änderung:"))
                        .size(11.0)
                        .strong()
                        .color(Color32::from_rgb(130, 210, 145)),
                );
                egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                    egui::Frame::none()
                        .fill(Color32::from_rgb(24, 38, 30))
                        .inner_margin(egui::Margin::same(6.0))
                        .show(ui, |ui| {
                            ui.label(RichText::new(prop).monospace().size(11.5).color(Color32::WHITE));
                        });
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(m.strings.tr("✓ Apply (Undo via Ctrl+Z)", "✓ Übernehmen (Undo per Strg+Z)"))
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(46, 125, 92)),
                        )
                        .clicked()
                    {
                        do_apply = true;
                    }
                    if ui.button(m.strings.tr("Discard", "Verwerfen")).clicked() {
                        do_close = true;
                    }
                });
            }
        });

    if do_submit {
        start_inline_request(m);
    } else if do_apply {
        if let Some(replacement) = m.inline_edit.proposal.clone() {
            let t_idx = m.inline_edit.tab_idx;
            if let Some(tab) = m.tabs.get_mut(t_idx) {
                if let Some(updated) = apply_inline_replacement(
                    &tab.content,
                    m.inline_edit.byte_start,
                    m.inline_edit.byte_end,
                    &replacement,
                ) {
                    m.undo_stack.push(tab.content.clone());
                    if m.undo_stack.len() > 100 {
                        m.undo_stack.remove(0);
                    }
                    m.redo_stack.clear();
                    tab.content = updated;
                    tab.sync_rope();
                    tab.dirty = true;
                    m.status_message = "Inline-Edit (Strg+K) übernommen (Undo via Strg+Z).".into();
                } else {
                    m.status_message = "Inline-Edit: Textbereich hat sich zwischenzeitlich geändert.".into();
                }
            }
        }
        m.inline_edit.open = false;
    } else if do_close || !open {
        m.inline_edit.open = false;
        m.inline_edit.busy = false;
        m.inline_edit.rx = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_code_from_markdown_fence_or_plain() {
        assert_eq!(extract_inline_code("```rust\nlet x = 1;\n```"), "let x = 1;");
        assert_eq!(extract_inline_code("Hier:\n```\nfoo()\n```\nFertig"), "foo()");
        assert_eq!(extract_inline_code("  bar();  "), "bar();");
    }

    #[test]
    fn replaces_exact_unicode_byte_range() {
        let src = "let ä = 1;\nlet b = 2;\n";
        let (s, e) = line_byte_range(src, 1);
        let out = apply_inline_replacement(src, s, e, "let ä = 42;").unwrap();
        assert_eq!(out, "let ä = 42;\nlet b = 2;\n");
    }
}
