use super::widgets::{matches_setting, setting_card};
use crate::model::CodeCraftModel;
use eframe::egui;

pub(super) fn apply_ui_zoom(ctx: &egui::Context, level: i32) {
    let clamped = level.clamp(-4, 10);
    let factor = (1.0 + (clamped as f32) * 0.1).clamp(0.6, 2.0);
    ctx.set_pixels_per_point(factor);
}

#[allow(dead_code)]
pub(super) fn render_editor_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "files.autoSave.toggle",
        &["autosave", "auto save", "files.autosave", "speichern"],
    ) {
        let mut reset = false;
        let modified = m.auto_save;
        let lbl = m
            .strings
            .tr("Enable Auto Save", "Automatisch speichern aktivieren");
        shown += setting_card(
            ui,
            "files.autoSave.toggle",
            m.strings
                .tr("Files: Auto Save", "Dateien: Automatisch speichern"),
            m.strings.tr(
                "Automatically save dirty files when changes are made.",
                "Speichert geänderte Dateien automatisch bei Änderungen.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.auto_save, lbl);
            },
        );
        if reset {
            m.auto_save = false;
        }
    }
    shown
}

pub(super) fn render_workbench_flags(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if q.is_empty() {
        super::sections::maybe_scroll_anchor(ui, ctx, "win_zoom");
    }
    if matches_setting(
        q,
        "window.zoomLevel",
        &["zoom", "window.zoomlevel", "scale", "skalierung"],
    ) {
        let mut reset = false;
        let prev = m.ui_zoom_level;
        let modified = m.ui_zoom_level != 0;
        shown += setting_card(
            ui,
            "window.zoomLevel",
            m.strings.tr("Window: Zoom Level", "Fenster: Zoom-Stufe"),
            m.strings.tr(
                "Adjust the UI zoom level (-4 to +10, 10% per step).",
                "Passt die UI-Skalierung an (-4 bis +10, 10 % pro Schritt).",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut m.ui_zoom_level, -4..=10).suffix("x10%"));
                    if ui.small_button("100%").clicked() {
                        m.ui_zoom_level = 0;
                    }
                });
            },
        );
        if reset {
            m.ui_zoom_level = 0;
        }
        if m.ui_zoom_level != prev {
            apply_ui_zoom(ctx, m.ui_zoom_level);
        }
    }
    if matches_setting(
        q,
        "workbench.panelsAndStartup",
        &[
            "sidebar",
            "panels",
            "welcome",
            "seitenleiste",
            "willkommen",
            "chat",
        ],
    ) {
        let mut reset = false;
        let modified = !m.show_left_sidebar || !m.show_right_chat || !m.show_bottom_panel;
        let l1 = m.strings.tr("Explorer Sidebar", "Explorer-Seitenleiste");
        let l2 = m.strings.tr("Agent Chat Panel", "Agenten-Chat-Panel");
        let l3 = m.strings.tr("Bottom Panel", "Unteres Panel");
        let l4 = m
            .strings
            .tr("Show Welcome Page", "Willkommensseite anzeigen");
        shown += setting_card(
            ui,
            "workbench.panelsAndStartup",
            m.strings.tr("Panels & Startup", "Panels & Startverhalten"),
            m.strings.tr(
                "Toggle primary workbench panels and welcome page visibility.",
                "Blendet Hauptbereiche und die Willkommensseite ein oder aus.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(&mut m.show_left_sidebar, l1);
                    ui.checkbox(&mut m.show_right_chat, l2);
                    ui.checkbox(&mut m.show_bottom_panel, l3);
                    ui.checkbox(&mut m.welcome_active, l4);
                });
            },
        );
        if reset {
            m.show_left_sidebar = true;
            m.show_right_chat = true;
            m.show_bottom_panel = true;
        }
    }
    shown
}

