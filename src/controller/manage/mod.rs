mod branding;
mod settings_sync;
mod theme;

use std::path::PathBuf;

#[allow(unused_imports)]
pub use branding::{rebuild_icon_texture, rebuild_logo_textures};
#[allow(unused_imports)]
pub use settings_sync::{export_settings_sync_bundle, import_settings_sync_bundle, open_or_create_user_snippets};
#[allow(unused_imports)]
pub use theme::{apply_layout_density, apply_profile, apply_theme_preset, apply_theme_visuals};

pub(super) fn config_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config").join("codecraft")
}

