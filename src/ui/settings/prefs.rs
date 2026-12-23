use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};

static LIVE_TRIM_TRAILING_WS: AtomicBool = AtomicBool::new(false);
static LIVE_INSERT_FINAL_NEWLINE: AtomicBool = AtomicBool::new(true);
static LIVE_DEFAULT_EOL: AtomicU8 = AtomicU8::new(0);
static LIVE_INSERT_SPACES: AtomicBool = AtomicBool::new(true);
static LIVE_TAB_SIZE: AtomicUsize = AtomicUsize::new(4);
static LIVE_TERM_SCROLLBACK: AtomicUsize = AtomicUsize::new(2000);

pub(super) fn live_trim_trailing_ws() -> bool {
    LIVE_TRIM_TRAILING_WS.load(Ordering::Relaxed)
}
pub(super) fn live_insert_final_newline() -> bool {
    LIVE_INSERT_FINAL_NEWLINE.load(Ordering::Relaxed)
}
pub(super) fn live_default_eol() -> u8 {
    LIVE_DEFAULT_EOL.load(Ordering::Relaxed)
}
pub(super) fn live_insert_spaces() -> bool {
    LIVE_INSERT_SPACES.load(Ordering::Relaxed)
}
pub(super) fn live_tab_size() -> usize {
    LIVE_TAB_SIZE.load(Ordering::Relaxed).clamp(1, 16)
}
pub(super) fn set_live_tab_size(sz: usize) {
    LIVE_TAB_SIZE.store(sz.clamp(1, 16), Ordering::Relaxed);
}
pub(super) fn live_term_scrollback() -> usize {
    LIVE_TERM_SCROLLBACK.load(Ordering::Relaxed).clamp(200, 50000)
}

use eframe::egui;
use crate::model::CodeCraftModel;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct IdePrefs {
    // Text Editor
    pub font_family: String,
    pub line_height: f32,
    pub insert_spaces: bool,
    pub line_numbers: u8,         // 0 = On, 1 = Relative, 2 = Off
    pub cursor_style: u8,         // 0 = Line, 1 = Block, 2 = Underline
    pub cursor_blinking: bool,
    pub bracket_colorization: bool,
    pub html_auto_close: bool,
    pub commit_chars: bool,
    pub minimap_width: f32,

    // Files & Auto-Save
    pub auto_save_mode: u8,       // 0 = Off, 1 = AfterDelay, 2 = OnFocusChange
    pub auto_save_delay_ms: u32,
    pub default_eol: u8,          // 0 = LF, 1 = CRLF
    pub trim_trailing_ws: bool,
    pub insert_final_newline: bool,
    pub files_exclude: String,

    // Workbench & Tabs
    pub tab_group_mode: u8,       // 0 = None, 1 = Folder, 2 = Type (sync mit group_tabs.rs)
    pub tab_close_mode: u8,       // 0 = Always, 1 = ActiveOnly
    pub show_breadcrumbs: bool,
    pub show_status_bar: bool,
    pub show_activity_bar: bool,
    pub confirm_before_close: bool,

    // Terminal
    pub term_scrollback: u32,
    pub term_cursor_style: u8,    // 0 = Block, 1 = Line, 2 = Underline
    pub term_cursor_blink: bool,
    pub term_word_wrap: bool,
    pub term_confirm_exit: bool,

    // Chat & AI Agent
    pub ai_include_diagnostics: bool,
    pub ai_include_terminal: bool,
    pub ai_compact_tools: bool,
    pub ai_stream_responses: bool,
    pub ai_max_context_lines: u32,

    // LSP, Search, Git, Security, Extensions
    pub lsp_hover_popups: bool,
    pub lsp_autocomplete_delay_ms: u32,
    pub search_case_sensitive: bool,
    pub search_regex_default: bool,
    pub git_auto_refresh: bool,
    pub security_workspace_trust: bool,
    pub security_local_only_ai: bool,
    pub ext_auto_update: bool,
}

