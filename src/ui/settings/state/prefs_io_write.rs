use super::prefs::IdePrefs;
use crate::model::CodeCraftModel;

impl IdePrefs {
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
        map.insert("editor_inlay_hints".into(), json!(self.editor_inlay_hints));
        map.insert("editor_signature_help".into(), json!(self.editor_signature_help));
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
}
