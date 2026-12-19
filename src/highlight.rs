use eframe::egui::{self, Color32, FontId, TextFormat};
use std::sync::OnceLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

static SYNTAX_SET: OnceLock<SyntaxSet> = OnceLock::new();
static THEME_SET: OnceLock<ThemeSet> = OnceLock::new();

pub fn highlight_to_layout_job(code: &str, filename: &str, font_size: f32) -> egui::text::LayoutJob {
    let ss = SYNTAX_SET.get_or_init(SyntaxSet::load_defaults_newlines);
    let ts = THEME_SET.get_or_init(ThemeSet::load_defaults);
    let theme = &ts.themes["base16-ocean.dark"];

    let ext = filename.rsplit('.').next().unwrap_or("txt");
    let syntax = ss
        .find_syntax_by_extension(ext)
        .unwrap_or_else(|| ss.find_syntax_plain_text());

    let mut highlighter = HighlightLines::new(syntax, theme);
    let mut job = egui::text::LayoutJob::default();
    let font_id = FontId::monospace(font_size);

    for line in LinesWithEndings::from(code) {
        if let Ok(ranges) = highlighter.highlight_line(line, ss) {
            for (Style { foreground, .. }, text) in ranges {
                let color = Color32::from_rgb(foreground.r, foreground.g, foreground.b);
                job.append(
                    text,
                    0.0,
                    TextFormat {
                        font_id: font_id.clone(),
                        color,
                        ..Default::default()
                    },
                );
            }
        } else {
            job.append(
                line,
                0.0,
                TextFormat {
                    font_id: font_id.clone(),
                    color: Color32::from_rgb(204, 204, 204),
                    ..Default::default()
                },
            );
        }
    }
    job
}
