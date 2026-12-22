use crate::model::CodeCraftModel;
use eframe::egui;


use super::*;

pub fn edit_emmet_expand(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (_, ec) = get_editor_char_range(ctx, id, &old);
    let eb = char_to_byte_idx(&old, ec);
    let before = &old[..eb];
    let token_start = before
        .rfind(|c: char| c.is_whitespace() || c == '(' || c == '{')
        .map(|i| i + 1)
        .unwrap_or(0);
    let abbr = &before[token_start..];
    if abbr.is_empty() {
        return;
    }

    let expanded = if abbr == "!" {
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"UTF-8\">\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n  <title>Document</title>\n</head>\n<body>\n  \n</body>\n</html>".to_string()
    } else if let Some((parent, child_part)) = abbr.split_once('>') {
        let (child, count) = if let Some((c, n)) = child_part.split_once('*') {
            (c, n.parse::<usize>().unwrap_or(1).clamp(1, 20))
        } else {
            (child_part, 1)
        };
        let items: String = (0..count).map(|_| format!("  <{0}></{0}>\n", child)).collect();
        format!("<{0}>\n{1}</{0}>", parent, items)
    } else if let Some((tag, cls)) = abbr.split_once('.') {
        let t = if tag.is_empty() { "div" } else { tag };
        format!("<{} class=\"{}\"></{}>", t, cls.replace('.', " "), t)
    } else if let Some((tag, eid)) = abbr.split_once('#') {
        let t = if tag.is_empty() { "div" } else { tag };
        format!("<{} id=\"{}\"></{}>", t, eid, t)
    } else if abbr.chars().all(|c| c.is_ascii_alphanumeric()) {
        format!("<{0}></{0}>", abbr)
    } else {
        return;
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(token_start..eb, &expanded);
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, token_start + expanded.len());
    set_editor_char_range(ctx, id, new_c, new_c);
}

