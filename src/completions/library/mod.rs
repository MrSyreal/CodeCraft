mod embedded;
mod language;
mod loader;
mod query;

use embedded::embedded_json;
use loader::cached_library;
pub use loader::{read_user_completion, user_completion_file, write_user_completion};
pub use language::{detect_language, language_slug};
pub use query::get_completions;