impl Default for IdePrefs {
    fn default() -> Self {
        Self {
            font_family: "JetBrains Mono, Monospace".to_string(),
            line_height: 1.4,
            insert_spaces: true,
            line_numbers: 0,
            cursor_style: 0,
            cursor_blinking: true,
            bracket_colorization: true,
            html_auto_close: true,
            commit_chars: true,
            minimap_width: 56.0,

            auto_save_mode: 0,
            auto_save_delay_ms: 1000,
            default_eol: 0,
            trim_trailing_ws: false,
            insert_final_newline: true,
            files_exclude: "target, node_modules, .git, dist".to_string(),

            tab_group_mode: 0,
            tab_close_mode: 0,
            show_breadcrumbs: true,
            show_status_bar: true,
            show_activity_bar: true,
            confirm_before_close: true,

            term_scrollback: 2000,
            term_cursor_style: 0,
            term_cursor_blink: true,
            term_word_wrap: true,
            term_confirm_exit: false,

            ai_include_diagnostics: true,
            ai_include_terminal: true,
            ai_compact_tools: true,
            ai_stream_responses: true,
            ai_max_context_lines: 400,

            lsp_hover_popups: true,
            lsp_autocomplete_delay_ms: 80,
            search_case_sensitive: false,
            search_regex_default: false,
            git_auto_refresh: true,
            security_workspace_trust: true,
            security_local_only_ai: false,
            ext_auto_update: true,
        }
    }
}

impl IdePrefs {
    fn id() -> egui::Id {
        egui::Id::new("cc_ide_prefs")
    }

    pub(super) fn get(ctx: &egui::Context) -> Self {
        let mut prefs = ctx.data(|d| d.get_temp::<Self>(Self::id()).unwrap_or_default());
        // Synchronisiere Tab-Gruppierung falls direkt in der Tab-Leiste umgeschaltet
        let live_gm = ctx.data_mut(|d| d.get_persisted::<u8>(egui::Id::new("cc_tab_group_mode")));
        if let Some(gm) = live_gm {
            prefs.tab_group_mode = gm.min(2);
        }
        prefs
    }

    pub(super) fn set(&self, ctx: &egui::Context, m: &mut CodeCraftModel) {
        let tab_sz: usize = ctx.data(|d| d.get_temp::<usize>(egui::Id::new("cc_tab_size")).unwrap_or(4));
        LIVE_TRIM_TRAILING_WS.store(self.trim_trailing_ws, Ordering::Relaxed);
        LIVE_INSERT_FINAL_NEWLINE.store(self.insert_final_newline, Ordering::Relaxed);
        LIVE_DEFAULT_EOL.store(self.default_eol, Ordering::Relaxed);
        LIVE_INSERT_SPACES.store(self.insert_spaces, Ordering::Relaxed);
        LIVE_TAB_SIZE.store(tab_sz.clamp(1, 16), Ordering::Relaxed);
        LIVE_TERM_SCROLLBACK.store((self.term_scrollback as usize).clamp(200, 50000), Ordering::Relaxed);
        ctx.data_mut(|d| {
            d.insert_temp(Self::id(), self.clone());
            d.insert_persisted(egui::Id::new("cc_tab_group_mode"), self.tab_group_mode);
        });
        m.auto_save = self.auto_save_mode != 0;
    }

