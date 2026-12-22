use crate::model::CodeCraftModel;
use eframe::egui;


use super::*;

pub fn edit_toggle_line_comment(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let prefix = line_comment_prefix(m.tabs[t_idx].path.as_deref());
    let is_html = prefix == "<!--";
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);

    let slice = &old[ls..le];
    let lines: Vec<&str> = slice.split('\n').collect();
    let all_commented = lines.iter().all(|l| {
        let tr = l.trim_start();
        tr.is_empty() || tr.starts_with(prefix)
    });

    let updated: Vec<String> = lines
        .iter()
        .map(|l| {
            let trimmed = l.trim_start();
            if trimmed.is_empty() {
                return (*l).to_string();
            }
            let indent_len = l.len() - trimmed.len();
            let indent = &l[..indent_len];
            if all_commented {
                if is_html {
                    let body = trimmed.strip_prefix("<!--").unwrap_or(trimmed).trim();
                    let body = body.strip_suffix("-->").unwrap_or(body).trim();
                    format!("{}{}", indent, body)
                } else {
                    let rest = trimmed.strip_prefix(prefix).unwrap_or(trimmed);
                    let rest = rest.strip_prefix(' ').unwrap_or(rest);
                    format!("{}{}", indent, rest)
                }
            } else if is_html {
                format!("{}<!-- {} -->", indent, trimmed)
            } else {
                format!("{}{} {}", indent, prefix, trimmed)
            }
        })
        .collect();

    let replacement = updated.join("\n");
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(ls..le, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    let new_start = byte_to_char_idx(&tab.content, ls);
    let new_end = byte_to_char_idx(&tab.content, ls + replacement.len());
    set_editor_char_range(ctx, id, new_start, new_end);
}

pub fn edit_toggle_block_comment(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (open_d, close_d) = block_comment_delims(m.tabs[t_idx].path.as_deref());
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (rs, re) = if sb != eb { (sb, eb) } else { line_bounds_for_range(&old, sb, eb) };

    let target = &old[rs..re];
    let replacement = if target.starts_with(open_d.trim()) && target.ends_with(close_d.trim()) {
        let s = target.strip_prefix(open_d).or_else(|| target.strip_prefix(open_d.trim())).unwrap_or(target);
        s.strip_suffix(close_d).or_else(|| s.strip_suffix(close_d.trim())).unwrap_or(s).to_string()
    } else {
        format!("{}{}{}", open_d, target, close_d)
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(rs..re, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    let new_start = byte_to_char_idx(&tab.content, rs);
    let new_end = byte_to_char_idx(&tab.content, rs + replacement.len());
    set_editor_char_range(ctx, id, new_start, new_end);
}

