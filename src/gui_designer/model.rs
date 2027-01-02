use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GuiTarget {
    #[default]
    RustEgui,
    HtmlCss,
    ReactTsx,
    VueSfc,
    PhpCgi,
    PythonTk,
    CppImGui,
    FlutterDart,
    SwiftUi,
    KotlinCompose,
    CSharpWpf,
    QtQml,
    GoFyne,
    RustRatatui,
    PythonTextual,
    GoBubbleTea,
    Markdown,
    SvgMarkup,
    LaTeX,
    DocRtf,
    Universal,
}

impl GuiTarget {
    pub const ALL: [GuiTarget; 21] = [
        GuiTarget::RustEgui,
        GuiTarget::HtmlCss,
        GuiTarget::ReactTsx,
        GuiTarget::VueSfc,
        GuiTarget::PhpCgi,
        GuiTarget::PythonTk,
        GuiTarget::CppImGui,
        GuiTarget::FlutterDart,
        GuiTarget::SwiftUi,
        GuiTarget::KotlinCompose,
        GuiTarget::CSharpWpf,
        GuiTarget::QtQml,
        GuiTarget::GoFyne,
        GuiTarget::RustRatatui,
        GuiTarget::PythonTextual,
        GuiTarget::GoBubbleTea,
        GuiTarget::Markdown,
        GuiTarget::SvgMarkup,
        GuiTarget::LaTeX,
        GuiTarget::DocRtf,
        GuiTarget::Universal,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GuiTarget::RustEgui => "[RS] Rust (egui)",
            GuiTarget::HtmlCss => "[WEB] HTML / CSS",
            GuiTarget::ReactTsx => "[TSX] React / TSX",
            GuiTarget::VueSfc => "[VUE] Vue (SFC)",
            GuiTarget::PhpCgi => "[PHP] PHP / CGI",
            GuiTarget::PythonTk => "[PY] Python (Tk)",
            GuiTarget::CppImGui => "[C++] C++ (ImGui)",
            GuiTarget::FlutterDart => "[FLT] Flutter (Dart)",
            GuiTarget::SwiftUi => "[SWF] SwiftUI",
            GuiTarget::KotlinCompose => "[KOT] Kotlin Compose",
            GuiTarget::CSharpWpf => "[C#] C# / WPF (XAML)",
            GuiTarget::QtQml => "[QML] Qt / QML",
            GuiTarget::GoFyne => "[GO] Go (Fyne)",
            GuiTarget::RustRatatui => "[TUI] Rust (Ratatui)",
            GuiTarget::PythonTextual => "[TUI] Python (Textual)",
            GuiTarget::GoBubbleTea => "[TUI] Go (BubbleTea)",
            GuiTarget::Markdown => "[MD] Markdown",
            GuiTarget::SvgMarkup => "[SVG] SVG Grafik",
            GuiTarget::LaTeX => "[TEX] LaTeX",
            GuiTarget::DocRtf => "[DOC] Word / RTF",
            GuiTarget::Universal => "[ANY] Weitere Sprache...",
        }
    }

    pub fn category(self) -> &'static str {
        match self {
            Self::HtmlCss | Self::ReactTsx | Self::VueSfc | Self::PhpCgi => "Web / Frontend",
            Self::RustEgui | Self::PythonTk | Self::CppImGui | Self::CSharpWpf | Self::QtQml | Self::GoFyne => "Desktop / Native",
            Self::FlutterDart | Self::SwiftUi | Self::KotlinCompose => "Mobile",
            Self::RustRatatui | Self::PythonTextual | Self::GoBubbleTea => "TUI / CLI",
            Self::Markdown | Self::SvgMarkup | Self::LaTeX | Self::DocRtf => "Dokumente / Markup",
            Self::Universal => "Alle weiteren Sprachen",
        }
    }

    #[allow(dead_code)]
    pub fn from_index(idx: u8) -> Self {
        Self::ALL.get(idx as usize).copied().unwrap_or(Self::RustEgui)
    }

    pub fn from_filename(name: &str) -> Option<Self> {
        let low = name.to_ascii_lowercase();
        if low.ends_with(".rs") {
            Some(Self::RustEgui)
        } else if low.ends_with(".tsx") || low.ends_with(".jsx") {
            Some(Self::ReactTsx)
        } else if low.ends_with(".vue") {
            Some(Self::VueSfc)
        } else if low.ends_with(".html") || low.ends_with(".htm") || low.ends_with(".css") {
            Some(Self::HtmlCss)
        } else if low.ends_with(".php") || low.ends_with(".cgi") {
            Some(Self::PhpCgi)
        } else if low.ends_with(".py") {
            Some(Self::PythonTk)
        } else if low.ends_with(".c") || low.ends_with(".cpp") || low.ends_with(".cc") || low.ends_with(".hpp") || low.ends_with(".h") {
            Some(Self::CppImGui)
        } else if low.ends_with(".dart") {
            Some(Self::FlutterDart)
        } else if low.ends_with(".swift") {
            Some(Self::SwiftUi)
        } else if low.ends_with(".kt") || low.ends_with(".kts") {
            Some(Self::KotlinCompose)
        } else if low.ends_with(".xaml") || low.ends_with(".cs") {
            Some(Self::CSharpWpf)
        } else if low.ends_with(".qml") {
            Some(Self::QtQml)
        } else if low.ends_with(".go") {
            Some(Self::GoFyne)
        } else if low.ends_with(".rtf") || low.ends_with(".doc") || low.ends_with(".docx") {
            Some(Self::DocRtf)
        } else {
            // Alle übrigen der 91 Sprachen: gleiche Erkennung wie der Editor.
            // Unbekannte Endungen (Plain Text) bleiben ohne Target.
            let lang = crate::completions::detect_language(None, Some(std::path::Path::new(name)), name);
            if lang == "Plain Text" { None } else { Some(Self::Universal) }
        }
    }
}

