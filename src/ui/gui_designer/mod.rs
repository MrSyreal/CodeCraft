#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DesignerTargetBadge {
    RustEgui,
    HtmlCss,
    PhpCgi,
    PythonTk,
    CppImGui,
    WordRtf,
}

impl DesignerTargetBadge {
    pub const ALL: [Self; 6] = [Self::RustEgui, Self::HtmlCss, Self::PhpCgi, Self::PythonTk, Self::CppImGui, Self::WordRtf];

    pub fn label(self) -> &'static str {
        match self {
            Self::RustEgui => "[RS] Rust (egui)",
            Self::HtmlCss => "[WEB] HTML / CSS",
            Self::PhpCgi => "[PHP] PHP / CGI",
            Self::PythonTk => "[PY] Python (Tk)",
            Self::CppImGui => "[C++] C++ (ImGui)",
            Self::WordRtf => "[DOC] Word / RTF",
        }
    }
}

pub fn format_font_size_label(size: f32, auto_label: &str) -> String {
    if size <= 0.5 {
        auto_label.to_string()
    } else {
        format!("{size:.1} pt")
    }
}

pub fn widget_badge(kind_name: &str) -> &'static str {
    match kind_name.to_ascii_lowercase().as_str() {
        "panel" | "container" => "[PNL]",
        "row" | "horizontal" => "[ROW]",
        "label" | "text" => "[TXT]",
        "button" => "[BTN]",
        "input" | "textedit" => "[INP]",
        "checkbox" => "[CHK]",
        "slider" => "[SLD]",
        "divider" => "[DIV]",
        "image" => "[IMG]",
        _ => "[NOD]",
    }
}
