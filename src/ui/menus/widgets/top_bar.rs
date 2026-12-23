use eframe::egui::{self, Rounding, Stroke};



pub(in crate::ui::menus) fn vs_top_menu_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    any_menu_open: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(13.0),
        crate::ui::theme::current(ui.ctx()).text_bright,
    );
    let pad = egui::vec2(8.0, 3.0);
    let size = egui::vec2(galley.size().x + pad.x * 2.0, 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let popup_id = ui.make_persistent_id(id_salt);
    let is_open = ui.memory(|mem| mem.is_popup_open(popup_id));

    if resp.hovered() || is_open {
        let bg = if is_open {
            crate::ui::theme::current(ui.ctx()).hover_bg
        } else {
            crate::ui::theme::current(ui.ctx()).hover_bg
        };
        ui.painter().rect_filled(rect, Rounding::same(5.0), bg);
    }

    let text_pos = egui::pos2(
        rect.left() + pad.x,
        rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, crate::ui::theme::current(ui.ctx()).text_bright);

    if resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup_id));
    } else if any_menu_open && resp.hovered() && !is_open {
        ui.ctx().data_mut(|d| {
            d.remove_temp::<String>(egui::Id::new("vs_active_submenu_id"));
            d.insert_temp(egui::Id::new("vs_active_submenu_rect"), egui::Rect::NOTHING);
        });
        ui.memory_mut(|mem| mem.open_popup(popup_id));
    }

    egui::popup_below_widget(
        ui,
        popup_id,
        &resp,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(220.0);
            add_contents(ui);
        },
    );
}

pub fn vs_overflow_icon(ui: &mut egui::Ui, hamburger: bool, tooltip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, Rounding::same(5.0), crate::ui::theme::current(ui.ctx()).hover_bg);
    }
    let col = crate::ui::theme::current(ui.ctx()).text_bright;
    let c = rect.center();
    let p = ui.painter();
    if hamburger {
        // Drei horizontale Linien (≡) wie gewohnt bei sehr schmalem Fenster
        let stroke = Stroke::new(1.4_f32, col);
        for dy in [-4.5_f32, 0.0_f32, 4.5_f32] {
            p.line_segment([egui::pos2(c.x - 6.0, c.y + dy), egui::pos2(c.x + 6.0, c.y + dy)], stroke);
        }
    } else {
        // Drei Punkte (...)
        for dx in [-4.5_f32, 0.0_f32, 4.5_f32] {
            p.circle_filled(egui::pos2(c.x + dx, c.y), 1.3_f32, col);
        }
    }
    resp.on_hover_text(tooltip)
}

