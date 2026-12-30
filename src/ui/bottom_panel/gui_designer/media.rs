use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions, Vec2};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

thread_local! {
    static IMG_CACHE: RefCell<HashMap<PathBuf, Option<TextureHandle>>> = RefCell::new(HashMap::new());
}

pub(super) fn pick_image_path(workspace: Option<&Path>) -> Option<String> {
    let mut dlg = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg", "webp", "gif", "bmp"]);
    if let Some(ws) = workspace {
        dlg = dlg.set_directory(ws);
    }
    let picked = dlg.pick_file()?;
    if let Some(ws) = workspace {
        if let Ok(rel) = picked.strip_prefix(ws) {
            return Some(rel.to_string_lossy().to_string());
        }
    }
    Some(picked.to_string_lossy().to_string())
}

fn resolve_path(src: &str, workspace: Option<&Path>) -> PathBuf {
    let p = PathBuf::from(src);
    if p.is_absolute() {
        p
    } else if let Some(ws) = workspace {
        ws.join(p)
    } else {
        p
    }
}

pub(super) fn render_image_widget(
    ui: &mut egui::Ui,
    src: &mut String,
    workspace: Option<&Path>,
    is_de: bool,
) -> egui::Response {
    let path = resolve_path(src, workspace);
    let tex_opt = IMG_CACHE.with(|cache| {
        let mut map = cache.borrow_mut();
        if let Some(existing) = map.get(&path) {
            return existing.clone();
        }
        let loaded = std::fs::read(&path).ok().and_then(|bytes| {
            let dyn_img = image::load_from_memory(&bytes).ok()?;
            let rgba = dyn_img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            Some(ui.ctx().load_texture(
                format!("gui_img_{}", path.display()),
                color_img,
                TextureOptions::LINEAR,
            ))
        });
        map.insert(path.clone(), loaded.clone());
        loaded
    });

    ui.vertical(|ui| {
        let resp = if let Some(tex) = tex_opt {
            let sz = tex.size_vec2();
            let scale = (180.0 / sz.x.max(1.0)).min(120.0 / sz.y.max(1.0)).min(1.0);
            ui.add(egui::Image::new((tex.id(), sz * scale)).sense(egui::Sense::click()))
        } else {
            ui.add_sized(
                Vec2::new(150.0, 44.0),
                egui::Button::new(format!("[IMG] {src}")),
            )
        };
        if resp.double_clicked() {
            if let Some(picked) = pick_image_path(workspace) {
                *src = picked;
            }
        }
        resp.on_hover_text(if is_de { "Doppelklick: Bild aus Datei wählen" } else { "Double-click: Pick image file" })
    })
    .inner
}