    pub(super) fn load_from_json(v: &serde_json::Value, ctx: &egui::Context, m: &mut CodeCraftModel) {
        let mut p = Self::default();
        if let Some(s) = v["editor_font_family"].as_str() { p.font_family = s.to_string(); }
        if let Some(n) = v["editor_line_height"].as_f64() { p.line_height = (n as f32).clamp(1.0, 2.5); }
        if let Some(b) = v["editor_insert_spaces"].as_bool() { p.insert_spaces = b; }
        if let Some(n) = v["editor_line_numbers"].as_u64() { p.line_numbers = (n as u8).min(2); }
        if let Some(n) = v["editor_cursor_style"].as_u64() { p.cursor_style = (n as u8).min(2); }
        if let Some(b) = v["editor_cursor_blinking"].as_bool() { p.cursor_blinking = b; }
        if let Some(b) = v["editor_bracket_colorization"].as_bool() { p.bracket_colorization = b; }
        if let Some(b) = v["editor_html_auto_close"].as_bool() { p.html_auto_close = b; }
        if let Some(b) = v["editor_commit_chars"].as_bool() { p.commit_chars = b; }
        if let Some(n) = v["editor_minimap_width"].as_f64() { p.minimap_width = (n as f32).clamp(40.0, 110.0); }

        if let Some(n) = v["files_auto_save_mode"].as_u64() {
            p.auto_save_mode = (n as u8).min(2);
        } else if m.auto_save {
            p.auto_save_mode = 1;
        }
        if let Some(n) = v["files_auto_save_delay_ms"].as_u64() { p.auto_save_delay_ms = (n as u32).clamp(200, 10000); }
        if let Some(n) = v["files_default_eol"].as_u64() { p.default_eol = (n as u8).min(1); }
        if let Some(b) = v["files_trim_trailing_ws"].as_bool() { p.trim_trailing_ws = b; }
        if let Some(b) = v["files_insert_final_newline"].as_bool() { p.insert_final_newline = b; }
        if let Some(s) = v["files_exclude"].as_str() { p.files_exclude = s.to_string(); }

        if let Some(n) = v["workbench_tab_group_mode"].as_u64() { p.tab_group_mode = (n as u8).min(2); }
        if let Some(n) = v["workbench_tab_close_mode"].as_u64() { p.tab_close_mode = (n as u8).min(1); }
        if let Some(b) = v["workbench_show_breadcrumbs"].as_bool() { p.show_breadcrumbs = b; }
        if let Some(b) = v["workbench_show_status_bar"].as_bool() { p.show_status_bar = b; }
        if let Some(b) = v["workbench_show_activity_bar"].as_bool() { p.show_activity_bar = b; }
        if let Some(b) = v["window_confirm_before_close"].as_bool() { p.confirm_before_close = b; }

        if let Some(s) = v["terminal_default_profile"].as_str() {
            m.default_shell_profile = s.to_string();
        }
        if let Some(n) = v["terminal_scrollback"].as_u64() { p.term_scrollback = (n as u32).clamp(200, 50000); }
        if let Some(n) = v["terminal_cursor_style"].as_u64() { p.term_cursor_style = (n as u8).min(2); }
        if let Some(b) = v["terminal_cursor_blink"].as_bool() { p.term_cursor_blink = b; }
        if let Some(b) = v["terminal_word_wrap"].as_bool() { p.term_word_wrap = b; }
        if let Some(b) = v["terminal_confirm_exit"].as_bool() { p.term_confirm_exit = b; }

        if let Some(b) = v["ai_include_diagnostics"].as_bool() { p.ai_include_diagnostics = b; }
        if let Some(b) = v["ai_include_terminal"].as_bool() { p.ai_include_terminal = b; }
        if let Some(b) = v["ai_compact_tools"].as_bool() { p.ai_compact_tools = b; }
        if let Some(b) = v["ai_stream_responses"].as_bool() { p.ai_stream_responses = b; }
        if let Some(n) = v["ai_max_context_lines"].as_u64() { p.ai_max_context_lines = (n as u32).clamp(50, 5000); }

        if let Some(b) = v["lsp_hover_popups"].as_bool() { p.lsp_hover_popups = b; }
        if let Some(n) = v["lsp_autocomplete_delay_ms"].as_u64() { p.lsp_autocomplete_delay_ms = (n as u32).clamp(0, 1000); }
        if let Some(b) = v["search_case_sensitive"].as_bool() { p.search_case_sensitive = b; }
        if let Some(b) = v["search_regex_default"].as_bool() { p.search_regex_default = b; }
        if let Some(b) = v["git_auto_refresh"].as_bool() { p.git_auto_refresh = b; }
        if let Some(b) = v["security_workspace_trust"].as_bool() { p.security_workspace_trust = b; }
        if let Some(b) = v["security_local_only_ai"].as_bool() { p.security_local_only_ai = b; }
        if let Some(b) = v["ext_auto_update"].as_bool() { p.ext_auto_update = b; }

        // Auch die bestehenden Editor-/Terminal-Temp-Werte aus settings.json wiederherstellen
        ctx.data_mut(|d| {
            if let Some(b) = v["editor_word_wrap"].as_bool() {
                d.insert_temp(egui::Id::new("cc_word_wrap"), b);
                m.word_wrap = b;
            }
            if let Some(b) = v["editor_render_whitespace"].as_bool() {
                d.insert_temp(egui::Id::new("cc_render_whitespace"), b);
            }
            if let Some(b) = v["editor_minimap"].as_bool() {
                d.insert_temp(egui::Id::new("cc_minimap"), b);
            }
            if let Some(b) = v["editor_format_on_save"].as_bool() {
                d.insert_temp(egui::Id::new("cc_format_on_save"), b);
            }
            if let Some(f) = v["terminal_font_size"].as_f64() {
                d.insert_temp(egui::Id::new("cc_term_font_size"), (f as f32).clamp(10.0, 22.0));
            }
        });

        p.set(ctx, m);
    }

