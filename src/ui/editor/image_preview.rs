use eframe::egui::{self, Color32, Margin, RichText};
use crate::model::CodeCraftModel;

use super::*;

pub(super) fn is_image_file(name: &str) -> bool {
    let low = name.to_lowercase();
    low.ends_with(".png")
        || low.ends_with(".jpg")
        || low.ends_with(".jpeg")
        || low.ends_with(".webp")
        || low.ends_with(".gif")
        || low.ends_with(".bmp")
}

fn load_image_texture(ctx: &egui::Context, path: &std::path::Path) -> Option<egui::TextureHandle> {
    let img = image::open(path).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(path.to_string_lossy(), color_image, egui::TextureOptions::LINEAR))
}


#[allow(unused_variables)]
pub(super) fn render_image_preview(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, active_idx: usize, fname: &str) {
    let tab = &m.tabs[active_idx];
                if let Some(img_path) = tab.path.clone() {
                    if !m.image_tex_cache.contains_key(&img_path) {
                        if let Some(tex) = load_image_texture(ctx, &img_path) {
                            m.image_tex_cache.insert(img_path.clone(), tex);
                        }
                    }
                    egui::Frame::none()
                        .fill(BG_EDITOR)
                        .inner_margin(Margin::same(24.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::both().show(ui, |ui| {
                                ui.label(RichText::new(format!("Bild-Vorschau: {}", fname)).color(ACCENT_BLUE).strong());
                                ui.add_space(10.0);
                                if let Some(tex) = m.image_tex_cache.get(&img_path) {
                                    let size = tex.size_vec2();
                                    let max_w = (ui.available_width() - 24.0).max(200.0);
                                    let scale = if size.x > max_w { max_w / size.x } else { 1.0 };
                                    ui.image((tex.id(), size * scale));
                                    ui.add_space(6.0);
                                    ui.label(RichText::new(format!("{} × {} px", size.x as u32, size.y as u32)).size(11.0).color(TEXT_MUTED));

        


                                } else {
                                    ui.label(RichText::new("Bild konnte nicht geladen werden.").color(Color32::from_rgb(244, 135, 113)));
                                }
                            });
                        });
                }
            
}
