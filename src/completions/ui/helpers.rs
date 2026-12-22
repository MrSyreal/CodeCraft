use eframe::egui::{self};

use crate::completions::*;


pub fn cursor_line_col(content: &str, char_idx: usize) -> (usize, usize) {
    let byte_idx = char_idx_to_byte_idx(content, char_idx);
    let prefix = &content[..byte_idx];
    let line = prefix.bytes().filter(|&b| b == b'\n').count() + 1;
    let col = prefix
        .rsplit('\n')
        .next()
        .map(|s| s.chars().count() + 1)
        .unwrap_or(1);
    (line, col)
}

pub(super) fn char_idx_to_byte_idx(s: &str, char_idx: usize) -> usize {
    s.char_indices().nth(char_idx).map(|(b, _)| b).unwrap_or(s.len())
}

pub(super) fn is_markup_lang(lang: &str) -> bool {
    matches!(
        language_slug(lang),
        "html" | "xml" | "jsx" | "tsx" | "vue" | "svelte" | "astro"
    )
}

pub(super) fn uses_semicolon(lang: &str) -> bool {
    matches!(
        language_slug(lang),
        "rust"
            | "c"
            | "cpp"
            | "objc"
            | "objcpp"
            | "csharp"
            | "java"
            | "javascript"
            | "jsx"
            | "typescript"
            | "tsx"
            | "css"
            | "scss"
            | "sass"
            | "less"
            | "php"
            | "dart"
            | "zig"
            | "sql"
            | "plsql"
            | "solidity"
            | "verilog"
            | "vhdl"
            | "glsl"
            | "wgsl"
            | "hlsl"
            | "protobuf"
            | "nginx"
            | "perl"
            | "awk"
            | "matlab"
    )
}


pub(super) fn find_word_start_byte(before: &str) -> usize {
    let mut start = before.len();
    for (idx, ch) in before.char_indices().rev() {
        if ch.is_alphanumeric() || matches!(ch, '_' | '$' | '@' | '#' | '\\') {
            start = idx;
        } else {
            break;
        }
    }
    start
}

pub(super) fn apply_cursor_and_focus(
    ctx: &egui::Context,
    output: &egui::text_edit::TextEditOutput,
    new_char_idx: usize,
) {
    let mut state = output.state.clone();
    let ccursor = egui::text::CCursor::new(new_char_idx);
    state
        .cursor
        .set_char_range(Some(egui::text::CCursorRange::one(ccursor)));
    state.store(ctx, output.response.id);
    ctx.memory_mut(|mem| mem.request_focus(output.response.id));
    ctx.request_repaint();
}

