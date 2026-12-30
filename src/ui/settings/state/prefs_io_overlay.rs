use super::prefs::IdePrefs;
use crate::model::CodeCraftModel;
use eframe::egui;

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