    pub(super) fn write_into_map(&self, map: &mut serde_json::Map<String, serde_json::Value>, m: &CodeCraftModel) {
        use serde_json::json;
        map.insert("editor_font_family".into(), json!(self.font_family));
        map.insert("editor_line_height".into(), json!(self.line_height));
        map.insert("editor_insert_spaces".into(), json!(self.insert_spaces));
        map.insert("editor_line_numbers".into(), json!(self.line_numbers));
        map.insert("editor_cursor_style".into(), json!(self.cursor_style));
        map.insert("editor_cursor_blinking".into(), json!(self.cursor_blinking));
        map.insert("editor_bracket_colorization".into(), json!(self.bracket_colorization));
        map.insert("editor_html_auto_close".into(), json!(self.html_auto_close));
        map.insert("editor_commit_chars".into(), json!(self.commit_chars));
        map.insert("editor_minimap_width".into(), json!(self.minimap_width));

        map.insert("files_auto_save_mode".into(), json!(self.auto_save_mode));
        map.insert("files_auto_save_delay_ms".into(), json!(self.auto_save_delay_ms));
        map.insert("files_default_eol".into(), json!(self.default_eol));
        map.insert("files_trim_trailing_ws".into(), json!(self.trim_trailing_ws));
        map.insert("files_insert_final_newline".into(), json!(self.insert_final_newline));
        map.insert("files_exclude".into(), json!(self.files_exclude));

        map.insert("workbench_tab_group_mode".into(), json!(self.tab_group_mode));
        map.insert("workbench_tab_close_mode".into(), json!(self.tab_close_mode));
        map.insert("workbench_show_breadcrumbs".into(), json!(self.show_breadcrumbs));
        map.insert("workbench_show_status_bar".into(), json!(self.show_status_bar));
        map.insert("workbench_show_activity_bar".into(), json!(self.show_activity_bar));
        map.insert("window_confirm_before_close".into(), json!(self.confirm_before_close));

        map.insert("terminal_default_profile".into(), json!(m.default_shell_profile));
        map.insert("terminal_scrollback".into(), json!(self.term_scrollback));
        map.insert("terminal_cursor_style".into(), json!(self.term_cursor_style));
        map.insert("terminal_cursor_blink".into(), json!(self.term_cursor_blink));
        map.insert("terminal_word_wrap".into(), json!(self.term_word_wrap));
        map.insert("terminal_confirm_exit".into(), json!(self.term_confirm_exit));

        map.insert("ai_include_diagnostics".into(), json!(self.ai_include_diagnostics));
        map.insert("ai_include_terminal".into(), json!(self.ai_include_terminal));
        map.insert("ai_compact_tools".into(), json!(self.ai_compact_tools));
        map.insert("ai_stream_responses".into(), json!(self.ai_stream_responses));
        map.insert("ai_max_context_lines".into(), json!(self.ai_max_context_lines));

        map.insert("lsp_hover_popups".into(), json!(self.lsp_hover_popups));
        map.insert("lsp_autocomplete_delay_ms".into(), json!(self.lsp_autocomplete_delay_ms));
        map.insert("search_case_sensitive".into(), json!(self.search_case_sensitive));
        map.insert("search_regex_default".into(), json!(self.search_regex_default));
        map.insert("git_auto_refresh".into(), json!(self.git_auto_refresh));
        map.insert("security_workspace_trust".into(), json!(self.security_workspace_trust));
        map.insert("security_local_only_ai".into(), json!(self.security_local_only_ai));
        map.insert("ext_auto_update".into(), json!(self.ext_auto_update));
    }
}

