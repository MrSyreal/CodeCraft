use super::prefs::IdePrefs;
use crate::model::CodeCraftModel;
use eframe::egui;

impl IdePrefs {
    pub(super) fn load_from_json(
        v: &serde_json::Value,
        ctx: &egui::Context,
        m: &mut CodeCraftModel,
    ) {
        let mut p = Self::default();
        if let Some(s) = v["editor_font_family"].as_str() {
            p.font_family = s.to_string();
        }
        if let Some(n) = v["editor_line_height"].as_f64() {
            p.line_height = (n as f32).clamp(1.0, 2.5);
        }
        if let Some(b) = v["editor_insert_spaces"].as_bool() {
            p.insert_spaces = b;
        }
        if let Some(n) = v["editor_line_numbers"].as_u64() {
            p.line_numbers = (n as u8).min(2);
        }
        if let Some(n) = v["editor_cursor_style"].as_u64() {
            p.cursor_style = (n as u8).min(2);
        }
        if let Some(b) = v["editor_cursor_blinking"].as_bool() {
            p.cursor_blinking = b;
        }
        if let Some(b) = v["editor_bracket_colorization"].as_bool() {
            p.bracket_colorization = b;
        }
        if let Some(b) = v["editor_html_auto_close"].as_bool() {
            p.html_auto_close = b;
        }
        if let Some(b) = v["editor_commit_chars"].as_bool() {
            p.commit_chars = b;
        }
        if let Some(n) = v["editor_minimap_width"].as_f64() {
            p.minimap_width = (n as f32).clamp(40.0, 110.0);
        }
        if let Some(b) = v["editor_font_ligatures"].as_bool() {
            p.font_ligatures = b;
        }
        if let Some(b) = v["editor_smooth_scrolling"].as_bool() {
            p.smooth_scrolling = b;
        }
        if let Some(n) = v["editor_word_wrap_column"].as_u64() {
            p.word_wrap_column = (n as u32).clamp(60, 200);
        }
        if let Some(n) = v["editor_render_whitespace_mode"].as_u64() {
            p.render_whitespace_mode = (n as u8).min(2);
        }
        if let Some(b) = v["editor_auto_closing_quotes"].as_bool() {
            p.auto_closing_quotes = b;
        }

        if let Some(n) = v["files_auto_save_mode"].as_u64() {
            p.auto_save_mode = (n as u8).min(2);
        } else if m.auto_save {
            p.auto_save_mode = 1;
        }
        if let Some(n) = v["files_auto_save_delay_ms"].as_u64() {
            p.auto_save_delay_ms = (n as u32).clamp(200, 10000);
        }
        if let Some(n) = v["files_default_eol"].as_u64() {
            p.default_eol = (n as u8).min(1);
        }
        if let Some(b) = v["files_trim_trailing_ws"].as_bool() {
            p.trim_trailing_ws = b;
        }
        if let Some(b) = v["files_insert_final_newline"].as_bool() {
            p.insert_final_newline = b;
        }
        if let Some(s) = v["files_exclude"].as_str() {
            p.files_exclude = s.to_string();
        }
        if let Some(b) = v["files_hot_exit"].as_bool() {
            p.files_hot_exit = b;
        }
        if let Some(n) = v["files_encoding"].as_u64() {
            p.files_encoding = (n as u8).min(2);
        }
        if let Some(n) = v["files_max_search_kb"].as_u64() {
            p.files_max_search_kb = (n as u32).clamp(128, 16384);
        }

        if let Some(n) = v["workbench_tab_group_mode"].as_u64() {
            p.tab_group_mode = (n as u8).min(2);
        }
        if let Some(n) = v["workbench_tab_close_mode"].as_u64() {
            p.tab_close_mode = (n as u8).min(1);
        }
        if let Some(b) = v["workbench_show_breadcrumbs"].as_bool() {
            p.show_breadcrumbs = b;
        }
        if let Some(b) = v["workbench_show_status_bar"].as_bool() {
            p.show_status_bar = b;
        }
        if let Some(b) = v["workbench_show_activity_bar"].as_bool() {
            p.show_activity_bar = b;
        }
        if let Some(b) = v["window_confirm_before_close"].as_bool() {
            p.confirm_before_close = b;
        }

        if let Some(s) = v["terminal_default_profile"].as_str() {
            m.default_shell_profile = s.to_string();
        }
        if let Some(n) = v["terminal_scrollback"].as_u64() {
            p.term_scrollback = (n as u32).clamp(200, 50000);
        }
        if let Some(n) = v["terminal_cursor_style"].as_u64() {
            p.term_cursor_style = (n as u8).min(2);
        }
        if let Some(b) = v["terminal_cursor_blink"].as_bool() {
            p.term_cursor_blink = b;
        }
        if let Some(b) = v["terminal_word_wrap"].as_bool() {
            p.term_word_wrap = b;
        }
        if let Some(b) = v["terminal_confirm_exit"].as_bool() {
            p.term_confirm_exit = b;
        }
        if let Some(f) = v["terminal_font_size"].as_f64() {
            p.term_font_size = (f as f32).clamp(9.0, 22.0);
        }
        if let Some(n) = v["terminal_cwd_mode"].as_u64() {
            p.term_cwd_mode = (n as u8).min(2);
        }
        if let Some(b) = v["terminal_bell"].as_bool() {
            p.term_bell = b;
        }

        if let Some(b) = v["ai_include_diagnostics"].as_bool() {
            p.ai_include_diagnostics = b;
        }
        if let Some(b) = v["ai_include_terminal"].as_bool() {
            p.ai_include_terminal = b;
        }
        if let Some(b) = v["ai_compact_tools"].as_bool() {
            p.ai_compact_tools = b;
        }
        if let Some(b) = v["ai_stream_responses"].as_bool() {
            p.ai_stream_responses = b;
        }
        if let Some(n) = v["ai_max_context_lines"].as_u64() {
            p.ai_max_context_lines = (n as u32).clamp(50, 5000);
        }
        if let Some(f) = v["ai_temperature"].as_f64() {
            p.ai_temperature = (f as f32).clamp(0.0, 1.2);
        }
        if let Some(s) = v["ai_system_hint"].as_str() {
            p.ai_system_hint = s.to_string();
        }
        if let Some(b) = v["ai_auto_router"].as_bool() {
            p.ai_auto_router = b;
        }
        if let Some(b) = v["ai_pipeline_enabled"].as_bool() {
            p.ai_pipeline_enabled = b;
        }
        if let Some(b) = v["ai_capability_gates"].as_bool() {
            p.ai_capability_gates = b;
        }
        if let Some(n) = v["ai_max_write_files"].as_u64() {
            p.ai_max_write_files = (n as u32).clamp(1, 50);
        }
        if let Some(b) = v["build_tasks_autodiscovery"].as_bool() {
            p.build_tasks_autodiscovery = b;
        }
        if let Some(b) = v["build_jump_first_error"].as_bool() {
            p.build_jump_first_error = b;
        }
        if let Some(b) = v["test_multi_lang_discovery"].as_bool() {
            p.test_multi_lang_discovery = b;
        }
        if let Some(b) = v["git_inline_hunks"].as_bool() {
            p.git_inline_hunks = b;
        }
        if let Some(b) = v["git_three_way_merge"].as_bool() {
            p.git_three_way_merge = b;
        }
        if let Some(b) = v["lsp_ssh_enabled"].as_bool() {
            p.lsp_ssh_enabled = b;
        }
        if let Some(s) = v["lsp_ssh_host"].as_str() {
            p.lsp_ssh_host = s.to_string();
        }
        if let Some(b) = v["web_preview_auto_reload"].as_bool() {
            p.web_preview_auto_reload = b;
        }
        if let Some(n) = v["repo_map_token_budget"].as_u64() {
            p.repo_map_token_budget = (n as u32).clamp(500, 32000);
        }
        if let Some(n) = v["ai_approval_policy"].as_u64() {
            p.ai_approval_policy = (n as u8).min(2);
        } else {
            p.ai_approval_policy = m.agent_mode.min(2);
        }
        if let Some(s) = v["ai_system_hint"].as_str() {
            p.ai_system_hint = s.to_string();
        }

        if let Some(b) = v["lsp_hover_popups"].as_bool() {
            p.lsp_hover_popups = b;
        }
        if let Some(n) = v["lsp_autocomplete_delay_ms"].as_u64() {
            p.lsp_autocomplete_delay_ms = (n as u32).clamp(0, 1000);
        }
        if let Some(b) = v["search_case_sensitive"].as_bool() {
            p.search_case_sensitive = b;
        }
        if let Some(b) = v["search_regex_default"].as_bool() {
            p.search_regex_default = b;
        }
        if let Some(b) = v["git_auto_refresh"].as_bool() {
            p.git_auto_refresh = b;
        }
        if let Some(b) = v["security_workspace_trust"].as_bool() {
            p.security_workspace_trust = b;
        }
        if let Some(b) = v["security_local_only_ai"].as_bool() {
            p.security_local_only_ai = b;
        }
        if let Some(b) = v["ext_auto_update"].as_bool() {
            p.ext_auto_update = b;
        }
        if let Some(n) = v["ext_page_size"].as_u64() {
            p.ext_page_size = (n as u32).clamp(10, 100);
        }
        if let Some(s) = v["ext_registry_url"].as_str() {
            p.ext_registry_url = s.to_string();
        }
        if let Some(b) = v["learning_mode"].as_bool() {
            p.learning_mode = b;
        }
        if let Some(b) = v["learning_context_budget"].as_bool() {
            p.learning_context_budget = b;
        }
        if let Some(b) = v["learning_explain_hooks"].as_bool() {
            p.learning_explain_hooks = b;
        }
        if let Some(b) = v["build_tasks_autodiscovery"].as_bool() {
            p.build_tasks_autodiscovery = b;
        }
        if let Some(b) = v["build_jump_first_error"].as_bool() {
            p.build_jump_first_error = b;
        }
        if let Some(b) = v["test_multi_lang_discovery"].as_bool() {
            p.test_multi_lang_discovery = b;
        }
        if let Some(b) = v["dap_auto_sync_vars"].as_bool() {
            p.dap_auto_sync_vars = b;
        }
        if let Some(b) = v["git_inline_hunks"].as_bool() {
            p.git_inline_hunks = b;
        }
        if let Some(b) = v["git_three_way_merge"].as_bool() {
            p.git_three_way_merge = b;
        }
        if let Some(b) = v["lsp_auto_recovery"].as_bool() {
            p.lsp_auto_recovery = b;
        }
        if let Some(b) = v["auto_installer_hints"].as_bool() {
            p.auto_installer_hints = b;
        }
        if let Some(b) = v["gui_designer_live_preview"].as_bool() { p.gui_designer_live_preview = b; }
        if let Some(b) = v["gui_designer_wrap_fn"].as_bool() { p.gui_designer_wrap_fn = b; }
        if let Some(s) = v["gui_designer_marker_tag"].as_str() { p.gui_designer_marker_tag = s.to_string(); }
        if let Some(b) = v["gui_designer_auto_sync"].as_bool() { p.gui_designer_auto_sync = b; }
        if let Some(b) = v["gui_designer_hot_reload"].as_bool() { p.gui_designer_hot_reload = b; }
        if let Some(b) = v["gui_designer_live_edit"].as_bool() { p.gui_designer_live_edit = b; }
        if let Some(b) = v["db_auto_discover"].as_bool() { p.db_auto_discover = b; }
        if let Some(s) = v["db_default_engine"].as_str() { p.db_default_engine = s.to_string(); }
        if let Some(b) = v["vars_resolve_templates"].as_bool() { p.vars_resolve_templates = b; }
        if let Some(b) = v["vars_export_env"].as_bool() { p.vars_export_env = b; }
        if let Some(s) = v["multi_ai_preset"].as_str() { p.multi_ai_preset = s.to_string(); }
        if let Some(n) = v["multi_ai_debate_rounds"].as_u64() { p.multi_ai_debate_rounds = (n as usize).clamp(1, 4); }
        if let Some(b) = v["multi_ai_use_all_models"].as_bool() { p.multi_ai_use_all_models = b; }
        if let Some(b) = v["multi_ai_auto_verify"].as_bool() { p.multi_ai_auto_verify = b; }
        if let Some(n) = v["multi_ai_max_write_ops"].as_u64() { p.multi_ai_max_write_ops = (n as usize).clamp(1, 100); }
        if let Some(s) = v["multi_ai_roles"].as_str() { p.multi_ai_roles = s.to_string(); }
        if let Some(s) = v["multi_ai_discourse_prompt"].as_str() { p.multi_ai_discourse_prompt = s.to_string(); }
        if let Some(s) = v["multi_ai_consensus_prompt"].as_str() { p.multi_ai_consensus_prompt = s.to_string(); }
        if let Some(s) = v["multi_ai_custom_role_prompt"].as_str() { p.multi_ai_custom_role_prompt = s.to_string(); }
        if let Some(b) = v["qa_fail_fast"].as_bool() { p.qa_fail_fast = b; }
        if let Some(s) = v["qa_write_report"].as_str() { p.qa_write_report = s.to_string(); }
        if let Some(b) = v["qa_check_hygiene"].as_bool() { p.qa_check_hygiene = b; }
        if let Some(b) = v["qa_check_build"].as_bool() { p.qa_check_build = b; }
        if let Some(b) = v["qa_check_tests"].as_bool() { p.qa_check_tests = b; }
        if let Some(n) = v["qa_max_file_lines"].as_u64() { p.qa_max_file_lines = (n as usize).min(5000); }
        if let Some(s) = v["qa_custom_build_cmd"].as_str() { p.qa_custom_build_cmd = s.to_string(); }
        if let Some(s) = v["qa_custom_test_cmd"].as_str() { p.qa_custom_test_cmd = s.to_string(); }
        if let Some(b) = v["qa_worktree_isolation"].as_bool() { p.qa_worktree_isolation = b; }
        if let Some(b) = v["sandbox_bwrap_enabled"].as_bool() {
            p.sandbox_bwrap_enabled = b;
        }
        if let Some(b) = v["sandbox_unshare_net"].as_bool() {
            p.sandbox_unshare_net = b;
        }
        if let Some(b) = v["sandbox_readonly_mounts"].as_bool() {
            p.sandbox_readonly_mounts = b;
        }
        if let Some(b) = v["security_strict_manifest_sig"].as_bool() {
            p.security_strict_manifest_sig = b;
        }
        if let Some(b) = v["ai_auto_router"].as_bool() {
            p.ai_auto_router = b;
        }
        if let Some(b) = v["ai_pipeline_enabled"].as_bool() {
            p.ai_pipeline_enabled = b;
        }
        if let Some(b) = v["ai_capability_gates"].as_bool() {
            p.ai_capability_gates = b;
        }
        if let Some(n) = v["ai_max_write_files"].as_u64() {
            p.ai_max_write_files = (n as u32).clamp(1, 50);
        }
        if let Some(b) = v["lsp_ssh_enabled"].as_bool() {
            p.lsp_ssh_enabled = b;
        }
        if let Some(s) = v["lsp_ssh_host"].as_str() {
            p.lsp_ssh_host = s.to_string();
        }
        if let Some(n) = v["lsp_ssh_timeout_ms"].as_u64() {
            p.lsp_ssh_timeout_ms = (n as u32).clamp(1000, 30000);
        }
        if let Some(b) = v["sync_lan_hub_enabled"].as_bool() {
            p.sync_lan_hub_enabled = b;
        }
        if let Some(n) = v["sync_lan_port"].as_u64() {
            p.sync_lan_port = (n as u32).clamp(1024, 65535);
        }
        if let Some(b) = v["sync_require_token"].as_bool() {
            p.sync_require_token = b;
        }
        if let Some(s) = v["sync_remote_url"].as_str() {
            p.sync_remote_url = s.to_string();
        }
        if let Some(b) = v["web_preview_auto_reload"].as_bool() {
            p.web_preview_auto_reload = b;
        }
        if let Some(b) = v["repo_map_respect_gitignore"].as_bool() {
            p.repo_map_respect_gitignore = b;
        }
        if let Some(n) = v["repo_map_token_budget"].as_u64() {
            p.repo_map_token_budget = (n as u32).clamp(500, 32000);
        }
        if let Some(s) = v["kb_inline_ai"].as_str() {
            p.kb_inline_ai = s.to_string();
        }
        if let Some(s) = v["kb_toggle_comment"].as_str() {
            p.kb_toggle_comment = s.to_string();
        }
        if let Some(s) = v["kb_move_line_up"].as_str() {
            p.kb_move_line_up = s.to_string();
        }
        if let Some(s) = v["kb_quick_open"].as_str() {
            p.kb_quick_open = s.to_string();
        }
        if let Some(s) = v["kb_run_build"].as_str() {
            p.kb_run_build = s.to_string();
        }
        if let Some(s) = v["kb_go_to_symbol"].as_str() {
            p.kb_go_to_symbol = s.to_string();
        }
        if let Some(s) = v["kb_toggle_terminal"].as_str() {
            p.kb_toggle_terminal = s.to_string();
        }
        if let Some(s) = v["kb_open_settings"].as_str() {
            p.kb_open_settings = s.to_string();
        }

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
        });

        p.set(ctx, m);
    }

    pub(super) fn write_into_map(
        &self,
        map: &mut serde_json::Map<String, serde_json::Value>,
        m: &CodeCraftModel,
    ) {
        use serde_json::json;
        map.insert("editor_font_family".into(), json!(self.font_family));
        map.insert("editor_line_height".into(), json!(self.line_height));
        map.insert("editor_insert_spaces".into(), json!(self.insert_spaces));
        map.insert("editor_line_numbers".into(), json!(self.line_numbers));
        map.insert("editor_cursor_style".into(), json!(self.cursor_style));
        map.insert("editor_cursor_blinking".into(), json!(self.cursor_blinking));
        map.insert(
            "editor_bracket_colorization".into(),
            json!(self.bracket_colorization),
        );
        map.insert("editor_html_auto_close".into(), json!(self.html_auto_close));
        map.insert("editor_commit_chars".into(), json!(self.commit_chars));
        map.insert("editor_minimap_width".into(), json!(self.minimap_width));
        map.insert("editor_font_ligatures".into(), json!(self.font_ligatures));
        map.insert(
            "editor_smooth_scrolling".into(),
            json!(self.smooth_scrolling),
        );
        map.insert(
            "editor_word_wrap_column".into(),
            json!(self.word_wrap_column),
        );
        map.insert(
            "editor_render_whitespace_mode".into(),
            json!(self.render_whitespace_mode),
        );
        map.insert(
            "editor_auto_closing_quotes".into(),
            json!(self.auto_closing_quotes),
        );

        map.insert("files_auto_save_mode".into(), json!(self.auto_save_mode));
        map.insert(
            "files_auto_save_delay_ms".into(),
            json!(self.auto_save_delay_ms),
        );
        map.insert("files_default_eol".into(), json!(self.default_eol));
        map.insert(
            "files_trim_trailing_ws".into(),
            json!(self.trim_trailing_ws),
        );
        map.insert(
            "files_insert_final_newline".into(),
            json!(self.insert_final_newline),
        );
        map.insert("files_exclude".into(), json!(self.files_exclude));
        map.insert("files_hot_exit".into(), json!(self.files_hot_exit));
        map.insert("files_encoding".into(), json!(self.files_encoding));
        map.insert(
            "files_max_search_kb".into(),
            json!(self.files_max_search_kb),
        );

        map.insert(
            "workbench_tab_group_mode".into(),
            json!(self.tab_group_mode),
        );
        map.insert(
            "workbench_tab_close_mode".into(),
            json!(self.tab_close_mode),
        );
        map.insert(
            "workbench_show_breadcrumbs".into(),
            json!(self.show_breadcrumbs),
        );
        map.insert(
            "workbench_show_status_bar".into(),
            json!(self.show_status_bar),
        );
        map.insert(
            "workbench_show_activity_bar".into(),
            json!(self.show_activity_bar),
        );
        map.insert(
            "window_confirm_before_close".into(),
            json!(self.confirm_before_close),
        );

        map.insert(
            "terminal_default_profile".into(),
            json!(m.default_shell_profile),
        );
        map.insert("terminal_scrollback".into(), json!(self.term_scrollback));
        map.insert(
            "terminal_cursor_style".into(),
            json!(self.term_cursor_style),
        );
        map.insert(
            "terminal_cursor_blink".into(),
            json!(self.term_cursor_blink),
        );
        map.insert("terminal_word_wrap".into(), json!(self.term_word_wrap));
        map.insert(
            "terminal_confirm_exit".into(),
            json!(self.term_confirm_exit),
        );
        map.insert("terminal_font_size".into(), json!(self.term_font_size));
        map.insert("terminal_cwd_mode".into(), json!(self.term_cwd_mode));
        map.insert("terminal_bell".into(), json!(self.term_bell));

        map.insert(
            "ai_include_diagnostics".into(),
            json!(self.ai_include_diagnostics),
        );
        map.insert(
            "ai_include_terminal".into(),
            json!(self.ai_include_terminal),
        );
        map.insert("ai_compact_tools".into(), json!(self.ai_compact_tools));
        map.insert(
            "ai_stream_responses".into(),
            json!(self.ai_stream_responses),
        );
        map.insert(
            "ai_max_context_lines".into(),
            json!(self.ai_max_context_lines),
        );
        map.insert("ai_temperature".into(), json!(self.ai_temperature));
        map.insert("ai_approval_policy".into(), json!(self.ai_approval_policy));
        map.insert("ai_system_hint".into(), json!(self.ai_system_hint));

        map.insert("lsp_hover_popups".into(), json!(self.lsp_hover_popups));
        map.insert(
            "lsp_autocomplete_delay_ms".into(),
            json!(self.lsp_autocomplete_delay_ms),
        );
        map.insert(
            "search_case_sensitive".into(),
            json!(self.search_case_sensitive),
        );
        map.insert(
            "search_regex_default".into(),
            json!(self.search_regex_default),
        );
        map.insert("git_auto_refresh".into(), json!(self.git_auto_refresh));
        map.insert(
            "security_workspace_trust".into(),
            json!(self.security_workspace_trust),
        );
        map.insert(
            "security_local_only_ai".into(),
            json!(self.security_local_only_ai),
        );
        map.insert("ext_auto_update".into(), json!(self.ext_auto_update));
        map.insert("ext_page_size".into(), json!(self.ext_page_size));
        map.insert("ext_registry_url".into(), json!(self.ext_registry_url));
        map.insert("learning_mode".into(), json!(self.learning_mode));
        map.insert(
            "learning_context_budget".into(),
            json!(self.learning_context_budget),
        );
        map.insert(
            "learning_explain_hooks".into(),
            json!(self.learning_explain_hooks),
        );
        map.insert(
            "build_tasks_autodiscovery".into(),
            json!(self.build_tasks_autodiscovery),
        );
        map.insert(
            "build_jump_first_error".into(),
            json!(self.build_jump_first_error),
        );
        map.insert(
            "test_multi_lang_discovery".into(),
            json!(self.test_multi_lang_discovery),
        );
        map.insert("dap_auto_sync_vars".into(), json!(self.dap_auto_sync_vars));
        map.insert("git_inline_hunks".into(), json!(self.git_inline_hunks));
        map.insert(
            "git_three_way_merge".into(),
            json!(self.git_three_way_merge),
        );
        map.insert("lsp_auto_recovery".into(), json!(self.lsp_auto_recovery));
        map.insert(
            "auto_installer_hints".into(),
            json!(self.auto_installer_hints),
        );
        map.insert("gui_designer_live_preview".into(), json!(self.gui_designer_live_preview));
        map.insert("gui_designer_wrap_fn".into(), json!(self.gui_designer_wrap_fn));
        map.insert("gui_designer_marker_tag".into(), json!(self.gui_designer_marker_tag));
        map.insert("gui_designer_auto_sync".into(), json!(self.gui_designer_auto_sync));
        map.insert("gui_designer_hot_reload".into(), json!(self.gui_designer_hot_reload));
        map.insert("gui_designer_live_edit".into(), json!(self.gui_designer_live_edit));
        map.insert("db_auto_discover".into(), json!(self.db_auto_discover));
        map.insert("db_default_engine".into(), json!(self.db_default_engine));
        map.insert("vars_resolve_templates".into(), json!(self.vars_resolve_templates));
        map.insert("vars_export_env".into(), json!(self.vars_export_env));
        map.insert("multi_ai_preset".into(), json!(self.multi_ai_preset));
        map.insert("multi_ai_debate_rounds".into(), json!(self.multi_ai_debate_rounds));
        map.insert("multi_ai_use_all_models".into(), json!(self.multi_ai_use_all_models));
        map.insert("multi_ai_auto_verify".into(), json!(self.multi_ai_auto_verify));
        map.insert("multi_ai_max_write_ops".into(), json!(self.multi_ai_max_write_ops));
        map.insert("multi_ai_roles".into(), json!(self.multi_ai_roles));
        map.insert("multi_ai_discourse_prompt".into(), json!(self.multi_ai_discourse_prompt));
        map.insert("multi_ai_consensus_prompt".into(), json!(self.multi_ai_consensus_prompt));
        map.insert("multi_ai_custom_role_prompt".into(), json!(self.multi_ai_custom_role_prompt));
        map.insert("qa_fail_fast".into(), json!(self.qa_fail_fast));
        map.insert("qa_write_report".into(), json!(self.qa_write_report));
        map.insert("qa_check_hygiene".into(), json!(self.qa_check_hygiene));
        map.insert("qa_check_build".into(), json!(self.qa_check_build));
        map.insert("qa_check_tests".into(), json!(self.qa_check_tests));
        map.insert("qa_max_file_lines".into(), json!(self.qa_max_file_lines));
        map.insert("qa_custom_build_cmd".into(), json!(self.qa_custom_build_cmd));
        map.insert("qa_custom_test_cmd".into(), json!(self.qa_custom_test_cmd));
        map.insert("qa_worktree_isolation".into(), json!(self.qa_worktree_isolation));
        map.insert(
            "sandbox_bwrap_enabled".into(),
            json!(self.sandbox_bwrap_enabled),
        );
        map.insert(
            "sandbox_unshare_net".into(),
            json!(self.sandbox_unshare_net),
        );
        map.insert(
            "sandbox_readonly_mounts".into(),
            json!(self.sandbox_readonly_mounts),
        );
        map.insert(
            "security_strict_manifest_sig".into(),
            json!(self.security_strict_manifest_sig),
        );
        map.insert("ai_auto_router".into(), json!(self.ai_auto_router));
        map.insert(
            "ai_pipeline_enabled".into(),
            json!(self.ai_pipeline_enabled),
        );
        map.insert(
            "ai_capability_gates".into(),
            json!(self.ai_capability_gates),
        );
        map.insert("ai_max_write_files".into(), json!(self.ai_max_write_files));
        map.insert("lsp_ssh_enabled".into(), json!(self.lsp_ssh_enabled));
        map.insert("lsp_ssh_host".into(), json!(self.lsp_ssh_host));
        map.insert("lsp_ssh_timeout_ms".into(), json!(self.lsp_ssh_timeout_ms));
        map.insert(
            "sync_lan_hub_enabled".into(),
            json!(self.sync_lan_hub_enabled),
        );
        map.insert("sync_lan_port".into(), json!(self.sync_lan_port));
        map.insert("sync_require_token".into(), json!(self.sync_require_token));
        map.insert("sync_remote_url".into(), json!(self.sync_remote_url));
        map.insert(
            "web_preview_auto_reload".into(),
            json!(self.web_preview_auto_reload),
        );
        map.insert(
            "repo_map_respect_gitignore".into(),
            json!(self.repo_map_respect_gitignore),
        );
        map.insert(
            "repo_map_token_budget".into(),
            json!(self.repo_map_token_budget),
        );
        map.insert("kb_inline_ai".into(), json!(self.kb_inline_ai));
        map.insert("kb_toggle_comment".into(), json!(self.kb_toggle_comment));
        map.insert("kb_move_line_up".into(), json!(self.kb_move_line_up));
        map.insert("kb_quick_open".into(), json!(self.kb_quick_open));
        map.insert("kb_run_build".into(), json!(self.kb_run_build));
        map.insert("kb_go_to_symbol".into(), json!(self.kb_go_to_symbol));
        map.insert("kb_toggle_terminal".into(), json!(self.kb_toggle_terminal));
        map.insert("kb_open_settings".into(), json!(self.kb_open_settings));
    }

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
        if let Some(s) = v["editor_font_family"].as_str() {
            p.font_family = s.to_string();
        }
        if let Some(n) = v["editor_line_height"].as_f64() {
            p.line_height = (n as f32).clamp(1.0, 2.5);
        }
        if let Some(b) = v["editor_insert_spaces"].as_bool() {
            p.insert_spaces = b;
        }
        if let Some(n) = v["editor_line_numbers"].as_u64() {
            p.line_numbers = (n as u8).min(2);
        }
        if let Some(n) = v["editor_word_wrap_column"].as_u64() {
            p.word_wrap_column = (n as u32).clamp(60, 200);
        }
        if let Some(n) = v["files_auto_save_mode"].as_u64() {
            p.auto_save_mode = (n as u8).min(2);
        }
        if let Some(s) = v["files_exclude"].as_str() {
            p.files_exclude = s.to_string();
        }
        if let Some(s) = v["terminal_default_profile"].as_str() {
            m.default_shell_profile = s.to_string();
        }
        if let Some(n) = v["terminal_scrollback"].as_u64() {
            p.term_scrollback = (n as u32).clamp(200, 50000);
        }
        if let Some(f) = v["ai_temperature"].as_f64() {
            p.ai_temperature = (f as f32).clamp(0.0, 1.2);
        }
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
