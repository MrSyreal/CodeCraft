use super::prefs;
use eframe::egui;

pub fn editor_minimap_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("cc_minimap"))
            .unwrap_or(true)
    })
}

pub fn terminal_font_size(ctx: &egui::Context) -> f32 {
    ctx.data(|d| {
        d.get_temp::<f32>(egui::Id::new("cc_term_font_size"))
            .unwrap_or(13.0)
    })
    .clamp(10.0, 22.0)
}

pub fn workbench_show_status_bar(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).show_status_bar
}

pub fn workbench_show_activity_bar(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).show_activity_bar
}

pub fn workbench_show_breadcrumbs(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).show_breadcrumbs
}

pub fn workbench_tab_close_active_only(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).tab_close_mode == 1
}

pub fn editor_line_numbers_mode(ctx: &egui::Context) -> u8 {
    prefs::IdePrefs::get(ctx).line_numbers
}

pub fn editor_minimap_width(ctx: &egui::Context) -> f32 {
    prefs::IdePrefs::get(ctx).minimap_width.clamp(40.0, 110.0)
}

pub fn live_files_trim_trailing_ws() -> bool {
    prefs::live_trim_trailing_ws()
}

pub fn live_files_insert_final_newline() -> bool {
    prefs::live_insert_final_newline()
}

pub fn live_files_default_eol() -> u8 {
    prefs::live_default_eol()
}

pub fn live_editor_insert_spaces() -> bool {
    prefs::live_insert_spaces()
}

pub fn live_editor_tab_size() -> usize {
    prefs::live_tab_size()
}

pub fn live_terminal_scrollback() -> usize {
    prefs::live_term_scrollback()
}

#[allow(dead_code)]
pub fn editor_inlay_hints_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("setting_editor_inlay_hints"))
            .unwrap_or(true)
    })
}

#[allow(dead_code)]
pub fn editor_signature_help_enabled(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("setting_editor_signature_help"))
            .unwrap_or(true)
    })
}

#[allow(dead_code)]
pub fn ai_temperature(ctx: &egui::Context) -> f32 {
    prefs::IdePrefs::get(ctx).ai_temperature.clamp(0.0, 1.2)
}

#[allow(dead_code)]
pub fn ai_system_hint(ctx: &egui::Context) -> String {
    prefs::IdePrefs::get(ctx).ai_system_hint
}

#[allow(dead_code)]
pub fn ai_auto_router_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).ai_auto_router
}

#[allow(dead_code)]
pub fn ai_pipeline_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).ai_pipeline_enabled
}

#[allow(dead_code)]
pub fn ai_capability_gates_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).ai_capability_gates
}

#[allow(dead_code)]
pub fn ai_max_write_files(ctx: &egui::Context) -> usize {
    prefs::IdePrefs::get(ctx).ai_max_write_files.clamp(1, 50) as usize
}

#[allow(dead_code)]
pub fn learning_mode_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).learning_mode
}

#[allow(dead_code)]
pub fn build_tasks_autodiscovery(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).build_tasks_autodiscovery
}

#[allow(dead_code)]
pub fn build_jump_first_error(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).build_jump_first_error
}

#[allow(dead_code)]
pub fn test_multi_lang_discovery(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).test_multi_lang_discovery
}

#[allow(dead_code)]
pub fn git_inline_hunks_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).git_inline_hunks
}

#[allow(dead_code)]
pub fn git_three_way_merge_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).git_three_way_merge
}

#[allow(dead_code)]
pub fn lsp_auto_recovery_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).lsp_auto_recovery
}

#[allow(dead_code)]
pub fn sandbox_bwrap_enabled(ctx: &egui::Context) -> bool {
    prefs::IdePrefs::get(ctx).sandbox_bwrap_enabled
}

#[allow(dead_code)]
pub fn repo_map_token_budget(ctx: &egui::Context) -> usize {
    prefs::IdePrefs::get(ctx)
        .repo_map_token_budget
        .clamp(500, 32000) as usize
}

#[allow(dead_code)]
pub fn ext_page_size(ctx: &egui::Context) -> usize {
    prefs::IdePrefs::get(ctx).ext_page_size.clamp(10, 100) as usize
}
