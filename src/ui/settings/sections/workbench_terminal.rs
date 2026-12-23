use eframe::egui::{self, RichText};
use crate::model::CodeCraftModel;
use super::super::prefs::IdePrefs;
use super::super::widgets::{matches_setting, setting_card};

#[allow(clippy::too_many_arguments)]
pub(super) fn render(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    p: &mut IdePrefs,
    def: &IdePrefs,
    cat: usize,
    sub: &str,
    q: &str,
    only_modified: bool,
    workspace_scope: bool,
) -> usize {
    let _ = (ctx, workspace_scope);
    let mut shown = 0usize;
    let searching = !q.is_empty() || only_modified;
    let in_sub = |tag: &str| -> bool { searching || sub.is_empty() || sub == tag };
    let _ = &in_sub;

    // --------------------------------------------------------------
    // WORKBENCH & TABS (cat 3, cat 4, cat 0 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 3 || cat == 0 {
        if in_sub("wb_tabs") && matches_setting(q, "workbench.editor.tabGrouping", &["workbench.editor.tabs", "tab", "group", "gruppierung", "ordner", "typ", "overflow"]) {
            let mut reset = false;
            let modified = p.tab_group_mode != def.tab_group_mode || p.tab_close_mode != def.tab_close_mode;
            shown += setting_card(
                ui,
                "workbench.editor.tabGrouping",
                m.strings.tr("Workbench: Editor Tab Grouping & Overflow", "Workbench: Tab-Gruppierung & Verhalten"),
                m.strings.tr("Group open editor tabs by folder or file type with color markers (synced with the tab bar).", "Gruppiert offene Editor-Tabs nach Ordner oder Dateityp mit Farbstreifen (direkt synchron mit der Tab-Leiste)."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(m.strings.tr("Grouping:", "Gruppierung:")).size(11.5));
                        ui.selectable_value(&mut p.tab_group_mode, 0, m.strings.tr("None", "Aus"));
                        ui.selectable_value(&mut p.tab_group_mode, 1, m.strings.tr("By Folder", "Nach Ordner"));
                        ui.selectable_value(&mut p.tab_group_mode, 2, m.strings.tr("By File Type", "Nach Dateityp"));
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(m.strings.tr("Close Button:", "Schließen-Symbol:")).size(11.5));
                        ui.selectable_value(&mut p.tab_close_mode, 0, m.strings.tr("Always", "Immer"));
                        ui.selectable_value(&mut p.tab_close_mode, 1, m.strings.tr("Active Tab Only", "Nur aktiver Tab"));
                    });
                },
            );
            if reset {
                p.tab_group_mode = def.tab_group_mode;
                p.tab_close_mode = def.tab_close_mode;
            }
        }
    }

    if searching || cat == 3 || cat == 4 {
        if in_sub("wb_chrome") && matches_setting(q, "workbench.chrome", &["workbench.layout", "breadcrumbs", "status", "activity", "close", "bestätigung"]) {
            let mut reset = false;
            let modified = p.show_breadcrumbs != def.show_breadcrumbs
                || p.show_status_bar != def.show_status_bar
                || p.show_activity_bar != def.show_activity_bar
                || p.confirm_before_close != def.confirm_before_close;
            shown += setting_card(
                ui,
                "workbench.chrome",
                m.strings.tr("Workbench: Chrome & Window Confirmation", "Workbench: Leisten & Schließen-Schutz"),
                m.strings.tr("Configure visibility of workbench chrome bars and unsaved-file prompts.", "Steuert Sichtbarkeit der Workbench-Leisten und Rückfrage bei ungespeicherten Tabs."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut p.show_breadcrumbs, "Breadcrumbs");
                        ui.checkbox(&mut p.show_status_bar, m.strings.tr("Status Bar", "Statusleiste"));
                        ui.checkbox(&mut p.show_activity_bar, m.strings.tr("Activity Bar", "Aktivitätsleiste"));
                        ui.checkbox(&mut p.confirm_before_close, m.strings.tr("Confirm Unsaved Close", "Bei ungespeicherten Tabs fragen"));
                    });
                },
            );
            if reset {
                p.show_breadcrumbs = def.show_breadcrumbs;
                p.show_status_bar = def.show_status_bar;
                p.show_activity_bar = def.show_activity_bar;
                p.confirm_before_close = def.confirm_before_close;
            }
        }
    }

    // --------------------------------------------------------------
    // TERMINAL (cat 11 oder Suche)
    // --------------------------------------------------------------
    if searching || cat == 11 {
        if in_sub("term_profile") && matches_setting(q, "terminal.integrated.defaultProfile.linux", &["terminal.integrated.defaultprofile", "shell", "bash", "zsh", "python", "profil"]) {
            let mut reset = false;
            shown += setting_card(
                ui,
                "terminal.integrated.defaultProfile.linux",
                m.strings.tr("Terminal: Default Shell Profile", "Terminal: Standard-Shell-Profil"),
                m.strings.tr("Default shell launched when creating a new integrated terminal.", "Standard-Shell für neue integrierte Terminals."),
                m.default_shell_profile != "bash",
                only_modified,
                &mut reset,
                |ui| {
                    ui.horizontal(|ui| {
                        for prof in ["bash", "zsh", "sh", "python3"] {
                            if ui.selectable_label(m.default_shell_profile == prof, prof).clicked() {
                                m.default_shell_profile = prof.to_string();
                            }
                        }
                    });
                },
            );
            if reset { m.default_shell_profile = "bash".to_string(); }
        }

        if in_sub("term_behavior") && matches_setting(q, "terminal.integrated.scrollback", &["terminal.integrated.scrollback", "scrollback", "puffer", "zeilen", "cursor", "wrap"]) {
            let mut reset = false;
            let modified = p.term_scrollback != def.term_scrollback
                || p.term_cursor_style != def.term_cursor_style
                || p.term_cursor_blink != def.term_cursor_blink
                || p.term_word_wrap != def.term_word_wrap
                || p.term_confirm_exit != def.term_confirm_exit;
            shown += setting_card(
                ui,
                "terminal.integrated.scrollback",
                m.strings.tr("Terminal: Scrollback, Cursor & Behavior", "Terminal: Scrollback, Cursor & Verhalten"),
                m.strings.tr("Maximum buffered terminal lines, cursor style, wrapping, and close prompt.", "Maximale Zeilen im Terminal-Puffer, Cursor-Form, Zeilenumbruch und Schließen-Bestätigung."),
                modified,
                only_modified,
                &mut reset,
                |ui| {
                    ui.add(egui::Slider::new(&mut p.term_scrollback, 200..=20000).suffix(" lines"));
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.selectable_value(&mut p.term_cursor_style, 0, "Block");
                        ui.selectable_value(&mut p.term_cursor_style, 1, m.strings.tr("Line", "Linie"));
                        ui.selectable_value(&mut p.term_cursor_style, 2, m.strings.tr("Underline", "Unterstrich"));
                        ui.add_space(8.0);
                        ui.checkbox(&mut p.term_cursor_blink, m.strings.tr("Blink", "Blinkend"));
                        ui.checkbox(&mut p.term_word_wrap, m.strings.tr("Word Wrap", "Zeilenumbruch"));
                        ui.checkbox(&mut p.term_confirm_exit, m.strings.tr("Confirm on Kill", "Vor Beenden fragen"));
                    });
                },
            );
            if reset {
                p.term_scrollback = def.term_scrollback;
                p.term_cursor_style = def.term_cursor_style;
                p.term_cursor_blink = def.term_cursor_blink;
                p.term_word_wrap = def.term_word_wrap;
                p.term_confirm_exit = def.term_confirm_exit;
            }
        }
    }

    shown
}
