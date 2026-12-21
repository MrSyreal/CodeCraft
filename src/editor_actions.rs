use eframe::egui::{self, Color32, Margin, Stroke};
use crate::completions::language_slug;

fn char_to_byte(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

fn byte_to_char(s: &str, byte_idx: usize) -> usize {
    s[..byte_idx.min(s.len())].chars().count()
}

fn set_cursor(ctx: &egui::Context, output: &egui::text_edit::TextEditOutput, new_char_idx: usize) {
    let mut state = output.state.clone();
    let cc = egui::text::CCursor::new(new_char_idx);
    state.cursor.set_char_range(Some(egui::text::CCursorRange::one(cc)));
    state.store(ctx, output.response.id);
    ctx.memory_mut(|m| m.request_focus(output.response.id));
    ctx.request_repaint();
}

fn line_bounds_bytes(content: &str, cursor_byte: usize) -> (usize, usize) {
    let start = content[..cursor_byte].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let end = content[cursor_byte..]
        .find('\n')
        .map(|i| cursor_byte + i)
        .unwrap_or(content.len());
    (start, end)
}

fn comment_prefix(lang: &str) -> (&'static str, &'static str) {
    match language_slug(lang) {
        "python" | "bash" | "zsh" | "fish" | "ruby" | "perl" | "yaml" | "toml" | "dockerfile"
        | "makefile" | "cmake" | "r" | "julia" | "nim" | "crystal" | "elixir" | "gdscript"
        | "tcl" | "awk" | "nix" | "terraform" | "nginx" | "gitignore" | "dotenv" | "ini"
        | "powershell" => ("# ", ""),
        "sql" | "plsql" | "lua" | "haskell" | "elm" | "vhdl" => ("-- ", ""),
        "html" | "xml" | "vue" | "svelte" | "astro" | "markdown" => ("<!-- ", " -->"),
        "css" | "scss" | "sass" | "less" => ("/* ", " */"),
        "latex" | "matlab" | "erlang" => ("% ", ""),
        "lisp" | "clojure" | "asm" | "wat" => ("; ", ""),
        "vim" => ("\" ", ""),
        "batch" => ("REM ", ""),
        "fortran" => ("! ", ""),
        "vb" => ("' ", ""),
        _ => ("// ", ""),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum PendingLineShortcut {
    #[default]
    ToggleComment,
    MoveUp,
    MoveDown,
    DuplicateDown,
    DeleteLine,
}

fn shortcut_storage_id() -> egui::Id {
    egui::Id::new("codecraft_pending_line_shortcut")
}

/// Fängt die 5 VS-Code-Zeilen-Shortcuts VOR TextEdit::show ab, damit egui sie nicht wegkonsumiert.
pub fn capture_line_shortcuts(ctx: &egui::Context) {
    let mut found: Option<PendingLineShortcut> = None;
    ctx.input_mut(|i| {
        let m = i.modifiers;
        if m.command && !m.alt && !m.shift && i.consume_key(egui::Modifiers::COMMAND, egui::Key::Slash) {
            found = Some(PendingLineShortcut::ToggleComment);
        } else if m.alt && !m.shift && !m.command && i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowUp) {
            found = Some(PendingLineShortcut::MoveUp);
        } else if m.alt && !m.shift && !m.command && i.consume_key(egui::Modifiers::ALT, egui::Key::ArrowDown) {
            found = Some(PendingLineShortcut::MoveDown);
        } else if m.alt && m.shift && !m.command && i.consume_key(egui::Modifiers::ALT | egui::Modifiers::SHIFT, egui::Key::ArrowDown) {
            found = Some(PendingLineShortcut::DuplicateDown);
        } else if m.command && m.shift && !m.alt && i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::K) {
            found = Some(PendingLineShortcut::DeleteLine);
        }
    });
    if let Some(sc) = found {
        ctx.data_mut(|d| d.insert_temp(shortcut_storage_id(), sc));
    }
}

/// Führt Auto-Pairs, Smart-Indent und VS-Code-Zeilen-Shortcuts aus.
/// Gibt `true` zurück, wenn `content` verändert wurde.
pub fn handle_editor_enhancements(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    content: &mut String,
    lang: &str,
) -> bool {
    if !output.response.has_focus() {
        return false;
    }
    let Some(cr) = output.cursor_range else {
        return false;
    };
    let cursor_char = cr.primary.ccursor.index;
    let cursor_byte = char_to_byte(content, cursor_char);

    // --- 1. VS-Code-Zeilen-Shortcuts (aus Pre-Capture oder direktem Input) ---
    let pending: Option<PendingLineShortcut> =
        ctx.data_mut(|d| d.remove_temp(shortcut_storage_id()));
    let (mut ctrl_slash, mut alt_up, mut alt_down, mut shift_alt_down, mut ctrl_shift_k) =
        match pending {
            Some(PendingLineShortcut::ToggleComment) => (true, false, false, false, false),
            Some(PendingLineShortcut::MoveUp) => (false, true, false, false, false),
            Some(PendingLineShortcut::MoveDown) => (false, false, true, false, false),
            Some(PendingLineShortcut::DuplicateDown) => (false, false, false, true, false),
            Some(PendingLineShortcut::DeleteLine) => (false, false, false, false, true),
            None => (false, false, false, false, false),
        };
    if pending.is_none() {
        ctx.input(|i| {
            ctrl_slash = i.modifiers.command && !i.modifiers.alt && i.key_pressed(egui::Key::Slash);
            alt_up = i.modifiers.alt && !i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowUp);
            alt_down = i.modifiers.alt && !i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowDown);
            shift_alt_down = i.modifiers.alt && i.modifiers.shift && !i.modifiers.command && i.key_pressed(egui::Key::ArrowDown);
            ctrl_shift_k = i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::K);
        });
    }

    // Strg+/: Zeile aus-/einkommentieren
    if ctrl_slash {
        let (ls, le) = line_bounds_bytes(content, cursor_byte);
        let line = content[ls..le].to_string();
        let indent_len = line.len() - line.trim_start_matches([' ', '\t']).len();
        let (pre, suf) = comment_prefix(lang);
        let pre_trim = pre.trim_end();
        let trimmed = &line[indent_len..];

        let new_line = if trimmed.starts_with(pre) && (suf.is_empty() || trimmed.ends_with(suf)) {
            let inner = &trimmed[pre.len()..trimmed.len() - suf.len()];
            format!("{}{}", &line[..indent_len], inner)
        } else if trimmed.starts_with(pre_trim) && (suf.is_empty() || trimmed.ends_with(suf.trim())) {
            let s_len = if suf.is_empty() { 0 } else { suf.trim().len() };
            let inner = &trimmed[pre_trim.len()..trimmed.len() - s_len];
            format!("{}{}", &line[..indent_len], inner.strip_prefix(' ').unwrap_or(inner))
        } else {
            format!("{}{}{}{}", &line[..indent_len], pre, trimmed, suf)
        };
        let diff_chars = new_line.chars().count() as isize - line.chars().count() as isize;
        content.replace_range(ls..le, &new_line);
        let next_pos = (cursor_char as isize + diff_chars).max(0) as usize;
        set_cursor(ctx, output, next_pos);
        return true;
    }

    // Shift+Alt+↓: Aktuelle Zeile duplizieren
    if shift_alt_down {
        let (ls, le) = line_bounds_bytes(content, cursor_byte);
        let line = content[ls..le].to_string();
        let col_offset = content[ls..cursor_byte].chars().count();
        let inserted = format!("\n{}", line);
        content.insert_str(le, &inserted);
        let new_char = byte_to_char(content, le) + 1 + col_offset;
        set_cursor(ctx, output, new_char);
        return true;
    }

    // Strg+Shift+K: Aktuelle Zeile löschen
    if ctrl_shift_k {
        let (ls, le) = line_bounds_bytes(content, cursor_byte);
        let del_start = if le < content.len() { ls } else { ls.saturating_sub(1) };
        let del_end = if le < content.len() { le + 1 } else { le };
        content.replace_range(del_start..del_end, "");
        set_cursor(ctx, output, byte_to_char(content, del_start));
        return true;
    }

    // Alt+↑: Zeile nach oben verschieben
    if alt_up {
        let (ls, le) = line_bounds_bytes(content, cursor_byte);
        if ls > 0 {
            let prev_end = ls - 1;
            let prev_start = content[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
            let col_offset = content[ls..cursor_byte].chars().count();
            let cur_line = content[ls..le].to_string();
            let prev_line = content[prev_start..prev_end].to_string();
            let swapped = format!("{}\n{}", cur_line, prev_line);
            content.replace_range(prev_start..le, &swapped);
            set_cursor(ctx, output, byte_to_char(content, prev_start) + col_offset);
            return true;
        }
    }

    // Alt+↓: Zeile nach unten verschieben
    if alt_down {
        let (ls, le) = line_bounds_bytes(content, cursor_byte);
        if le < content.len() {
            let next_start = le + 1;
            let next_end = content[next_start..]
                .find('\n')
                .map(|i| next_start + i)
                .unwrap_or(content.len());
            let col_offset = content[ls..cursor_byte].chars().count();
            let cur_line = content[ls..le].to_string();
            let next_line = content[next_start..next_end].to_string();
            let swapped = format!("{}\n{}", next_line, cur_line);
            content.replace_range(ls..next_end, &swapped);
            let new_cur_start = ls + next_line.len() + 1;
            set_cursor(ctx, output, byte_to_char(content, new_cur_start) + col_offset);
            return true;
        }
    }

    // --- 2. Smart-Indent bei Enter ---
    let enter_pressed = ctx.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.any());
    if enter_pressed && cursor_byte > 0 && content.as_bytes()[cursor_byte - 1] == b'\n' {
        let prev_line_end = cursor_byte - 1;
        let prev_line_start = content[..prev_line_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let prev_line = &content[prev_line_start..prev_line_end];
        let indent: String = prev_line.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let prev_trim = prev_line.trim_end();
        let next_ch = content[cursor_byte..].chars().next();

        let opens_block = prev_trim.ends_with('{') || prev_trim.ends_with(':') || prev_trim.ends_with('(') || prev_trim.ends_with('[');
        if prev_trim.ends_with('{') && next_ch == Some('}') {
            let insert = format!("{}    \n{}", indent, indent);
            let new_cursor_char = cursor_char + indent.chars().count() + 4;
            content.insert_str(cursor_byte, &insert);
            set_cursor(ctx, output, new_cursor_char);
            return true;
        } else if opens_block {
            let insert = format!("{}    ", indent);
            let new_cursor_char = cursor_char + insert.chars().count();
            content.insert_str(cursor_byte, &insert);
            set_cursor(ctx, output, new_cursor_char);
            return true;
        } else if !indent.is_empty() {
            let new_cursor_char = cursor_char + indent.chars().count();
            content.insert_str(cursor_byte, &indent);
            set_cursor(ctx, output, new_cursor_char);
            return true;
        }
    }

    // --- 3. Auto-Pairs & Über-Tippen schließender Klammern ---
    let typed_char: Option<char> = ctx.input(|i| {
        i.events.iter().rev().find_map(|ev| match ev {
            egui::Event::Text(t) if t.chars().count() == 1 => t.chars().next(),
            _ => None,
        })
    });

    if let Some(ch) = typed_char {
        if cursor_byte > 0 {
            let prev_byte = char_to_byte(content, cursor_char.saturating_sub(1));
            if content[prev_byte..cursor_byte].starts_with(ch) {
                let next_ch = content[cursor_byte..].chars().next();

                // Schließendes Zeichen übertippen statt doppelt einfügen
                if matches!(ch, ')' | ']' | '}' | '"' | '\'') && next_ch == Some(ch) {
                    let next_end = cursor_byte + ch.len_utf8();
                    content.replace_range(cursor_byte..next_end, "");
                    set_cursor(ctx, output, cursor_char);
                    return true;
                }

                // Öffnendes Zeichen automatisch paaren (wenn danach kein Bezeichner steht)
                let next_is_ident = next_ch
                    .map(|c| c.is_alphanumeric() || c == '_')
                    .unwrap_or(false);
                if !next_is_ident {
                    let closing = match ch {
                        '(' => Some(')'),
                        '[' => Some(']'),
                        '{' => Some('}'),
                        '"' => Some('"'),
                        '\'' => Some('\''),
                        _ => None,
                    };
                    if let Some(cl) = closing {
                        // Bei Quotes nicht paaren, wenn direkt davor ein Buchstabe steht (z.B. don't)
                        let prev_is_ident = if prev_byte > 0 {
                            content[..prev_byte]
                                .chars()
                                .next_back()
                                .map(|c| c.is_alphanumeric() || c == '_')
                                .unwrap_or(false)
                        } else {
                            false
                        };
                        if !(matches!(ch, '"' | '\'') && prev_is_ident) {
                            content.insert(cursor_byte, cl);
                            set_cursor(ctx, output, cursor_char);
                            return true;
                        }
                    }
                }
            }
        }
    }

    false
}

