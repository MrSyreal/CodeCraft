mod terminal_actions;

use eframe::egui::{self, RichText};
use crate::model::{BottomTab, CodeCraftModel};

#[allow(unused_imports)]
use super::widgets::*;

pub(super) fn render_header(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    let row_w = ui.available_width();
    let is_term = matches!(m.bottom_tab, BottomTab::Terminal);

    // Rechts (Terminal-Aktionen): 4 = Voll, 3 = ohne bash-Badge, 2 = ohne Split/Kill, 1 = nur × + •••, 0 = ☰
    let term_stage: usize = if !is_term {
        if row_w >= 260.0 { 4 } else { 0 }
    } else if row_w >= 740.0 {
        4
    } else if row_w >= 600.0 {
        3
    } else if row_w >= 470.0 {
        2
    } else if row_w >= 340.0 {
        1
    } else {
        0
    };

    let right_reserve: f32 = if !is_term {
        34.0
    } else {
        match term_stage {
            4 => 255.0,
            3 => 172.0,
            2 => 116.0,
            1 => 64.0,
            _ => 34.0,
        }
    };

    let tabs: [(BottomTab, &str, f32); 9] = [
        (BottomTab::Problems, m.strings.tr("Problems", "Probleme"), 76.0),
        (BottomTab::Output, m.strings.tr("Output", "Ausgabe"), 72.0),
        (BottomTab::DebugConsole, m.strings.tr("Debug Console", "Debugging-Konsole"), 136.0),
        (BottomTab::Terminal, "Terminal", 72.0),
        (BottomTab::Ports, "Ports", 54.0),
        (BottomTab::References, m.strings.tr("References", "Referenzen"), 86.0),
        (BottomTab::Simulator, "▶ Simulator", 92.0),
        (BottomTab::GuiDesigner, "🎨 GUI-Designer", 112.0),
        (BottomTab::Browser, "🌐 Browser", 88.0),
    ];

    let left_avail = (row_w - right_reserve - 38.0).max(0.0);
    let mut used_w = 0.0_f32;
    let mut left_vis = 0usize;
    for &(_, _, est_w) in &tabs {
        if used_w + est_w <= left_avail {
            used_w += est_w;
            left_vis += 1;
        } else {
            break;
        }
    }

    ui.horizontal(|ui| {
        // --- LINKS: Panel-Tabs (Voll -> ••• -> ☰) ---
        for &(tab_kind, label, _) in &tabs[..left_vis] {
            ui.selectable_value(&mut m.bottom_tab, tab_kind, label);
        }

        if left_vis < tabs.len() {
            let is_hamburger = left_vis == 0;
            let active_label = tabs
                .iter()
                .find(|(k, _, _)| *k == m.bottom_tab)
                .map(|(_, l, _)| *l)
                .unwrap_or("Panel");
            let tip = if is_hamburger {
                format!("{}: {}", m.strings.tr("Panel Views", "Panel-Ansichten"), active_label)
            } else {
                m.strings.tr("More Panel Views...", "Weitere Panel-Tabs...") .to_string()
            };
            let pid = ui.make_persistent_id("vs_bp_tabs_overflow");
            let resp = crate::ui::menus::vs_overflow_icon(ui, is_hamburger, &tip);
            if resp.clicked() {
                ui.memory_mut(|mem| mem.toggle_popup(pid));
            }
            if is_hamburger && left_avail >= 60.0 {
                ui.label(
                    RichText::new(active_label)
                        .size(11.5)
                        .strong()
                        .color(crate::ui::theme::current(ui.ctx()).text_bright),
                );
            }
            egui::popup_below_widget(
                ui,
                pid,
                &resp,
                egui::PopupCloseBehavior::CloseOnClickOutside,
                |ui| {
                    ui.set_min_width(185.0);
                    for &(tab_kind, label, _) in &tabs[left_vis..] {
                        let sel = m.bottom_tab == tab_kind;
                        let item_lbl = format!("{} {}", if sel { "✓" } else { "  " }, label);
                        if ui.selectable_label(sel, item_lbl).clicked() {
                            m.bottom_tab = tab_kind;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    }
                },
            );
        }

        // --- RECHTS: Terminal-Aktionen & Schließen (Voll -> ••• -> ☰) ---
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if term_stage > 0
                && ui
                    .small_button("×")
                    .on_hover_text(m.strings.tr("Close Panel", "Panel schließen"))
                    .clicked()
            {
                m.show_bottom_panel = false;
            }

            if !is_term && term_stage == 0 {
                let pid = ui.make_persistent_id("vs_bp_right_min_menu");
                let resp = crate::ui::menus::vs_overflow_icon(
                    ui,
                    true,
                    m.strings.tr("Panel Actions", "Panel-Aktionen"),
                );
                if resp.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(pid));
                }
                egui::popup_below_widget(
                    ui,
                    pid,
                    &resp,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_min_width(170.0);
                        if ui.button(m.strings.tr("Close Panel", "Panel schließen")).clicked() {
                            m.show_bottom_panel = false;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
                return;
            }

            if is_term {
                terminal_actions::render_terminal_actions(ui, ctx, m, term_stage);
            }
        });
    });
}