impl IdePrefs {
    pub(super) fn apply_workspace_overlay(ctx: &egui::Context, m: &mut CodeCraftModel) {
        let Some(ws_path) = super::storage::workspace_settings_path(m) else {
            return;
        };
        let Ok(raw) = std::fs::read_to_string(&ws_path) else {
            return;
        };
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
            return;
        };
        let mut p = Self::get(ctx);
        if let Some(s) = v["editor_font_family"].as_str() { p.font_family = s.to_string(); }
        if let Some(n) = v["editor_line_height"].as_f64() { p.line_height = (n as f32).clamp(1.0, 2.5); }
        if let Some(b) = v["editor_insert_spaces"].as_bool() { p.insert_spaces = b; }
        if let Some(n) = v["editor_line_numbers"].as_u64() { p.line_numbers = (n as u8).min(2); }
        if let Some(n) = v["editor_cursor_style"].as_u64() { p.cursor_style = (n as u8).min(2); }
        if let Some(b) = v["editor_cursor_blinking"].as_bool() { p.cursor_blinking = b; }
        if let Some(b) = v["editor_bracket_colorization"].as_bool() { p.bracket_colorization = b; }
        if let Some(b) = v["editor_html_auto_close"].as_bool() { p.html_auto_close = b; }
        if let Some(b) = v["editor_commit_chars"].as_bool() { p.commit_chars = b; }
        if let Some(n) = v["editor_minimap_width"].as_f64() { p.minimap_width = (n as f32).clamp(40.0, 110.0); }
        if let Some(n) = v["files_auto_save_mode"].as_u64() { p.auto_save_mode = (n as u8).min(2); }
        if let Some(n) = v["files_auto_save_delay_ms"].as_u64() { p.auto_save_delay_ms = (n as u32).clamp(200, 10000); }
        if let Some(n) = v["files_default_eol"].as_u64() { p.default_eol = (n as u8).min(1); }
        if let Some(b) = v["files_trim_trailing_ws"].as_bool() { p.trim_trailing_ws = b; }
        if let Some(b) = v["files_insert_final_newline"].as_bool() { p.insert_final_newline = b; }
        if let Some(s) = v["files_exclude"].as_str() { p.files_exclude = s.to_string(); }
        if let Some(n) = v["workbench_tab_group_mode"].as_u64() { p.tab_group_mode = (n as u8).min(2); }
        if let Some(n) = v["workbench_tab_close_mode"].as_u64() { p.tab_close_mode = (n as u8).min(1); }
        if let Some(s) = v["terminal_default_profile"].as_str() { m.default_shell_profile = s.to_string(); }
        if let Some(n) = v["terminal_scrollback"].as_u64() { p.term_scrollback = (n as u32).clamp(200, 50000); }
        if let Some(b) = v["editor_word_wrap"].as_bool() {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_word_wrap"), b));
            m.word_wrap = b;
        }
        if let Some(b) = v["editor_minimap"].as_bool() {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_minimap"), b));
        }
        p.set(ctx, m);
    }
}