/// Rendert Inline Error Lens direkt rechts am Zeilenende im Code-Editor.
pub fn render_inline_error_lens(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    diags: &[(usize, u64, String)],
) {
    if diags.is_empty() {
        return;
    }
    let painter = ui.painter().with_clip_rect(output.response.rect);
    let mut rendered_lines = std::collections::HashSet::new();

    for (line_1based, severity, msg) in diags {
        if *line_1based == 0 || !rendered_lines.insert(*line_1based) {
            continue;
        }
        let Some(row) = output.galley.rows.get(line_1based - 1) else {
            continue;
        };
        let (col, bg, icon) = match severity {
            1 => (
                Color32::from_rgb(244, 135, 113),
                Color32::from_rgba_unmultiplied(180, 40, 40, 38),
                "●",
            ),
            2 => (
                Color32::from_rgb(220, 185, 100),
                Color32::from_rgba_unmultiplied(180, 140, 30, 32),
                "▲",
            ),
            _ => (
                Color32::from_rgb(130, 185, 240),
                Color32::from_rgba_unmultiplied(40, 110, 180, 28),
                "ℹ",
            ),
        };
        let short_msg: String = msg.chars().take(78).collect();
        let text = format!(" {} {} ", icon, short_msg);
        let pos = output.galley_pos + egui::vec2(row.rect.right() + 18.0, row.rect.center().y);
        let font = egui::FontId::proportional(11.5);
        let galley = ui.fonts(|f| f.layout_no_wrap(text, font, col));
        let pill_rect = egui::Rect::from_min_size(
            egui::pos2(pos.x - 4.0, row.rect.top() + output.galley_pos.y),
            egui::vec2(galley.size().x + 8.0, row.rect.height()),
        );
        painter.rect_filled(pill_rect, egui::Rounding::same(3.0), bg);
        painter.galley(egui::pos2(pos.x, pos.y - galley.size().y * 0.5), galley, col);
    }
}

/// Rendert das schwebende LSP-Hover-Tooltip (Auslöser: Alt+K am Cursor).
pub fn render_hover_popup(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    hover_text: Option<&str>,
) {
    let Some(text) = hover_text else {
        return;
    };
    if text.trim().is_empty() {
        return;
    }
    let Some(cr) = output.cursor_range else {
        return;
    };
    let cursor_rect = output.galley.pos_from_cursor(&cr.primary);
    let pos = output.galley_pos + egui::vec2(cursor_rect.left(), (cursor_rect.top() - 8.0).max(4.0));

    egui::Area::new(egui::Id::new("codecraft_lsp_hover_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pos)
        .pivot(egui::Align2::LEFT_BOTTOM)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(Color32::from_rgb(37, 37, 38))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgb(75, 75, 80)))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(Margin::symmetric(10.0, 7.0))
                .show(ui, |ui| {
                    ui.set_max_width(480.0);
                    ui.label(
                        egui::RichText::new(text)
                            .monospace()
                            .size(11.5)
                            .color(Color32::from_rgb(220, 220, 220)),
                    );
                });
        });
}
