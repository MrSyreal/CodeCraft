use eframe::egui::{self, Vec2};
use crate::model::CodeCraftModel;

use crate::ui::menus::widgets::*;
use crate::ui::menus::file_edit::*;
use crate::ui::menus::view_go::*;
use crate::ui::menus::run_help::*;


pub(super) fn render(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, left_rect: egui::Rect) {
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(left_rect).layout(egui::Layout::left_to_right(egui::Align::Center)), |ui| {
                    if let Some(tex) = &m.icon_tex {
                        ui.image((tex.id(), Vec2::splat(20.0)));
                        ui.add_space(6.0);
                    }
                    // DATEI
                    type MenuRenderer = fn(&mut egui::Ui, &egui::Context, &mut CodeCraftModel);
                    let menu_defs: [(&str, MenuRenderer); 5] = [
                        (m.strings.tr("File", "Datei"), render_menu_file),
                        (m.strings.tr("Edit", "Bearbeiten"), render_menu_edit),
                        (m.strings.tr("Selection", "Auswahl"), render_menu_selection),
                        (m.strings.tr("View", "Anzeigen"), render_menu_view),
                        (m.strings.tr("Go", "Gehe zu"), render_menu_go),
                    ];

                    // Verfügbaren Platz in cols[0] abzüglich Overflow-Icon (`...` / `≡`) berechnen
                    let avail = (ui.available_width() - 32.0).max(0.0);
                    let mut used = 0.0_f32;
                    let mut visible_count = 0usize;
                    for (label, _) in &menu_defs {
                        let est_w = (label.chars().count() as f32) * 7.2 + 18.0;
                        if used + est_w <= avail {
                            used += est_w;
                            visible_count += 1;
                        } else {
                            break;
                        }
                    }

                    let overflow_popup_id = ui.make_persistent_id("vs_overflow_menu_popup");
                    let any_top_menu_open = ui.memory(|mem| {
                        (0..menu_defs.len()).any(|i| {
                            mem.is_popup_open(ui.make_persistent_id(format!("vs_top_menu_{}", i)))
                        }) || mem.is_popup_open(overflow_popup_id)
                    });

                    // Sichtbare Menüs direkt in der Leiste anzeigen (Hover-Wechsel wenn ein Menü offen ist)
                    for (idx, (label, render_fn)) in menu_defs[..visible_count].iter().enumerate() {
                        let id_salt = format!("vs_top_menu_{}", idx);
                        vs_top_menu_button(ui, &id_salt, label, any_top_menu_open, |ui| {
                            render_fn(ui, ctx, m);
                        });
                    }

                    // Overflow-Button: `...` solange mind. 1 Menü sichtbar ist, sonst `≡` (3 Linien)
                    let is_hamburger = visible_count == 0;
                    let overflow_tip = if is_hamburger {
                        m.strings.tr("Application Menu", "Anwendungsmenü")
                    } else {
                        m.strings.tr("More...", "Mehr...")
                    };
                    let overflow_resp = vs_overflow_icon(ui, is_hamburger, overflow_tip);
                    let overflow_open = ui.memory(|mem| mem.is_popup_open(overflow_popup_id));
                    if overflow_resp.clicked() {
                        ui.memory_mut(|mem| mem.toggle_popup(overflow_popup_id));
                    } else if any_top_menu_open && overflow_resp.hovered() && !overflow_open {
                        ui.memory_mut(|mem| mem.open_popup(overflow_popup_id));
                    }
                    egui::popup_below_widget(
                        ui,
                        overflow_popup_id,
                        &overflow_resp,
                        egui::PopupCloseBehavior::CloseOnClickOutside,
                        |ui| {
                        ui.set_min_width(180.0);
                        if visible_count < menu_defs.len() {
                            for (o_idx, (label, render_fn)) in menu_defs[visible_count..].iter().enumerate() {
                                let sid = format!("sub_overflow_{}", o_idx);
                                vs_submenu_item(ui, &sid, label, |ui| {
                                    render_fn(ui, ctx, m);
                                });
                            }
                            ui.separator();
                        }
                        render_menu_more(ui, ctx, m);
                    });
                });
}
