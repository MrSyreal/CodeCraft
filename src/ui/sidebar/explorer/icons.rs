use eframe::egui::{self, Color32};



pub(super) fn file_badge(name: &str) -> (&'static str, Color32) {
    let lower = name.to_lowercase();
    if lower == ".gitignore" || lower == ".gitattributes" || lower == ".git" {
        return ("GI", Color32::from_rgb(240, 80, 50));
    }
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "rs" => ("RS", Color32::from_rgb(222, 165, 132)),
        "py" => ("PY", Color32::from_rgb(75, 139, 190)),
        "html" | "htm" => ("<>", Color32::from_rgb(227, 79, 38)),
        "css" | "scss" | "sass" => ("# ", Color32::from_rgb(66, 165, 245)),
        "js" | "mjs" | "cjs" => ("JS", Color32::from_rgb(247, 223, 30)),
        "ts" | "tsx" => ("TS", Color32::from_rgb(49, 120, 198)),
        "json" => ("{}", Color32::from_rgb(235, 195, 90)),
        "toml" | "yaml" | "yml" | "ini" => ("CF", Color32::from_rgb(203, 166, 247)),
        "md" | "txt" | "rst" => ("MD", Color32::from_rgb(166, 173, 200)),
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "ico" => ("IM", Color32::from_rgb(198, 120, 221)),
        "sh" | "bash" | "zsh" => ("$_", Color32::from_rgb(115, 201, 145)),
        "sql" | "db" => ("DB", Color32::from_rgb(229, 192, 123)),
        "c" | "h" => ("C ", Color32::from_rgb(100, 149, 237)),
        "cpp" | "cc" | "hpp" => ("C+", Color32::from_rgb(100, 149, 237)),
        "lock" => ("LK", Color32::from_rgb(140, 140, 140)),
        _ => ("· ", Color32::from_rgb(140, 140, 140)),
    }
}

pub(super) fn draw_folder_icon(ui: &egui::Ui, rect: egui::Rect, color: Color32) {
    let tab = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + 1.0),
        egui::pos2(rect.left() + 5.5, rect.top() + 4.0),
    );
    let body = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + 3.0),
        egui::pos2(rect.right(), rect.bottom() - 1.0),
    );
    ui.painter().rect_filled(tab, 1.0, color);
    ui.painter().rect_filled(body, 1.5, color);
}

