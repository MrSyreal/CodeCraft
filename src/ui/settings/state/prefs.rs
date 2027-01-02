use crate::model::CodeCraftModel;
use eframe::egui;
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
pub(crate) fn set_live_tab_size(sz: usize) {
    LIVE_TAB_SIZE.store(sz.clamp(1, 16), Ordering::Relaxed);
}
pub(super) fn live_term_scrollback() -> usize {
    LIVE_TERM_SCROLLBACK
        .load(Ordering::Relaxed)
        .clamp(200, 50000)
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IdePrefs {
    // Text Editor
    pub font_family: String,
    pub line_height: f32,
    pub insert_spaces: bool,
    pub line_numbers: u8, // 0 = On, 1 = Relative, 2 = Off
    pub cursor_style: u8, // 0 = Line, 1 = Block, 2 = Underline
    pub cursor_blinking: bool,
    pub bracket_colorization: bool,
    pub html_auto_close: bool,
    pub commit_chars: bool,
    pub minimap_width: f32,
    pub font_ligatures: bool,
    pub smooth_scrolling: bool,
    pub word_wrap_column: u32,
    pub render_whitespace_mode: u8, // 0 = Off, 1 = Boundary, 2 = All
    pub auto_closing_quotes: bool,

    // Files & Auto-Save
    pub auto_save_mode: u8, // 0 = Off, 1 = AfterDelay, 2 = OnFocusChange
    pub auto_save_delay_ms: u32,
    pub default_eol: u8, // 0 = LF, 1 = CRLF
    pub trim_trailing_ws: bool,
    pub insert_final_newline: bool,
    pub files_exclude: String,
    pub files_hot_exit: bool,
    pub files_encoding: u8, // 0 = UTF-8, 1 = UTF-8 BOM, 2 = ISO-8859-1
    pub files_max_search_kb: u32,

    // Workbench & Tabs
    pub tab_group_mode: u8, // 0 = None, 1 = Folder, 2 = Type
    pub tab_close_mode: u8, // 0 = Always, 1 = ActiveOnly
    pub show_breadcrumbs: bool,
    pub show_status_bar: bool,
    pub show_activity_bar: bool,
    pub confirm_before_close: bool,

    // Terminal
    pub term_scrollback: u32,
    pub term_cursor_style: u8, // 0 = Block, 1 = Line, 2 = Underline
    pub term_cursor_blink: bool,
    pub term_word_wrap: bool,
    pub term_confirm_exit: bool,
    pub term_font_size: f32,
    pub term_cwd_mode: u8, // 0 = Workspace, 1 = ActiveFile, 2 = Home
    pub term_bell: bool,

    // Chat & AI Agent
    pub ai_include_diagnostics: bool,
    pub ai_include_terminal: bool,
    pub ai_compact_tools: bool,
    pub ai_stream_responses: bool,
    pub ai_max_context_lines: u32,
    pub ai_temperature: f32,
    pub ai_approval_policy: u8, // 0 = AlwaysAsk, 1 = WriteAndShell, 2 = AutoPilot
    pub ai_system_hint: String,

    // LSP, Search, Git, Security, Extensions
    pub lsp_hover_popups: bool,
    pub lsp_autocomplete_delay_ms: u32,
    pub search_case_sensitive: bool,
    pub search_regex_default: bool,
    pub git_auto_refresh: bool,
    pub security_workspace_trust: bool,
    pub security_local_only_ai: bool,
    pub ext_auto_update: bool,
    pub ext_page_size: u32,
    pub ext_registry_url: String,

    // Learning Layer, Build/Tasks, Testing/DAP, Git & Resilience
    pub learning_mode: bool,
    pub learning_context_budget: bool,
    pub learning_explain_hooks: bool,
    pub build_tasks_autodiscovery: bool,
    pub build_jump_first_error: bool,
    pub test_multi_lang_discovery: bool,
    pub dap_auto_sync_vars: bool,
    pub git_inline_hunks: bool,
    pub git_three_way_merge: bool,
    pub gui_designer_live_preview: bool,
    pub gui_designer_wrap_fn: bool,
    pub gui_designer_marker_tag: String,
    pub gui_designer_auto_sync: bool,
    pub gui_designer_hot_reload: bool,
    pub gui_designer_live_edit: bool,
    pub db_auto_discover: bool,
    pub db_default_engine: String,
    pub vars_resolve_templates: bool,
    pub vars_export_env: bool,
    pub multi_ai_preset: String,
    pub multi_ai_debate_rounds: usize,
    pub multi_ai_use_all_models: bool,
    pub multi_ai_auto_verify: bool,
    pub multi_ai_max_write_ops: usize,
    pub multi_ai_roles: String,
    pub multi_ai_discourse_prompt: String,
    pub multi_ai_consensus_prompt: String,
    pub multi_ai_custom_role_prompt: String,
    pub qa_fail_fast: bool,
    pub qa_write_report: String,
    pub qa_check_hygiene: bool,
    pub qa_check_build: bool,
    pub qa_check_tests: bool,
    pub qa_max_file_lines: usize,
    pub qa_custom_build_cmd: String,
    pub qa_custom_test_cmd: String,
    pub qa_worktree_isolation: bool,
    pub lsp_auto_recovery: bool,
    pub auto_installer_hints: bool,
    pub editor_inlay_hints: bool,
    pub editor_signature_help: bool,

    // Sandbox, Multi-Role Routing, Remote-SSH-LSP, Sync-Hub, Preview/Repo-Map & Keybindings
    pub sandbox_bwrap_enabled: bool,
    pub sandbox_unshare_net: bool,
    pub sandbox_readonly_mounts: bool,
    pub security_strict_manifest_sig: bool,
    pub ai_auto_router: bool,
    pub ai_pipeline_enabled: bool,
    pub ai_capability_gates: bool,
    pub ai_max_write_files: u32,
    pub lsp_ssh_enabled: bool,
    pub lsp_ssh_host: String,
    pub lsp_ssh_timeout_ms: u32,
    pub sync_lan_hub_enabled: bool,
    pub sync_lan_port: u32,
    pub sync_require_token: bool,
    pub sync_remote_url: String,
    pub web_preview_auto_reload: bool,
    pub repo_map_respect_gitignore: bool,
    pub repo_map_token_budget: u32,
    pub kb_inline_ai: String,
    pub kb_toggle_comment: String,
    pub kb_move_line_up: String,
    pub kb_quick_open: String,
    pub kb_run_build: String,
    pub kb_go_to_symbol: String,
    pub kb_toggle_terminal: String,
    pub kb_open_settings: String,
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
            font_ligatures: true,
            smooth_scrolling: true,
            word_wrap_column: 100,
            render_whitespace_mode: 1,
            auto_closing_quotes: true,

            auto_save_mode: 0,
            auto_save_delay_ms: 1000,
            default_eol: 0,
            trim_trailing_ws: false,
            insert_final_newline: true,
            files_exclude: "target, node_modules, .git, dist".to_string(),
            files_hot_exit: true,
            files_encoding: 0,
            files_max_search_kb: 2048,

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
            term_font_size: 12.5,
            term_cwd_mode: 0,
            term_bell: false,

            ai_include_diagnostics: true,
            ai_include_terminal: true,
            ai_compact_tools: true,
            ai_stream_responses: true,
            ai_max_context_lines: 400,
            ai_temperature: 0.2,
            ai_approval_policy: 1,
            ai_system_hint: String::new(),

            lsp_hover_popups: true,
            lsp_autocomplete_delay_ms: 80,
            search_case_sensitive: false,
            search_regex_default: false,
            git_auto_refresh: true,
            security_workspace_trust: true,
            security_local_only_ai: false,
            ext_auto_update: true,
            ext_page_size: 50,
            ext_registry_url: "https://open-vsx.org".to_string(),

            learning_mode: false,
            learning_context_budget: true,
            learning_explain_hooks: true,
            build_tasks_autodiscovery: true,
            build_jump_first_error: true,
            test_multi_lang_discovery: true,
            dap_auto_sync_vars: true,
            git_inline_hunks: true,
            git_three_way_merge: true,
            gui_designer_live_preview: true,
            gui_designer_wrap_fn: true,
            gui_designer_marker_tag: "CODECRAFT-GUI".to_string(),
            gui_designer_auto_sync: true,
            gui_designer_hot_reload: true,
            gui_designer_live_edit: true,
            db_auto_discover: true,
            db_default_engine: "sqlite".to_string(),
            vars_resolve_templates: true,
            vars_export_env: true,
            multi_ai_preset: "fast".to_string(),
            multi_ai_debate_rounds: 2,
            multi_ai_use_all_models: true,
            multi_ai_auto_verify: true,
            multi_ai_max_write_ops: 50,
            multi_ai_roles: "Architect,Reviewer,Coder".to_string(),
            multi_ai_discourse_prompt: String::new(),
            multi_ai_consensus_prompt: String::new(),
            multi_ai_custom_role_prompt: String::new(),
            qa_fail_fast: true,
            qa_write_report: "on_fail".to_string(),
            qa_check_hygiene: true,
            qa_check_build: true,
            qa_check_tests: true,
            qa_max_file_lines: 0,
            qa_custom_build_cmd: String::new(),
            qa_custom_test_cmd: String::new(),
            qa_worktree_isolation: false,
            lsp_auto_recovery: true,
            auto_installer_hints: true,
            editor_inlay_hints: true,
            editor_signature_help: true,

            sandbox_bwrap_enabled: true,
            sandbox_unshare_net: true,
            sandbox_readonly_mounts: true,
            security_strict_manifest_sig: true,
            ai_auto_router: true,
            ai_pipeline_enabled: false,
            ai_capability_gates: true,
            ai_max_write_files: 8,
            lsp_ssh_enabled: false,
            lsp_ssh_host: String::new(),
            lsp_ssh_timeout_ms: 5000,
            sync_lan_hub_enabled: false,
            sync_lan_port: 8765,
            sync_require_token: true,
            sync_remote_url: String::new(),
            web_preview_auto_reload: true,
            repo_map_respect_gitignore: true,
            repo_map_token_budget: 4000,
            kb_inline_ai: "Ctrl+K".to_string(),
            kb_toggle_comment: "Ctrl+/".to_string(),
            kb_move_line_up: "Alt+Up".to_string(),
            kb_quick_open: "Ctrl+P".to_string(),
            kb_run_build: "Ctrl+Shift+B".to_string(),
            kb_go_to_symbol: "Ctrl+T".to_string(),
            kb_toggle_terminal: "Ctrl+`".to_string(),
            kb_open_settings: "Ctrl+,".to_string(),
        }
    }
}

