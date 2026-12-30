use super::model::{GuiNode, GuiTarget};

pub const STATE_PREFIX: &str = "@codecraft-gui-state:";

const B64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn encode_b64(input: &[u8]) -> String {
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(B64_CHARS[((triple >> 18) & 0x3F) as usize] as char);
        out.push(B64_CHARS[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 { B64_CHARS[((triple >> 6) & 0x3F) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64_CHARS[(triple & 0x3F) as usize] as char } else { '=' });
    }
    out
}

pub fn decode_b64(input: &str) -> Option<Vec<u8>> {
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }
    let val = |b: u8| -> Option<u32> {
        match b {
            b'A'..=b'Z' => Some((b - b'A') as u32),
            b'a'..=b'z' => Some((b - b'a' + 26) as u32),
            b'0'..=b'9' => Some((b - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    };
    let mut out = Vec::with_capacity((bytes.len() / 4) * 3);
    for chunk in bytes.as_chunks::<4>().0 {
        let a = val(chunk[0])?;
        let b = val(chunk[1])?;
        let c = if chunk[2] == b'=' { 0 } else { val(chunk[2])? };
        let d = if chunk[3] == b'=' { 0 } else { val(chunk[3])? };
        let triple = (a << 18) | (b << 12) | (c << 6) | d;
        out.push(((triple >> 16) & 0xFF) as u8);
        if chunk[2] != b'=' {
            out.push(((triple >> 8) & 0xFF) as u8);
        }
        if chunk[3] != b'=' {
            out.push((triple & 0xFF) as u8);
        }
    }
    Some(out)
}

pub fn embed_state_comment(root: &GuiNode, target: GuiTarget) -> String {
    let json = serde_json::to_string(root).unwrap_or_default();
    let payload = encode_b64(json.as_bytes());
    match target {
        GuiTarget::HtmlCss | GuiTarget::PhpCgi | GuiTarget::VueSfc | GuiTarget::CSharpWpf | GuiTarget::Markdown | GuiTarget::SvgMarkup => {
            format!("<!-- {STATE_PREFIX}{payload} -->")
        }
        GuiTarget::PythonTk | GuiTarget::PythonTextual => format!("# {STATE_PREFIX}{payload}"),
        GuiTarget::DocRtf => format!("{{\\*\\comment {STATE_PREFIX}{payload}}}"),
        _ => format!("// {STATE_PREFIX}{payload}"),
    }
}

pub fn extract_state_from_source(content: &str) -> Option<GuiNode> {
    let idx = content.find(STATE_PREFIX)?;
    let rest = &content[idx + STATE_PREFIX.len()..];
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '/' || *c == '=')
        .collect();
    let raw = decode_b64(&token)?;
    serde_json::from_slice(&raw).ok()
}

pub fn default_filename_for_target(target: GuiTarget) -> &'static str {
    match target {
        GuiTarget::RustEgui => "gui_view.rs",
        GuiTarget::HtmlCss => "index.html",
        GuiTarget::ReactTsx => "GeneratedView.tsx",
        GuiTarget::VueSfc => "GeneratedView.vue",
        GuiTarget::PhpCgi => "view.php",
        GuiTarget::PythonTk => "gui_view.py",
        GuiTarget::CppImGui => "gui_view.cpp",
        GuiTarget::FlutterDart => "generated_view.dart",
        GuiTarget::SwiftUi => "GeneratedView.swift",
        GuiTarget::KotlinCompose => "GeneratedView.kt",
        GuiTarget::CSharpWpf => "GeneratedView.xaml",
        GuiTarget::QtQml => "GeneratedView.qml",
        GuiTarget::GoFyne | GuiTarget::GoBubbleTea => "gui_view.go",
        GuiTarget::RustRatatui => "tui_view.rs",
        GuiTarget::PythonTextual => "tui_view.py",
        GuiTarget::Markdown => "layout.md",
        GuiTarget::SvgMarkup => "layout.svg",
        GuiTarget::LaTeX => "layout.tex",
        GuiTarget::Universal => "gui_stub.txt",
        GuiTarget::DocRtf => "document.rtf",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui_designer::GuiWidgetKind;

    #[test]
    fn state_embed_and_extract_roundtrip() {
        let mut root = GuiNode::new(1, GuiWidgetKind::Vertical, "Root", "root");
        root.children.push(GuiNode::new(2, GuiWidgetKind::Button, "Speichern", "btn_save"));
        for tgt in GuiTarget::ALL {
            let line = embed_state_comment(&root, tgt);
            let parsed = extract_state_from_source(&line).expect("state must extract");
            assert_eq!(parsed, root);
        }
    }
}
