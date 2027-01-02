use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use eframe::egui::{self, Color32, Margin, RichText, Stroke};

use crate::lsp::LspClient;

fn content_hash(s: &str) -> u64 {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

fn should_request_sig_help(content: &str, line_1based: usize, col_1based: usize) -> (bool, bool) {
    let Some(line) = content.lines().nth(line_1based.saturating_sub(1)) else {
        return (false, false);
    };
    let chars: Vec<char> = line.chars().collect();
    let idx = col_1based.saturating_sub(1).min(chars.len());
    if idx == 0 {
        return (false, true);
    }
    let prev = chars[idx - 1];
    if prev == '(' || prev == ',' {
        return (true, false);
    }
    if prev == ')' {
        return (false, true);
    }
    let before: String = chars[..idx].iter().collect();
    let opens = before.matches('(').count();
    let closes = before.matches(')').count();
    (opens > closes, opens <= closes)
}

pub(super) struct LspFeatureInput<'a> {
    pub lang: &'a str,
    pub workspace_root: Option<&'a Path>,
    pub file_path: Option<&'a Path>,
    pub content: &'a str,
    pub line_1based: usize,
    pub col_1based: usize,
    pub has_focus: bool,
    pub editor_rect: egui::Rect,
    pub g_idx: usize,
}

pub(super) fn handle_editor_lsp_features(
    ctx: &egui::Context,
    lsp: &mut LspClient,
    input: LspFeatureInput<'_>,
) {
    let LspFeatureInput {
        lang,
        workspace_root,
        file_path,
        content,
        line_1based,
        col_1based,
        has_focus,
        editor_rect,
        g_idx,
    } = input;
    let Some(path) = file_path else { return };
    if has_focus {
        let hash = content_hash(content);
        let sym_key = egui::Id::new(("lsp_sym_state", g_idx));
        let prev_sym = ctx.data(|d| d.get_temp::<(PathBuf, u64)>(sym_key));
        let need_doc_refresh = prev_sym
            .as_ref()
            .is_none_or(|(p, h)| p != path || *h != hash);
        if need_doc_refresh {
            ctx.data_mut(|d| d.insert_temp(sym_key, (path.to_path_buf(), hash)));
            lsp.request_document_symbols(ctx, lang, workspace_root, Some(path));
            if crate::ui::settings::editor_inlay_hints_enabled(ctx) {
                lsp.request_inlay_hints(ctx, lang, workspace_root, Some(path), content.lines().count());
            }
        }

        let sig_enabled = crate::ui::settings::editor_signature_help_enabled(ctx);
        let (want_sig, clear_sig) = should_request_sig_help(content, line_1based, col_1based);
        let want_sig = want_sig && sig_enabled;
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if esc || clear_sig || !sig_enabled {
            lsp.clear_signature_help(lang);
        } else if want_sig {
            let sig_key = egui::Id::new(("lsp_sig_state", g_idx));
            let cur_sig = (path.to_path_buf(), line_1based, col_1based, hash);
            let prev_sig = ctx.data(|d| d.get_temp::<(PathBuf, usize, usize, u64)>(sig_key));
            if prev_sig.as_ref() != Some(&cur_sig) {
                ctx.data_mut(|d| d.insert_temp(sig_key, cur_sig));
                lsp.request_signature_help(ctx, lang, workspace_root, Some(path), line_1based, col_1based);
            }
        }
    }

    if has_focus {
        if let Some(sig_text) = lsp.current_signature_help(lang) {
            let pal = crate::ui::theme::current(ctx);
            let anchor_pos = egui::pos2(
                editor_rect.left() + 18.0,
                (editor_rect.bottom() - 34.0).max(editor_rect.top() + 8.0),
            );
            egui::Area::new(egui::Id::new(("lsp_sig_popup", g_idx)))
                .fixed_pos(anchor_pos)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(pal.bg_chrome)
                        .stroke(Stroke::new(1.0_f32, pal.border))
                        .rounding(4.0)
                        .inner_margin(Margin::symmetric(8.0, 4.0))
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(sig_text)
                                        .monospace()
                                        .size(11.0)
                                        .color(Color32::from_rgb(156, 220, 254)),
                                )
                                .wrap(),
                            );
                        });
                });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_help_trigger_tracks_parentheses() {
        assert_eq!(should_request_sig_help("foo(", 1, 5), (true, false));
        assert_eq!(should_request_sig_help("foo(a, ", 1, 8), (true, false));
        assert_eq!(should_request_sig_help("foo(a)", 1, 7), (false, true));
        assert_eq!(should_request_sig_help("let x = 1;", 1, 10), (false, true));
    }
}