impl IdePrefs {
    pub(super) fn id() -> egui::Id {
        egui::Id::new("cc_ide_prefs")
    }

    pub(crate) fn get(ctx: &egui::Context) -> Self {
        let mut prefs = ctx.data(|d| d.get_temp::<Self>(Self::id()).unwrap_or_default());
        let live_gm = ctx.data_mut(|d| d.get_persisted::<u8>(egui::Id::new("cc_tab_group_mode")));
        if let Some(gm) = live_gm {
            prefs.tab_group_mode = gm.min(2);
        }
        prefs
    }

    pub(crate) fn set(&self, ctx: &egui::Context, m: &mut CodeCraftModel) {
        let tab_sz: usize = ctx.data(|d| {
            d.get_temp::<usize>(egui::Id::new("cc_tab_size"))
                .unwrap_or(4)
        });
        LIVE_TRIM_TRAILING_WS.store(self.trim_trailing_ws, Ordering::Relaxed);
        LIVE_INSERT_FINAL_NEWLINE.store(self.insert_final_newline, Ordering::Relaxed);
        LIVE_DEFAULT_EOL.store(self.default_eol, Ordering::Relaxed);
        LIVE_INSERT_SPACES.store(self.insert_spaces, Ordering::Relaxed);
        LIVE_TAB_SIZE.store(tab_sz.clamp(1, 16), Ordering::Relaxed);
        LIVE_TERM_SCROLLBACK.store(
            (self.term_scrollback as usize).clamp(200, 50000),
            Ordering::Relaxed,
        );
        super::live::sync_from_prefs(self);
        ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("setting_editor_inlay_hints"), self.editor_inlay_hints);
            d.insert_temp(egui::Id::new("setting_editor_signature_help"), self.editor_signature_help);
        });
        m.learning_mode = self.learning_mode;
        ctx.data_mut(|d| {
            d.insert_temp(Self::id(), self.clone());
            d.insert_persisted(egui::Id::new("cc_tab_group_mode"), self.tab_group_mode);
            d.insert_temp(
                egui::Id::new("cc_term_font_size"),
                self.term_font_size.clamp(9.0, 22.0),
            );
            d.insert_temp(
                egui::Id::new("cc_render_whitespace"),
                self.render_whitespace_mode != 0,
            );
            d.insert_temp(
                egui::Id::new("cc_ext_page_size"),
                self.ext_page_size.clamp(10, 100),
            );
        });
        m.auto_save = self.auto_save_mode != 0;
        m.agent_mode = self.ai_approval_policy.min(2);
        m.auto_pilot = m.agent_mode == 2;
    }
}
