use eframe::egui::Color32;



mod chrome_buttons;
mod items;
mod top_bar;

pub(super) const BG_CHROME: Color32 = Color32::from_rgb(24, 24, 24);
pub(super) const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);


pub(super) use chrome_buttons::*;
pub use items::{menu_item, menu_item_checked, menu_item_enabled};
pub(super) use items::vs_submenu_item;
pub(super) use top_bar::*;
