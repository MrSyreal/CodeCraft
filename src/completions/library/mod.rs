mod embedded;
mod language;
mod loader;
mod query;

use embedded::embedded_json;
use loader::cached_library;
pub use language::{detect_language, language_slug};
pub use query::get_completions;
