use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GuiTarget {
    #[default]
    RustEgui,
    HtmlCss,
    PhpCgi,
    PythonTk,
    CppImGui,
    DocRtf,
}

impl GuiTarget {
    pub const ALL: [GuiTarget; 6] = [
        GuiTarget::RustEgui,
        GuiTarget::HtmlCss,
        GuiTarget::PhpCgi,
        GuiTarget::PythonTk,
        GuiTarget::CppImGui,
        GuiTarget::DocRtf,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GuiTarget::RustEgui => "🦀 Rust (egui)",
            GuiTarget::HtmlCss => "🌐 HTML / CSS",
            GuiTarget::PhpCgi => "🐘 PHP / CGI",
            GuiTarget::PythonTk => "🐍 Python (Tk)",
            GuiTarget::CppImGui => "⚙ C++ (ImGui)",
            GuiTarget::DocRtf => "📄 Word / RTF",
        }
    }

    #[allow(dead_code)]
    pub fn from_index(idx: u8) -> Self {
        Self::ALL.get(idx as usize).copied().unwrap_or(Self::RustEgui)
    }

    #[allow(dead_code)]
    pub fn from_filename(name: &str) -> Option<Self> {
        let low = name.to_ascii_lowercase();
        if low.ends_with(".rs") {
            Some(Self::RustEgui)
        } else if low.ends_with(".html") || low.ends_with(".htm") || low.ends_with(".css") {
            Some(Self::HtmlCss)
        } else if low.ends_with(".php") || low.ends_with(".cgi") {
            Some(Self::PhpCgi)
        } else if low.ends_with(".py") {
            Some(Self::PythonTk)
        } else if low.ends_with(".c") || low.ends_with(".cpp") || low.ends_with(".cc") || low.ends_with(".hpp") || low.ends_with(".h") {
            Some(Self::CppImGui)
        } else if low.ends_with(".rtf") || low.ends_with(".doc") || low.ends_with(".docx") {
            Some(Self::DocRtf)
        } else {
            None
        }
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

    pub fn icon(&self) -> &'static str {
        match self {
            GuiWidgetKind::Vertical => "▥",
            GuiWidgetKind::Horizontal => "▤",
            GuiWidgetKind::Heading => "H",
            GuiWidgetKind::Label => "T",
            GuiWidgetKind::Button => "▭",
            GuiWidgetKind::TextEdit => "⌨",
            GuiWidgetKind::Checkbox => "☑",
            GuiWidgetKind::Slider { .. } => "🎚",
            GuiWidgetKind::Table { .. } => "⊞",
            GuiWidgetKind::Separator => "—",
            GuiWidgetKind::Image { .. } => "🖼",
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
            children: Vec::new(),
        }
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
