mod library;
mod types;
mod ui;

pub use library::{
    detect_language, get_completions, language_slug, read_user_completion,
    user_completion_file, write_user_completion,
};
pub use types::{ALL_LANGUAGES, CompletionItem, CompletionKind};
pub use ui::{cursor_line_col, render_autocomplete};
