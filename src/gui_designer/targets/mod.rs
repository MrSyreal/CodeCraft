mod desktop;
mod python_tk;
mod cpp_imgui;
mod rtf;
mod java;
mod js;
mod powershell;
mod egui_rust;
pub mod extended;
mod ratatui;
mod textual;
mod bubbletea;
mod markdown;
mod svg;
mod latex;
mod universal;
mod modern;
mod react;
mod flutter;
mod swiftui;
mod compose;
mod wpf;
mod qml;
mod fyne;
mod web;

use super::model::{GuiNode, GuiTarget};

pub const DEFAULT_MARKER_TAG: &str = "CODECRAFT-GUI";

pub(super) fn escape_quoted(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub(super) fn sanitize_ident(s: &str, fallback: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if cleaned.is_empty() || cleaned.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        fallback.to_string()
    } else {
        cleaned
    }
}

fn normalize_tag(tag: &str) -> &str {
    let trimmed = tag.trim();
    if trimmed.is_empty() { DEFAULT_MARKER_TAG } else { trimmed }
}

pub fn marker_pair(target: GuiTarget, marker_tag: &str) -> (String, String) {
    let tag = normalize_tag(marker_tag);
    match target {
        GuiTarget::RustEgui
        | GuiTarget::RustRatatui
        | GuiTarget::CppImGui
        | GuiTarget::ReactTsx
        | GuiTarget::FlutterDart
        | GuiTarget::SwiftUi
        | GuiTarget::KotlinCompose
        | GuiTarget::QtQml
        | GuiTarget::GoFyne
        | GuiTarget::GoBubbleTea
        | GuiTarget::Universal => (format!("// BEGIN {tag}"), format!("// END {tag}")),
        GuiTarget::HtmlCss | GuiTarget::PhpCgi | GuiTarget::VueSfc | GuiTarget::CSharpWpf | GuiTarget::Markdown | GuiTarget::SvgMarkup => {
            (format!("<!-- BEGIN {tag} -->"), format!("<!-- END {tag} -->"))
        }
        GuiTarget::PythonTk | GuiTarget::PythonTextual => (format!("# BEGIN {tag}"), format!("# END {tag}")),
        GuiTarget::LaTeX => (format!("% BEGIN {tag}"), format!("% END {tag}")),
        GuiTarget::DocRtf => (format!("{{\\*\\comment BEGIN {tag}}}"), format!("{{\\*\\comment END {tag}}}")),
    }
}

pub fn generate_marked_block(root: &GuiNode, target: GuiTarget, wrap_fn: bool, marker_tag: &str) -> String {
    let body = match target {
        GuiTarget::RustEgui => egui_rust::generate(root, wrap_fn),
        GuiTarget::HtmlCss => web::generate_html(root),
        GuiTarget::ReactTsx => react::generate_react_tsx(root),
        GuiTarget::VueSfc => react::generate_vue_sfc(root),
        GuiTarget::PhpCgi => web::generate_php_cgi(root),
        GuiTarget::PythonTk => python_tk::generate_python_tk(root),
        GuiTarget::CppImGui => cpp_imgui::generate_cpp_imgui(root),
        GuiTarget::FlutterDart => flutter::generate_flutter(root),
        GuiTarget::SwiftUi => swiftui::generate_swiftui(root),
        GuiTarget::KotlinCompose => compose::generate_kotlin_compose(root),
        GuiTarget::CSharpWpf => wpf::generate_csharp_wpf(root),
        GuiTarget::QtQml => qml::generate_qt_qml(root),
        GuiTarget::GoFyne => fyne::generate_go_fyne(root),
        GuiTarget::RustRatatui => ratatui::generate_rust_ratatui(root),
        GuiTarget::PythonTextual => textual::generate_python_textual(root),
        GuiTarget::GoBubbleTea => bubbletea::generate_go_bubbletea(root),
        GuiTarget::Markdown => markdown::generate_markdown(root),
        GuiTarget::SvgMarkup => svg::generate_svg(root),
        GuiTarget::LaTeX => latex::generate_latex(root),
        GuiTarget::Universal => universal::generate_universal(root, "Universal"),
        GuiTarget::DocRtf => return rtf::generate_doc_rtf(root),
    };
    let state_line = super::sync::embed_state_comment(root, target);
    let (begin, end) = marker_pair(target, marker_tag);
    format!("{begin}\n{state_line}\n{body}{end}")
}

pub fn apply_marked_block(existing: &str, block: &str, target: GuiTarget, marker_tag: &str) -> String {
    if target == GuiTarget::DocRtf {
        return block.to_string();
    }
    let (begin, end) = marker_pair(target, marker_tag);
    if let (Some(start), Some(end_pos)) = (existing.find(&begin), existing.find(&end)) {
        if start < end_pos {
            let after = end_pos + end.len();
            let mut result = String::with_capacity(existing.len() + block.len());
            result.push_str(&existing[..start]);
            result.push_str(block);
            result.push_str(&existing[after..]);
            return result;
        }
    }
    if existing.trim().is_empty() {
        format!("{block}\n")
    } else {
        format!("{}\n\n{block}\n", existing.trim_end())
    }
}

pub fn generate_marked_block_for_lang(root: &GuiNode, target: GuiTarget, custom_lang: &str, wrap_fn: bool, marker_tag: &str) -> String {
    if target != GuiTarget::Universal {
        return generate_marked_block(root, target, wrap_fn, marker_tag);
    }
    let body = match custom_lang {
        "Java (Swing)" => java::generate_java_swing(root),
        "JavaScript (DOM)" => js::generate_dom(root, false),
        "TypeScript (DOM)" => js::generate_dom(root, true),
        "PowerShell (WinForms)" => powershell::generate_winforms(root),
        _ => universal::generate_universal(root, custom_lang),
    };
    let state_line = super::sync::embed_state_comment(root, target);
    let (begin, end) = marker_pair(target, marker_tag);
    format!("{begin}\n{state_line}\n{body}{end}")
}
