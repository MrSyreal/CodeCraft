use eframe::egui::{self, Margin, Pos2, Rounding, Stroke};



pub fn menu_item(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    menu_item_core(ui, label, shortcut, true, false)
}

pub fn menu_item_enabled(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool) -> bool {
    menu_item_core(ui, label, shortcut, enabled, false)
}

pub fn menu_item_checked(ui: &mut egui::Ui, label: &str, shortcut: &str, checked: bool) -> bool {
    menu_item_core(ui, label, shortcut, true, checked)
}

fn menu_item_core(ui: &mut egui::Ui, label: &str, shortcut: &str, enabled: bool, checked: bool) -> bool {
    let label_font = egui::FontId::proportional(13.0);
    let sc_font = egui::FontId::proportional(12.0);
    let label_measure = ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), crate::ui::theme::current(ui.ctx()).text_bright);
    let sc_measure = ui.painter().layout_no_wrap(shortcut.to_string(), sc_font.clone(), crate::ui::theme::current(ui.ctx()).text_muted);

    let pad_left = 24.0_f32;
    let pad_right = 12.0_f32;
    let gap = if shortcut.is_empty() { 0.0_f32 } else { 28.0_f32 };
    let min_w = pad_left + pad_right + label_measure.size().x + gap + sc_measure.size().x;
    let w = ui.available_width().max(min_w);
    let h = 26.0_f32;

    let sense = if enabled { egui::Sense::click() } else { egui::Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), sense);
    let hovered = enabled && resp.hovered();

    // Wenn ein normaler Eintrag außerhalb eines offenen Untermenüs gehovert wird, Untermenü schließen
    if resp.hovered() {
        let ptr = ui.ctx().input(|i| i.pointer.hover_pos());
        let in_sub = ui.ctx().data(|d| {
            d.get_temp::<egui::Rect>(egui::Id::new("vs_active_submenu_rect"))
                .zip(ptr)
                .map(|(r, p)| r.contains(p))
                .unwrap_or(false)
        });
        if !in_sub {
            ui.ctx().data_mut(|d| {
                d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
                d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
            });
        }
    }

    if hovered {
        ui.painter().rect_filled(rect, Rounding::same(4.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }

    let fg = if !enabled {
        { let p = crate::ui::theme::current(ui.ctx()); crate::ui::theme::blend(p.text_muted, p.bg_chrome, 0.35) }
    } else if hovered {
        crate::ui::theme::current(ui.ctx()).text_bright
    } else {
        crate::ui::theme::current(ui.ctx()).text_bright
    };
    let sc_fg = if !enabled {
        { let p = crate::ui::theme::current(ui.ctx()); crate::ui::theme::blend(p.text_muted, p.bg_chrome, 0.50) }
    } else if hovered {
        crate::ui::theme::current(ui.ctx()).text_bright
    } else {
        crate::ui::theme::current(ui.ctx()).text_muted
    };

    if checked {
        let ck = Stroke::new(1.5_f32, fg);
        let cx = rect.left() + 10.5;
        let cy = rect.center().y;
        ui.painter().line_segment([Pos2::new(cx - 3.5, cy), Pos2::new(cx - 0.8, cy + 3.0)], ck);
        ui.painter().line_segment([Pos2::new(cx - 0.8, cy + 3.0), Pos2::new(cx + 4.0, cy - 3.2)], ck);
    }

    let label_g = ui.painter().layout_no_wrap(label.to_string(), label_font, fg);
    let label_pos = Pos2::new(rect.left() + pad_left, rect.center().y - label_g.size().y * 0.5);
    ui.painter().galley(label_pos, label_g, fg);

    if !shortcut.is_empty() {
        let sc_g = ui.painter().layout_no_wrap(shortcut.to_string(), sc_font, sc_fg);
        let sc_pos = Pos2::new(rect.right() - pad_right - sc_g.size().x, rect.center().y - sc_g.size().y * 0.5);
        ui.painter().galley(sc_pos, sc_g, sc_fg);
    }

    let clicked = enabled && resp.clicked();
    if clicked {
        ui.ctx().data_mut(|d| {
            d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
            d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
        });
        ui.memory_mut(|mem| mem.close_popup());
        ui.close_menu();
    }
    clicked
}

pub(in crate::ui::menus) fn vs_submenu_item(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let label_font = egui::FontId::proportional(13.0);
    let label_measure = ui.painter().layout_no_wrap(label.to_string(), label_font.clone(), crate::ui::theme::current(ui.ctx()).text_bright);
    let pad_x = 24.0_f32;
    let min_w = pad_x + 12.0 + label_measure.size().x + 28.0;
    let w = ui.available_width().max(min_w);
    let h = 26.0_f32;

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::click());
    let sub_key = egui::Id::new("vs_active_submenu_id");
    let rect_key = egui::Id::new("vs_active_submenu_rect");

    if resp.hovered() || resp.clicked() {
        ui.ctx().data_mut(|d| d.insert_temp(sub_key, id_salt.to_string()));
    }

    let is_open = ui.ctx().data(|d| {
        d.get_temp::<String>(sub_key).as_deref() == Some(id_salt)
    });

    if resp.hovered() || is_open {
        ui.painter().rect_filled(rect, Rounding::same(4.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }

    let fg = if resp.hovered() || is_open {
        crate::ui::theme::current(ui.ctx()).text_bright
    } else {
        crate::ui::theme::current(ui.ctx()).text_bright
    };
    let label_g = ui.painter().layout_no_wrap(label.to_string(), label_font, fg);
    let label_pos = Pos2::new(rect.left() + pad_x, rect.center().y - label_g.size().y * 0.5);
    ui.painter().galley(label_pos, label_g, fg);

    // Rechtsbündiger Vektor-Pfeil (>)
    let cx = rect.right() - 12.0;
    let cy = rect.center().y;
    let arrow_col = if resp.hovered() || is_open {
        crate::ui::theme::current(ui.ctx()).text_bright
    } else {
        crate::ui::theme::current(ui.ctx()).text_muted
    };
    let st = Stroke::new(1.3_f32, arrow_col);
    ui.painter().line_segment([Pos2::new(cx - 2.5, cy - 4.0), Pos2::new(cx + 2.0, cy)], st);
    ui.painter().line_segment([Pos2::new(cx + 2.0, cy), Pos2::new(cx - 2.5, cy + 4.0)], st);

    if is_open {
        let popup_pos = Pos2::new(rect.right() + 5.0, rect.top() - 5.0);
        let area_resp = egui::Area::new(egui::Id::new(format!("vs_sub_area_{}", id_salt)))
            .fixed_pos(popup_pos)
            .order(egui::Order::Tooltip)
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style())
                    .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                    .stroke(Stroke::new(1.0_f32, crate::ui::theme::current(ui.ctx()).border))
                    .rounding(Rounding::same(6.0))
                    .inner_margin(Margin::symmetric(5.0, 5.0))
                    .show(ui, |ui| {
                        ui.set_min_width(250.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        add_contents(ui);
                    });
            });
        ui.ctx().data_mut(|d| d.insert_temp(rect_key, area_resp.response.rect.expand(10.0)));
    }
}

