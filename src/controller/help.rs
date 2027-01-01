use crate::editor::EditorTab;
use crate::model::CodeCraftModel;
use eframe::egui;


pub fn open_url_in_browser(m: &mut CodeCraftModel, url: &str) {
    match crate::platform::open_external(url) {
        Ok(_) => {
            m.status_message = format!("{} {}", m.strings.t("tr.opened_34f3c0"), url);
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.t("tr.browser_error_2dd1e4"), e);
        }
    }
}

fn open_help_tab(m: &mut CodeCraftModel, title: &str, content: String) {
    if let Some(existing_idx) = m.tabs.iter().position(|t| t.path.is_none() && t.title == title) {
        m.tabs[existing_idx].content = content;
        m.tabs[existing_idx].dirty = false;
        m.tabs[existing_idx].sync_rope();
        m.active_tab = existing_idx;
        m.welcome_active = false;
        if let Some(g) = m.groups.get_mut(m.active_group) {
            if let Some(pos) = g.tabs.iter().position(|&i| i == existing_idx) {
                g.active_tab = pos;
            } else {
                g.tabs.push(existing_idx);
                g.active_tab = g.tabs.len() - 1;
            }
        }
        return;
    }

    let mut tab = EditorTab::new_untitled(0);
    tab.title = title.to_string();
    tab.content = content;
    tab.dirty = false;
    tab.sync_rope();
    m.tabs.push(tab);
    let idx = m.tabs.len() - 1;
    m.active_tab = idx;
    m.welcome_active = false;
    if let Some(g) = m.groups.get_mut(m.active_group) {
        g.tabs.push(idx);
        g.active_tab = g.tabs.len() - 1;
    }
}

pub fn help_open_playground(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.editor_playground_rs_7cb4f9");
    let body = m.strings.t("tr.codecraft_interactive_editor_playground_try_out_yo_f4fd20");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_shortcuts_ref(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.keyboard_shortcuts_md_505507");
    let body = m.strings.t("tr.codecraft_keyboard_shortcuts_file_ctrl_n_new_text__41ea15");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_release_notes(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.release_notes_md_06c01e");
    let body = m.strings.t("tr.codecraft_v0_1_0_release_notes_pure_rust_egui_nati_8f68e7");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_tips(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.tips_and_tricks_md_7e58b4");
    let body = m.strings.t("tr.codecraft_tips_tricks_1_quick_file_switch_press_ct_8c02d1");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_accessibility(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.accessibility_md_22a6e8");
    let body = m.strings.t("tr.accessibility_in_codecraft_high_contrast_dark_them_3267be");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_license(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.license_txt_61e0bd");
    let body = "CodeCraft — Dual-Licensed under MIT OR Apache-2.0\nCopyright (c) René Wallburg (MrSyreal)\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, subject to the MIT or Apache-2.0 license terms.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND.\n\nRepository: https://github.com/MrSyreal/CodeCraft\n";
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_privacy(m: &mut CodeCraftModel) {
    let title = m.strings.t("tr.privacy_statement_md_b38319");
    let body = m.strings.t("tr.codecraft_privacy_statement_local_first_zero_telem_6c0ed2");
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_process_explorer(m: &mut CodeCraftModel) {
    let pid = std::process::id();
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let mut rss = String::from("n/a");
    let mut threads = String::from("n/a");
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(v) = line.strip_prefix("VmRSS:") {
                rss = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Threads:") {
                threads = v.trim().to_string();
            }
        }
    }
    let ws = m
        .workspace_root
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "-".to_string());
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();

    let report = format!(
        "=== CodeCraft Process Explorer ===\n\nPID:              {}\nExecutable:       {}\nMemory (VmRSS):   {}\nThreads:          {}\nWorkspace:        {}\nOpen Tabs:        {}\nEditor Groups:    {}\nBreakpoints:      {}\nAuto Save:        {}\nWord Wrap:        {}\n",
        pid, exe, rss, threads, ws, m.tabs.len(), m.groups.len(), bp_count, m.auto_save, m.word_wrap
    );
    open_help_tab(m, m.strings.t("tr.process_explorer_txt_6250fb"), report);
}

#[allow(unused_variables)]
pub fn is_devtools_enabled(ctx: &egui::Context) -> bool {
    #[cfg(debug_assertions)]
    {
        ctx.style().debug.debug_on_hover
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[allow(unused_variables)]
pub fn help_toggle_devtools(m: &mut CodeCraftModel, ctx: &egui::Context) {
    #[cfg(debug_assertions)]
    {
        let next = !ctx.style().debug.debug_on_hover;
        ctx.style_mut(|s| s.debug.debug_on_hover = next);
        m.status_message = if next {
            m.strings.t("tr.developer_tools_egui_inspector_enabled_ed3b67").to_string()
        } else {
            m.strings.t("tr.developer_tools_disabled_dd0046").to_string()
        };
    }
    #[cfg(not(debug_assertions))]
    {
        help_open_process_explorer(m);
        m.status_message = m.strings.t("tr.egui_inspector_is_only_available_in_debug_builds_c_7437bb").to_string();
    }
}

