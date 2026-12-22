use crate::model::CodeCraftModel;
use eframe::egui;



pub(in crate::controller) fn active_group_tab_indices(m: &CodeCraftModel) -> Option<(usize, usize)> {
    if m.tabs.is_empty() {
        return None;
    }
    if let Some(g) = m.groups.get(m.active_group) {
        if let Some(&t_idx) = g.tabs.get(g.active_tab) {
            if t_idx < m.tabs.len() {
                return Some((m.active_group, t_idx));
            }
        }
    }
    let t_idx = m.active_tab.min(m.tabs.len() - 1);
    Some((m.active_group, t_idx))
}

pub(in crate::controller) fn active_editor_id(m: &CodeCraftModel) -> Option<(usize, egui::Id)> {
    let (g_idx, t_idx) = active_group_tab_indices(m)?;
    Some((t_idx, egui::Id::new(("group_editor", g_idx, t_idx))))
}

pub(in crate::controller) fn char_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

pub(in crate::controller) fn byte_to_char_idx(s: &str, byte_idx: usize) -> usize {
    let clamped = byte_idx.min(s.len());
    s[..clamped].chars().count()
}

pub(in crate::controller) fn get_editor_char_range(ctx: &egui::Context, id: egui::Id, text: &str) -> (usize, usize) {
    let max_c = text.chars().count();
    if let Some(state) = egui::text_edit::TextEditState::load(ctx, id) {
        if let Some(range) = state.cursor.char_range() {
            let a = range.primary.index.min(max_c);
            let b = range.secondary.index.min(max_c);
            return if a <= b { (a, b) } else { (b, a) };
        }
    }
    (0, 0)
}

pub(in crate::controller) fn set_editor_char_range(ctx: &egui::Context, id: egui::Id, start_c: usize, end_c: usize) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(start_c),
        egui::text::CCursor::new(end_c),
    )));
    state.store(ctx, id);
    ctx.memory_mut(|mem| mem.request_focus(id));
}

pub(in crate::controller) fn line_bounds_for_range(text: &str, start_b: usize, end_b: usize) -> (usize, usize) {
    let ls = text[..start_b].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let effective_end = if end_b > start_b && text[..end_b].ends_with('\n') {
        end_b - 1
    } else {
        end_b
    };
    let le = text[effective_end..]
        .find('\n')
        .map(|rel| effective_end + rel)
        .unwrap_or(text.len());
    (ls, le)
}

pub(in crate::controller) fn line_comment_prefix(path: Option<&std::path::Path>) -> &'static str {
    match path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("") {
        "py" | "sh" | "bash" | "zsh" | "toml" | "yaml" | "yml" | "rb" | "pl" | "r" | "conf" | "ini" => "#",
        "sql" | "lua" | "hs" => "--",
        "html" | "xml" | "svg" | "md" => "<!--",
        _ => "//",
    }
}

pub(in crate::controller) fn block_comment_delims(path: Option<&std::path::Path>) -> (&'static str, &'static str) {
    match path.and_then(|p| p.extension()).and_then(|e| e.to_str()).unwrap_or("") {
        "html" | "xml" | "svg" | "md" => ("<!-- ", " -->"),
        "py" => ("\"\"\"", "\"\"\""),
        "lua" => ("--[[ ", " ]]"),
        _ => ("/* ", " */"),
    }
}

pub(in crate::controller) fn read_system_clipboard() -> Option<String> {
    let cmds: &[(&str, &[&str])] = &[
        ("wl-paste", &["-n"]),
        ("xclip", &["-o", "-selection", "clipboard"]),
        ("xsel", &["-ob"]),
    ];
    for (bin, args) in cmds {
        if let Ok(out) = std::process::Command::new(bin).args(*args).output() {
            if out.status.success() {
                if let Ok(s) = String::from_utf8(out.stdout) {
                    return Some(s);
                }
            }
        }
    }
    None
}

pub(in crate::controller) fn push_undo_snapshot(m: &mut CodeCraftModel, old_content: String) {
    m.undo_stack.push(old_content);
    m.redo_stack.clear();
}

