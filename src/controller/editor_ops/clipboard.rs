use crate::model::CodeCraftModel;
use eframe::egui;


use super::*;

pub fn edit_copy(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let text = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &text);
    let (sb, eb) = (char_to_byte_idx(&text, sc), char_to_byte_idx(&text, ec));
    let copied = if sb != eb {
        text[sb..eb].to_string()
    } else {
        let (ls, le) = line_bounds_for_range(&text, sb, eb);
        let mut line = text[ls..le].to_string();
        line.push('\n');
        line
    };
    ctx.copy_text(copied);
}

pub fn edit_cut(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    let (del_s, del_e, copied) = if sb != eb {
        (sb, eb, old[sb..eb].to_string())
    } else {
        let (ls, le) = line_bounds_for_range(&old, sb, eb);
        let end_with_nl = if le < old.len() && old.as_bytes()[le] == b'\n' { le + 1 } else { le };
        (ls, end_with_nl, format!("{}\n", &old[ls..le]))
    };
    ctx.copy_text(copied);
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(del_s..del_e, "");
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, del_s);
    set_editor_char_range(ctx, id, new_c, new_c);
}

pub fn edit_paste(m: &mut CodeCraftModel, ctx: &egui::Context) {
    let Some((t_idx, id)) = active_editor_id(m) else { return };
    let Some(clip) = read_system_clipboard() else {
        m.status_message = m.strings.tr(
            "Clipboard tool not available (use Ctrl+V).",
            "Zwischenablage nicht lesbar (bitte STRG+V nutzen).",
        ).to_string();
        return;
    };
    let old = m.tabs[t_idx].content.clone();
    let (sc, ec) = get_editor_char_range(ctx, id, &old);
    let (sb, eb) = (char_to_byte_idx(&old, sc), char_to_byte_idx(&old, ec));
    push_undo_snapshot(m, old);
    let tab = &mut m.tabs[t_idx];
    tab.content.replace_range(sb..eb, &clip);
    tab.dirty = true;
    tab.sync_rope();
    let new_c = byte_to_char_idx(&tab.content, sb + clip.len());
    set_editor_char_range(ctx, id, new_c, new_c);
}