#[allow(dead_code)]
pub(super) fn render_chat_flags(ui: &mut egui::Ui, m: &mut CodeCraftModel, q: &str) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "chat.agent.quickFlags",
        &[
            "autocomplete",
            "context",
            "autopilot",
            "agent",
            "ki",
            "rollen",
        ],
    ) {
        let mut reset = false;
        let modified = !m.status_autocomplete || !m.attach_active_tab || m.auto_pilot;
        let l1 = m
            .strings
            .tr("Status Bar Autocomplete", "Autocomplete in Statusleiste");
        let l2 = m.strings.tr(
            "Attach Active File to Chat",
            "Aktive Datei an Chat anhängen",
        );
        let l3 = m.strings.tr(
            "Agent Autopilot (Auto-Approve)",
            "Agenten-Autopilot (Auto-Freigabe)",
        );
        shown += setting_card(
            ui,
            "chat.agent.quickFlags",
            m.strings
                .tr("Chat & Agent Behavior", "Chat- & Agentenverhalten"),
            m.strings.tr(
                "Control completion popups, context attachment, and autonomous execution.",
                "Steuert Autocomplete-Popups, Dateikontext und autonome Ausführung.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.checkbox(&mut m.status_autocomplete, l1);
                ui.checkbox(&mut m.attach_active_tab, l2);
                if ui.checkbox(&mut m.auto_pilot, l3).changed() {
                    m.agent_mode = if m.auto_pilot { 2 } else { 1 };
                }
            },
        );
        if reset {
            m.status_autocomplete = true;
            m.attach_active_tab = true;
            m.auto_pilot = false;
            m.agent_mode = 1;
        }
    }
    shown
}

pub(super) fn render_ide_editor_options(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "editor.formattingAndView",
        &[
            "wordwrap",
            "word wrap",
            "wrap",
            "whitespace",
            "minimap",
            "format",
            "umbruch",
            "formatieren",
        ],
    ) {
        let mut reset = false;
        let mut word_wrap = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_word_wrap"))
                .unwrap_or(true)
        });
        let mut render_ws = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_render_whitespace"))
                .unwrap_or(false)
        });
        let mut minimap = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_minimap"))
                .unwrap_or(true)
        });
        let mut format_on_save = ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("cc_format_on_save"))
                .unwrap_or(false)
        });
        let modified = !word_wrap || render_ws || !minimap || format_on_save;
        let mut changed = false;
        let l1 = m.strings.tr("Word Wrap", "Zeilenumbruch");
        let l2 = m.strings.tr("Render Whitespace", "Leerzeichen anzeigen");
        let l3 = m.strings.tr("Minimap", "Minimap");
        let l4 = m.strings.tr("Format on Save", "Beim Speichern formatieren");
        shown += setting_card(
            ui,
            "editor.formattingAndView",
            m.strings.tr(
                "Editor: Formatting & View",
                "Editor: Formatierung & Ansicht",
            ),
            m.strings.tr(
                "Editor preferences (persisted in settings.json).",
                "Editor-Optionen (gespeichert in settings.json).",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    changed |= ui.checkbox(&mut word_wrap, l1).changed();
                    changed |= ui.checkbox(&mut render_ws, l2).changed();
                    changed |= ui.checkbox(&mut minimap, l3).changed();
                    changed |= ui.checkbox(&mut format_on_save, l4).changed();
                });
            },
        );
        if reset {
            word_wrap = true;
            render_ws = false;
            minimap = true;
            format_on_save = false;
            changed = true;
        }
        if changed {
            ctx.data_mut(|d| {
                d.insert_temp(egui::Id::new("cc_word_wrap"), word_wrap);
                m.word_wrap = word_wrap;
                d.insert_temp(egui::Id::new("cc_render_whitespace"), render_ws);
                d.insert_temp(egui::Id::new("cc_minimap"), minimap);
                d.insert_temp(egui::Id::new("cc_format_on_save"), format_on_save);
            });
        }
    }
    shown
}

#[allow(dead_code)]
pub(super) fn render_ide_terminal_options(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    q: &str,
) -> usize {
    let mut shown = 0usize;
    if matches_setting(
        q,
        "terminal.integrated.fontSize",
        &["terminal", "font", "schrift", "shell"],
    ) {
        let mut reset = false;
        let mut term_font = ctx.data(|d| {
            d.get_temp::<f32>(egui::Id::new("cc_term_font_size"))
                .unwrap_or(13.0)
        });
        let modified = (term_font - 13.0).abs() > 0.05;
        let mut changed = false;
        shown += setting_card(
            ui,
            "terminal.integrated.fontSize",
            m.strings
                .tr("Terminal: Font Size", "Terminal: Schriftgröße"),
            m.strings.tr(
                "Integrated terminal font size in pixels.",
                "Schriftgröße des integrierten Terminals in Pixeln.",
            ),
            modified,
            false,
            &mut reset,
            |ui| {
                changed = ui
                    .add(egui::Slider::new(&mut term_font, 10.0..=22.0).suffix(" px"))
                    .changed();
            },
        );
        if reset {
            term_font = 13.0;
            changed = true;
        }
        if changed {
            ctx.data_mut(|d| d.insert_temp(egui::Id::new("cc_term_font_size"), term_font));
        }
    }
    shown
}
