mod library;
mod types;
mod ui;

pub use library::{detect_language, get_completions, language_slug};
pub use types::{ALL_LANGUAGES, CompletionItem, CompletionKind};
pub use ui::{cursor_line_col, render_autocomplete};
