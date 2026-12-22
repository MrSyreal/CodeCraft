use eframe::egui::{self, Color32, Margin, Stroke};

use crate::completions::*;

use super::*;

const BG_POPUP: Color32 = Color32::from_rgb(37, 37, 38);
const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
const BORDER_POPUP: Color32 = Color32::from_rgb(69, 69, 69);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(212, 212, 212);
const TEXT_MUTED: Color32 = Color32::from_rgb(145, 145, 145);



/// Rendert das VS-Code-Autocomplete-Popup direkt unter dem Cursor im Code-Editor.
/// Gibt `true` zurück, wenn ein Vorschlag oder ein Auto-Close-Tag in `content` eingefügt wurde.
pub fn render_autocomplete(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    content: &mut String,
    lang: &str,
    enabled: bool,
    selected_idx: &mut usize,
    dismissed_prefix: &mut String,
    lsp_items: &[CompletionItem],
) -> bool {
    if !enabled || (!output.response.has_focus() && !output.response.lost_focus()) {
        return false;
    }

    let Some(primary_cursor) = output.cursor_range.map(|cr| cr.primary).or_else(|| {
        output
            .state
            .cursor
            .char_range()
            .map(|cr| output.galley.from_ccursor(cr.primary))
    }) else {
        return false;
    };

    let mut cursor_char = primary_cursor.ccursor.index;
    let typed_char: Option<char> = ctx.input(|i| {
        i.events.iter().rev().find_map(|ev| match ev {
            egui::Event::Text(t) if t.chars().count() == 1 => t.chars().next(),
            _ => None,
        })
    });

    // 1. Auto-Close-Tag bei '>' in HTML/JSX/TSX/Vue/Svelte/XML/Astro
    if typed_char == Some('>') && is_markup_lang(lang) {
        if let Some(new_pos) = try_auto_close_html_tag(content, cursor_char) {
            apply_cursor_and_focus(ctx, output, new_pos);
            *selected_idx = 0;
            dismissed_prefix.clear();
            return true;
        }
    }

    // 2. Commit-Zeichen (';', '(', '.', ',') direkt aus dem laufenden Tippfluss annehmen
    if let Some(ch) = typed_char {
        let is_commit = match ch {
            '(' | '.' | ',' => true,
            ';' => uses_semicolon(lang),
            _ => false,
        };
        if is_commit && cursor_char > 0 {
            let cur_byte = char_idx_to_byte_idx(content, cursor_char);
            let prev_byte = char_idx_to_byte_idx(content, cursor_char - 1);
            if content[prev_byte..cur_byte].starts_with(ch) {
                let before_ch = &content[..prev_byte];
                let word_start = find_word_start_byte(before_ch);
                let prev_prefix = &content[word_start..prev_byte];

                if prev_prefix.chars().count() >= 2 && dismissed_prefix != prev_prefix {
                    let items = get_completions(lang, content, prev_prefix, lsp_items);
                    let chosen = items.get(*selected_idx).or_else(|| items.first());
                    if let Some(item) = chosen {
                        if item
                            .label
                            .to_ascii_lowercase()
                            .starts_with(&prev_prefix.to_ascii_lowercase())
                        {
                            let mut replace_start = word_start;
                            if replace_start > 0
                                && content.as_bytes()[replace_start - 1] == b'<'
                                && item.insert_text.starts_with('<')
                            {
                                replace_start -= 1;
                            }
                            let replaced_chars = content[replace_start..cur_byte].chars().count();

                            let mut final_insert = item.insert_text.clone();
                            let mut cursor_back_offset = 0usize;
                            match ch {
                                ';' => {
                                    if !final_insert.ends_with(';') {
                                        final_insert.push(';');
                                    }
                                }
                                '(' => {
                                    if final_insert.ends_with("()") {
                                        cursor_back_offset = 1;
                                    } else if !final_insert.ends_with('(') {
                                        final_insert.push('(');
                                    }
                                }
                                '.' => {
                                    if !final_insert.ends_with('.') {
                                        final_insert.push('.');
                                    }
                                }
                                ',' => {
                                    if !final_insert.ends_with(',') {
                                        final_insert.push(',');
                                    }
                                }
                                _ => {}
                            }

                            let insert_chars = final_insert.chars().count();
                            content.replace_range(replace_start..cur_byte, &final_insert);

                            let new_char_idx = cursor_char
                                .saturating_sub(replaced_chars)
                                + insert_chars.saturating_sub(cursor_back_offset);
                            apply_cursor_and_focus(ctx, output, new_char_idx);

                            *selected_idx = 0;
                            if ch == '.' {
                                dismissed_prefix.clear();
                            } else {
                                *dismissed_prefix = final_insert;
                            }
                            return true;
                        }
                    }
                }
            }
        }
    }

    let tab_pressed = ctx.input(|i| i.key_pressed(egui::Key::Tab));
    if tab_pressed && cursor_char > 0 {
        let prev_byte = char_idx_to_byte_idx(content, cursor_char - 1);
        let cur_byte = char_idx_to_byte_idx(content, cursor_char);
        if &content[prev_byte..cur_byte] == "\t" {
            content.replace_range(prev_byte..cur_byte, "");
            cursor_char -= 1;
        }
    }
    let cursor_byte = char_idx_to_byte_idx(content, cursor_char);

    let before = &content[..cursor_byte];
    let word_start_byte = find_word_start_byte(before);
    let prefix = &content[word_start_byte..cursor_byte];

    let member_trigger = !lsp_items.is_empty()
        && (before.ends_with('.') || before.ends_with("::") || before.ends_with("->"));
    let tag_trigger = is_markup_lang(lang) && before.ends_with('<');
    let manual_trigger = ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Space));

    if manual_trigger || member_trigger || tag_trigger {
        dismissed_prefix.clear();
    }

    if prefix.is_empty() && !manual_trigger && !member_trigger && !tag_trigger {
        dismissed_prefix.clear();
        return false;
    }
    if !dismissed_prefix.is_empty()
        && dismissed_prefix == prefix
        && !manual_trigger
        && !member_trigger
        && !tag_trigger
    {
        return false;
    }

    let items = get_completions(lang, content, prefix, lsp_items);
    if items.is_empty() {
        return false;
    }

    if *selected_idx >= items.len() {
        *selected_idx = 0;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *dismissed_prefix = prefix.to_string();
        return false;
    }
    if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
        *selected_idx = (*selected_idx + 1) % items.len();
    }
    if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
        *selected_idx = if *selected_idx == 0 {
            items.len() - 1
        } else {
            *selected_idx - 1
        };
    }

    let mut accept_idx: Option<usize> = None;
    if tab_pressed {
        accept_idx = Some(*selected_idx);
    }

    let cursor_rect = output.galley.pos_from_cursor(&primary_cursor);
    let popup_pos = output.galley_pos + egui::vec2(cursor_rect.left(), cursor_rect.bottom() + 2.0);

    egui::Area::new(egui::Id::new("codecraft_editor_autocomplete"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(BG_POPUP)
                .stroke(Stroke::new(1.0_f32, BORDER_POPUP))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(Margin::same(4.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 4.0),
                    blur: 12.0,
                    spread: 1.0,
                    color: Color32::from_black_alpha(140),
                })
                .show(ui, |ui| {
                    ui.set_min_width(320.0);
                    egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                        for (idx, item) in items.iter().enumerate() {
                            let is_sel = idx == *selected_idx;
                            let (rect, resp) =
                                ui.allocate_exact_size(egui::vec2(330.0, 22.0), egui::Sense::click());
                            if ui.is_rect_visible(rect) {
                                if is_sel {
                                    ui.painter()
                                        .rect_filled(rect, egui::Rounding::same(2.0), BG_SELECT);
                                } else if resp.hovered() {
                                    ui.painter()
                                        .rect_filled(rect, egui::Rounding::same(2.0), BG_HOVER);
                                }
                                let (badge, bcol) = item.kind.badge();
                                ui.painter().text(
                                    egui::pos2(rect.left() + 6.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    badge,
                                    egui::FontId::monospace(10.5),
                                    bcol,
                                );
                                ui.painter().text(
                                    egui::pos2(rect.left() + 28.0, rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    &item.label,
                                    egui::FontId::monospace(12.0),
                                    if is_sel { Color32::WHITE } else { TEXT_BRIGHT },
                                );
                                ui.painter().text(
                                    egui::pos2(rect.right() - 8.0, rect.center().y),
                                    egui::Align2::RIGHT_CENTER,
                                    &item.detail,
                                    egui::FontId::proportional(10.5),
                                    if is_sel {
                                        Color32::from_rgb(200, 225, 255)
                                    } else {
                                        TEXT_MUTED
                                    },
                                );
                            }
                            if resp.hovered() {
                                *selected_idx = idx;
                            }
                            if resp.clicked() || resp.is_pointer_button_down_on() {
                                accept_idx = Some(idx);
                            }
                        }
                    });
                });
        });

    if let Some(idx) = accept_idx {
        if let Some(item) = items.get(idx) {
            let insert = item.insert_text.clone();
            let mut replace_start = word_start_byte;
            if replace_start > 0
                && content.as_bytes()[replace_start - 1] == b'<'
                && insert.starts_with('<')
            {
                replace_start -= 1;
            }
            let replaced_chars = content[replace_start..cursor_byte].chars().count();
            let insert_chars = insert.chars().count();
            content.replace_range(replace_start..cursor_byte, &insert);

            let new_char_idx = cursor_char.saturating_sub(replaced_chars) + insert_chars;
            apply_cursor_and_focus(ctx, output, new_char_idx);

            *selected_idx = 0;
            *dismissed_prefix = insert;
            return true;
        }
    }

    false
}
