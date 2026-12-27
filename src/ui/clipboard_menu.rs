use eframe::egui;

fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices()
        .nth(char_idx)
        .map(|(i, _)| i)
        .unwrap_or(s.len())
}

/// Liest Text aus der System-Zwischenablage ohne zusätzliche Crate-Abhängigkeiten.
pub fn read_clipboard_text() -> Option<String> {
    #[cfg(target_os = "linux")]
    let candidates: &[(&str, &[&str])] = &[
        ("wl-paste", &["--no-newline"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["-ob"]),
    ];
    #[cfg(target_os = "macos")]
    let candidates: &[(&str, &[&str])] = &[("pbpaste", &[])];
    #[cfg(target_os = "windows")]
    let candidates: &[(&str, &[&str])] = &[
        ("powershell", &["-NoProfile", "-Command", "Get-Clipboard -Raw"]),
    ];
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    let candidates: &[(&str, &[&str])] = &[];

    for (cmd, args) in candidates {
        if let Ok(out) = std::process::Command::new(cmd).args(*args).output() {
            if out.status.success() {
                if let Ok(txt) = String::from_utf8(out.stdout) {
                    if !txt.is_empty() {
                        return Some(txt);
                    }
                }
            }
        }
    }
    None
}

/// Hängt ein klassisches Rechtsklick-Kontextmenü (Ausschneiden, Kopieren, Einfügen,
/// Alles auswählen, Leeren) auswahlbewusst an jedes egui::TextEdit.
pub fn attach_text_edit_context_menu(resp: &egui::Response, text: &mut String, is_en: bool) {
    let id = resp.id;
    let ctx = resp.ctx.clone();

    resp.context_menu(|ui| {
        ui.set_min_width(175.0_f32);

        let selection = egui::text_edit::TextEditState::load(&ctx, id)
            .and_then(|st| st.cursor.char_range())
            .map(|r| {
                let a = r.primary.index.min(r.secondary.index);
                let b = r.primary.index.max(r.secondary.index);
                (a, b)
            });

        let has_sel = selection.map(|(a, b)| b > a).unwrap_or(false);
        let has_text = !text.is_empty();

        // Ausschneiden
        if ui
            .add_enabled(has_text, egui::Button::new(if is_en { "Cut" } else { "Ausschneiden" }))
            .clicked()
        {
            if let Some((a, b)) = selection.filter(|(a, b)| b > a) {
                let ba = char_to_byte_idx(text, a);
                let bb = char_to_byte_idx(text, b);
                ctx.copy_text(text[ba..bb].to_string());
                text.replace_range(ba..bb, "");
                if let Some(mut st) = egui::text_edit::TextEditState::load(&ctx, id) {
                    let c = egui::text::CCursor::new(a);
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                    st.store(&ctx, id);
                }
            } else {
                ctx.copy_text(text.clone());
                text.clear();
            }
            ui.close_menu();
        }

        // Kopieren
        if ui
            .add_enabled(has_text, egui::Button::new(if is_en { "Copy" } else { "Kopieren" }))
            .clicked()
        {
            if let Some((a, b)) = selection.filter(|(a, b)| b > a) {
                let ba = char_to_byte_idx(text, a);
                let bb = char_to_byte_idx(text, b);
                ctx.copy_text(text[ba..bb].to_string());
            } else {
                ctx.copy_text(text.clone());
            }
            ui.close_menu();
        }

        // Einfügen
        if ui.button(if is_en { "Paste" } else { "Einfügen" }).clicked() {
            if let Some(clip) = read_clipboard_text() {
                let pasted_chars = clip.chars().count();
                let new_cursor = if let Some((a, b)) = selection {
                    let ba = char_to_byte_idx(text, a);
                    let bb = char_to_byte_idx(text, b);
                    text.replace_range(ba..bb, &clip);
                    a + pasted_chars
                } else {
                    text.push_str(&clip);
                    text.chars().count()
                };
                if let Some(mut st) = egui::text_edit::TextEditState::load(&ctx, id) {
                    let c = egui::text::CCursor::new(new_cursor);
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::one(c)));
                    st.store(&ctx, id);
                }
                ctx.memory_mut(|mem| mem.request_focus(id));
            }
            ui.close_menu();
        }

        ui.separator();

        // Alles auswählen
        if ui
            .add_enabled(has_text, egui::Button::new(if is_en { "Select All" } else { "Alles auswählen" }))
            .clicked()
        {
            let total_chars = text.chars().count();
            let mut st = egui::text_edit::TextEditState::load(&ctx, id).unwrap_or_default();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(total_chars),
            )));
            st.store(&ctx, id);
            ctx.memory_mut(|mem| mem.request_focus(id));
            ui.close_menu();
        }

        // Leeren
        if ui
            .add_enabled(
                has_text || has_sel,
                egui::Button::new(if is_en { "Clear" } else { "Leeren" }),
            )
            .clicked()
        {
            text.clear();
            ui.close_menu();
        }
    });
}
