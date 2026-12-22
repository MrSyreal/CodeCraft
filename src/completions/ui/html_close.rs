

use super::*;

fn is_void_html_tag(tag: &str) -> bool {
    matches!(
        tag.to_ascii_lowercase().as_str(),
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

/// Ergänzt beim Tippen von `>` automatisch `</tag>` und hält den Cursor dazwischen.
pub(super) fn try_auto_close_html_tag(content: &mut String, cursor_char: usize) -> Option<usize> {
    if cursor_char == 0 {
        return None;
    }
    let cursor_byte = char_idx_to_byte_idx(content, cursor_char);
    if cursor_byte == 0 || content.as_bytes()[cursor_byte - 1] != b'>' {
        return None;
    }

    let before_gt = &content[..cursor_byte - 1];
    let lt_pos = before_gt.rfind('<')?;
    let inner = &before_gt[lt_pos + 1..];

    if inner.is_empty()
        || inner.contains('>')
        || inner.contains('\n')
        || inner.starts_with('/')
        || inner.starts_with('!')
        || inner.starts_with('?')
        || inner.trim_end().ends_with('/')
    {
        return None;
    }

    let tag_name = inner.split_whitespace().next()?;
    let valid_tag = tag_name
        .chars()
        .next()
        .map(|c| c.is_ascii_alphabetic())
        .unwrap_or(false)
        && tag_name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':' | '.'));
    if !valid_tag || is_void_html_tag(tag_name) {
        return None;
    }

    let closing = format!("</{}>", tag_name);
    if content[cursor_byte..].starts_with(&closing) {
        return None;
    }

    content.insert_str(cursor_byte, &closing);
    Some(cursor_char)
}