#[cfg(test)]
mod from_filename_tests {
    use super::GuiTarget;

    #[test]
    fn known_extensions_keep_their_target() {
        assert_eq!(GuiTarget::from_filename("app.rs"), Some(GuiTarget::RustEgui));
        assert_eq!(GuiTarget::from_filename("main.py"), Some(GuiTarget::PythonTk));
        assert_eq!(GuiTarget::from_filename("index.html"), Some(GuiTarget::HtmlCss));
        assert_eq!(GuiTarget::from_filename("Form.cs"), Some(GuiTarget::CSharpWpf));
    }

    #[test]
    fn other_languages_fall_back_to_universal() {
        assert_eq!(GuiTarget::from_filename("prog.cbl"), Some(GuiTarget::Universal));
        assert_eq!(GuiTarget::from_filename("query.gql"), Some(GuiTarget::Universal));
    }

    #[test]
    fn unknown_extension_has_no_target() {
        assert_eq!(GuiTarget::from_filename("notes.zzzunknown"), None);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct GuiStyle {
    #[serde(default)]
    pub font_size: f32,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub text_color: String,
    #[serde(default)]
    pub bg_color: String,
    #[serde(default)]
    pub border_color: String,
    #[serde(default)]
    pub padding: f32,
    #[serde(default)]
    pub col_widths: Vec<f32>,
    #[serde(default)]
    pub width: f32,
    #[serde(default)]
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GuiWidgetKind {
    Vertical,
    Horizontal,
    Heading,
    Label,
    Button,
    TextEdit,
    Checkbox,
    Slider { min: f32, max: f32, value: f32 },
    Table { headers: Vec<String>, rows: Vec<Vec<String>> },
    Separator,
    Image { src: String },
}

impl GuiWidgetKind {
    pub fn display_name(&self) -> &'static str {
        match self {
            GuiWidgetKind::Vertical => "Vertical",
            GuiWidgetKind::Horizontal => "Horizontal",
            GuiWidgetKind::Heading => "Heading",
            GuiWidgetKind::Label => "Label",
            GuiWidgetKind::Button => "Button",
            GuiWidgetKind::TextEdit => "TextEdit",
            GuiWidgetKind::Checkbox => "Checkbox",
            GuiWidgetKind::Slider { .. } => "Slider",
            GuiWidgetKind::Table { .. } => "Table",
            GuiWidgetKind::Separator => "Separator",
            GuiWidgetKind::Image { .. } => "Image",
        }
    }

    pub fn is_container(&self) -> bool {
        matches!(self, GuiWidgetKind::Vertical | GuiWidgetKind::Horizontal)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GuiNode {
    pub id: u64,
    pub label: String,
    pub var_name: String,
    pub kind: GuiWidgetKind,
    #[serde(default)]
    pub style: GuiStyle,
    #[serde(default)]
    pub extra_attr: String,
    /// Optionaler Klick-Handler-Name; leer = automatisch `on_<var>_clicked`.
    #[serde(default)]
    pub on_click: String,
    #[serde(default)]
    pub children: Vec<GuiNode>,
}

impl GuiNode {
    pub fn new(id: u64, kind: GuiWidgetKind, label: impl Into<String>, var_name: impl Into<String>) -> Self {
        Self {
            id,
            label: label.into(),
            var_name: var_name.into(),
            kind,
            style: GuiStyle::default(),
            extra_attr: String::new(),
            on_click: String::new(),
            children: Vec::new(),
        }
    }

    /// Name der Klick-Funktion: eigener Name oder Qt-Konvention `on_<var>_clicked`.
    pub fn click_handler(&self) -> String {
        let custom = self.on_click.trim();
        if !custom.is_empty() {
            return custom.to_string();
        }
        let base: String = self.var_name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        format!("on_{}_clicked", if base.is_empty() { "button" } else { base.as_str() })
    }

    pub fn find_mut(&mut self, target_id: u64) -> Option<&mut GuiNode> {
        if self.id == target_id {
            return Some(self);
        }
        for child in &mut self.children {
            if let Some(found) = child.find_mut(target_id) {
                return Some(found);
            }
        }
        None
    }

    pub fn find(&self, target_id: u64) -> Option<&GuiNode> {
        if self.id == target_id {
            return Some(self);
        }
        for child in &self.children {
            if let Some(found) = child.find(target_id) {
                return Some(found);
            }
        }
        None
    }

    pub fn remove_child_recursive(&mut self, target_id: u64) -> bool {
        if let Some(pos) = self.children.iter().position(|c| c.id == target_id) {
            self.children.remove(pos);
            return true;
        }
        for child in &mut self.children {
            if child.remove_child_recursive(target_id) {
                return true;
            }
        }
        false
    }

    pub fn move_child_recursive(&mut self, target_id: u64, delta: isize) -> bool {
        if let Some(pos) = self.children.iter().position(|c| c.id == target_id) {
            let new_pos = pos as isize + delta;
            if new_pos >= 0 && (new_pos as usize) < self.children.len() {
                self.children.swap(pos, new_pos as usize);
                return true;
            }
            return false;
        }
        for child in &mut self.children {
            if child.move_child_recursive(target_id, delta) {
                return true;
            }
        }
        false
    }

    pub fn contains_id(&self, id: u64) -> bool {
        self.id == id || self.children.iter().any(|c| c.contains_id(id))
    }

    pub fn extract_child_recursive(&mut self, target_id: u64) -> Option<GuiNode> {
        if let Some(pos) = self.children.iter().position(|c| c.id == target_id) {
            return Some(self.children.remove(pos));
        }
        for child in &mut self.children {
            if let Some(found) = child.extract_child_recursive(target_id) {
                return Some(found);
            }
        }
        None
    }

    pub fn insert_near_target(&mut self, target_id: u64, node: GuiNode) -> bool {
        if self.id == target_id {
            self.children.push(node);
            return true;
        }
        if let Some(pos) = self.children.iter().position(|c| c.id == target_id) {
            if self.children[pos].kind.is_container() {
                self.children[pos].children.push(node);
            } else {
                self.children.insert(pos, node);
            }
            return true;
        }
        for child in &mut self.children {
            if child.contains_id(target_id) {
                return child.insert_near_target(target_id, node);
            }
        }
        false
    }

    pub fn max_id(&self) -> u64 {
        self.children.iter().fold(self.id, |acc, c| acc.max(c.max_id()))
    }
}

pub fn parse_hex_color(hex: &str) -> Option<[u8; 3]> {
    let s = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r, g, b])
}

impl GuiTarget {
    /// Sprach-ID (Slug), die zu den Vervollständigungsdaten in
    /// `assets/completions/<slug>.json` passt.
    // Nur in Tests genutzt; Slug-Zuordnung für Completion-Assets.
    #[allow(dead_code)]
    pub fn language_slug(self) -> &'static str {
        match self {
            GuiTarget::RustEgui | GuiTarget::RustRatatui => "rust",
            GuiTarget::HtmlCss => "html",
            GuiTarget::ReactTsx => "tsx",
            GuiTarget::VueSfc => "vue",
            GuiTarget::PhpCgi => "php",
            GuiTarget::PythonTk | GuiTarget::PythonTextual => "python",
            GuiTarget::CppImGui => "cpp",
            GuiTarget::FlutterDart => "dart",
            GuiTarget::SwiftUi => "swift",
            GuiTarget::KotlinCompose => "kotlin",
            GuiTarget::CSharpWpf => "csharp",
            GuiTarget::QtQml => "qml",
            GuiTarget::GoFyne | GuiTarget::GoBubbleTea => "go",
            GuiTarget::Markdown => "markdown",
            GuiTarget::SvgMarkup => "svg",
            GuiTarget::LaTeX => "latex",
            GuiTarget::DocRtf => "rtf",
            GuiTarget::Universal => "plaintext",
        }
    }
}

#[cfg(test)]
mod language_slug_tests {
    use super::GuiTarget;

    #[test]
    fn every_target_has_a_language_slug() {
        for t in GuiTarget::ALL {
            assert!(!t.language_slug().is_empty(), "{:?} ohne Slug", t);
        }
    }
}
