use eframe::egui::{self};
use crate::model::CodeCraftModel;
use super::widgets::{matches_query, setting_header};

pub(super) fn apply_ui_zoom(ctx: &egui::Context, level: i32) {
    let clamped = level.clamp(-4, 10);
    let factor = (1.0 + (clamped as f32) * 0.1).clamp(0.6, 2.0);
    ctx.set_pixels_per_point(factor);
}

pub(super) fn render_editor_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_query(q, &["autosave", "auto save", "files.autosave", "speichern"]) {
        setting_header(
            ui,
            m.strings.tr("Files: Auto Save", "Dateien: Automatisch speichern"),
            m.strings.tr(
                "Automatically save dirty files when changes are made.",
                "Speichert geänderte Dateien automatisch bei Änderungen.",
            ),
        );
        ui.checkbox(&mut m.auto_save, m.strings.tr("Enable Auto Save", "Automatisch speichern aktivieren"));
        shown += 1;
    }
    shown
}

pub(super) fn render_workbench_flags(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_query(q, &["zoom", "window.zoomlevel", "scale", "skalierung"]) {
        ui.add_space(6.0);
        setting_header(
            ui,
            m.strings.tr("Window: Zoom Level", "Fenster: Zoom-Stufe"),
            m.strings.tr(
                "Adjust the UI zoom level (-4 to +10, 10% per step).",
                "Passt die UI-Skalierung an (-4 bis +10, 10 % pro Schritt).",
            ),
        );
        let prev = m.ui_zoom_level;
        ui.horizontal(|ui| {
            ui.add(egui::Slider::new(&mut m.ui_zoom_level, -4..=10).suffix("x10%"));
            if ui.small_button("100%").clicked() {
                m.ui_zoom_level = 0;
            }
        });
        if m.ui_zoom_level != prev {
            apply_ui_zoom(ctx, m.ui_zoom_level);
        }
        shown += 1;
    }
    if matches_query(q, &["sidebar", "panels", "welcome", "seitenleiste", "willkommen", "chat"]) {
        ui.add_space(6.0);
        setting_header(
            ui,
            m.strings.tr("Panels & Startup", "Panels & Startverhalten"),
            m.strings.tr(
                "Toggle primary workbench panels and welcome page visibility.",
                "Blendet Hauptbereiche und die Willkommensseite ein oder aus.",
            ),
        );
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut m.show_left_sidebar, m.strings.tr("Explorer Sidebar", "Explorer-Seitenleiste"));
            ui.checkbox(&mut m.show_right_chat, m.strings.tr("Agent Chat Panel", "Agenten-Chat-Panel"));
            ui.checkbox(&mut m.show_bottom_panel, m.strings.tr("Bottom Panel", "Unteres Panel"));
            ui.checkbox(&mut m.welcome_active, m.strings.tr("Show Welcome Page", "Willkommensseite anzeigen"));
        });
        shown += 1;
    }
    shown
}

pub(super) fn render_chat_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_query(q, &["autocomplete", "context", "autopilot", "agent", "ki", "rollen"]) {
        ui.add_space(6.0);
        setting_header(
            ui,
            m.strings.tr("Chat & Agent Behavior", "Chat- & Agentenverhalten"),
            m.strings.tr(
                "Control completion popups, context attachment, and autonomous execution.",
                "Steuert Autocomplete-Popups, Dateikontext und autonome Ausführung.",
            ),
        );
        ui.checkbox(&mut m.status_autocomplete, m.strings.tr("Status Bar Autocomplete", "Autocomplete in Statusleiste"));
        ui.checkbox(&mut m.attach_active_tab, m.strings.tr("Attach Active File to Chat", "Aktive Datei an Chat anhängen"));
        if ui.checkbox(&mut m.auto_pilot, m.strings.tr("Agent Autopilot (Auto-Approve)", "Agenten-Autopilot (Auto-Freigabe)")).changed() {
            m.agent_mode = if m.auto_pilot { 2 } else { 1 };
        }
        shown += 1;
    }
    shown
}

pub(super) fn render_ide_editor_options(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_query(q, &["wordwrap", "word wrap", "wrap", "whitespace", "minimap", "format", "umbruch", "formatieren"]) {
        ui.add_space(6.0);
        setting_header(
            ui,
            m.strings.tr("Editor: Formatting & View", "Editor: Formatierung & Ansicht"),
            m.strings.tr(
                "Editor preferences (persisted in settings.json).",
                "Editor-Optionen (gespeichert in settings.json).",
            ),
        );
        let mut word_wrap = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_word_wrap")).unwrap_or(true));
        let mut render_ws = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_render_whitespace")).unwrap_or(false));
        let mut minimap = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_minimap")).unwrap_or(true));
        let mut format_on_save = ctx.data(|d| d.get_temp::<bool>(egui::Id::new("cc_format_on_save")).unwrap_or(false));
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            changed |= ui.checkbox(&mut word_wrap, m.strings.tr("Word Wrap", "Zeilenumbruch")).changed();
            changed |= ui.checkbox(&mut render_ws, m.strings.tr("Render Whitespace", "Leerzeichen anzeigen")).changed();
            changed |= ui.checkbox(&mut minimap, m.strings.tr("Minimap", "Minimap")).changed();
            changed |= ui.checkbox(&mut format_on_save, m.strings.tr("Format on Save", "Beim Speichern formatieren")).changed();
        });
        if changed {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("cc_word_wrap"), word_wrap); m.word_wrap = word_wrap;
                d.insert_temp(egui::Id::new("cc_render_whitespace"), render_ws);
                d.insert_temp(egui::Id::new("cc_minimap"), minimap);
                d.insert_temp(egui::Id::new("cc_format_on_save"), format_on_save);
            });
        }
        shown += 1;
    }
    shown
}

pub(super) fn render_ide_terminal_options(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_query(q, &["terminal", "font", "schrift", "shell"]) {
        ui.add_space(6.0);
        setting_header(
            ui,
            m.strings.tr("Terminal: Font Size", "Terminal: Schriftgröße"),
            m.strings.tr("Integrated terminal font size in pixels.", "Schriftgröße des integrierten Terminals in Pixeln."),
        );
        let mut term_font = ctx.data(|d| d.get_temp::<f32>(egui::Id::new("cc_term_font_size")).unwrap_or(13.0));
        if ui.add(egui::Slider::new(&mut term_font, 10.0..=22.0).suffix(" px")).changed() {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_term_font_size"), term_font));
        }
        shown += 1;
    }
    shown
}
