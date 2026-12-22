use crate::model::CodeCraftModel;
use eframe::egui;


use super::*;

pub fn selection_select_all(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let len_c = m.tabs[t_idx].content.chars().count();
    set_editor_char_range(ctx, id, 0, len_c);
}

pub fn selection_expand(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let (ls, le) = line_bounds_for_range(&text, sb, eb);

    let (ns, ne) = if sb == eb {
        let ws = text[..sb]
            .rfind(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|i| i + 1)
            .unwrap_or(0);
        let we = text[eb..]
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|rel| eb + rel)
            .unwrap_or(text.len());
        if ws < we { (ws, we) } else { (ls, le) }
    } else if sb > ls || eb < le {
        (ls, le)
    } else {
        (0, text.len())
    };
    set_editor_char_range(ctx, id, byte_to_char_idx(&text, ns), byte_to_char_idx(&text, ne));
}

pub fn selection_shrink(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    if sc == ec {
        return;
    }
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    if sb == 0 && eb == text.len() {
        let (ls, le) = line_bounds_for_range(&text, 0, 0);
        set_editor_char_range(ctx, id, byte_to_char_idx(&text, ls), byte_to_char_idx(&text, le));
    } else {
        set_editor_char_range(ctx, id, sc, sc);
    }
}

pub fn selection_copy_line(m: &mut CodeCraftModel, ctx: &egui::Context, up: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);
    let block = old[ls..le].to_string();
    let inserted = format!("{}\n{}", block, block);

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(ls..le, &inserted);
    tab.dirty = true;
    tab.sync_rope();

    let (new_s, new_e) = if up {
        (ls, ls + block.len())
    } else {
        let off = ls + block.len() + 1;
        (off, off + block.len())
    };
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, new_s),
        byte_to_char_idx(&tab.content, new_e),
    );
}

pub fn selection_move_line(m: &mut CodeCraftModel, ctx: &egui::Context, up: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (ls, le) = line_bounds_for_range(&old, sb, eb);

    let (rep_s, rep_e, replacement, new_s, new_e) = if up {
        if ls == 0 {
            return;
        }
        let prev_end = ls - 1;
        let prev_start = old[..prev_end].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let prev_line = &old[prev_start..prev_end];
        let cur_block = &old[ls..le];
        let rep = format!("{}\n{}", cur_block, prev_line);
        (prev_start, le, rep, prev_start, prev_start + cur_block.len())
    } else {
        if le >= old.len() {
            return;
        }
        let next_start = le + 1;
        let next_end = old[next_start..]
            .find('\n')
            .map(|r| next_start + r)
            .unwrap_or(old.len());
        let next_line = &old[next_start..next_end];
        let cur_block = &old[ls..le];
        let rep = format!("{}\n{}", next_line, cur_block);
        let ns = ls + next_line.len() + 1;
        (ls, next_end, rep, ns, ns + cur_block.len())
    };

    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(rep_s..rep_e, &replacement);
    tab.dirty = true;
    tab.sync_rope();
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, new_s),
        byte_to_char_idx(&tab.content, new_e),
    );
}

pub fn selection_duplicate(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    if sc == ec {
        selection_copy_line(m, ctx, false);
        return;
    }
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let selected = old[sb..eb].to_string();
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.insert_str(eb, &selected);
    tab.dirty = true;
    tab.sync_rope();
    set_editor_char_range(
        ctx,
        id,
        byte_to_char_idx(&tab.content, eb),
        byte_to_char_idx(&tab.content, eb + selected.len()),
    );
}

pub fn selection_jump_occurrence(m: &mut CodeCraftModel, ctx: &egui::Context, forward: bool) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (mut sb, mut eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    if sb == eb {
        sb = text[..sb].rfind(|c: char| !c.is_alphanumeric() && c != '_').map(|i| i + 1).unwrap_or(0);
        eb = text[eb..].find(|c: char| !c.is_alphanumeric() && c != '_').map(|r| eb + r).unwrap_or(text.len());
    }
    if sb >= eb {
        return;
    }
    let needle = &text[sb..eb];
    let found = if forward {
        text[eb..].find(needle).map(|r| eb + r).or_else(|| text[..sb].find(needle))
    } else {
        text[..sb].rfind(needle).or_else(|| text[eb..].rfind(needle).map(|r| eb + r))
    };
    if let Some(pos) = found {
        set_editor_char_range(
            ctx,
            id,
            byte_to_char_idx(&text, pos),
            byte_to_char_idx(&text, pos + needle.len()),
        );
    }
}

