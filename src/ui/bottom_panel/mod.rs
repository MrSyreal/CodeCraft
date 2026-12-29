mod diagnostics_tabs;
mod header;
mod ports_tab;
mod references_tab;
mod simulator_tab;
mod gui_designer;
mod browser_tab;
pub(in crate::ui) mod live_stage_ui;
mod extensions_stage_ui;
pub(crate) use live_stage_ui::{on_file_saved, render_live_stage_trigger};
pub(crate) use browser_tab::open_path_in_internal_browser;
mod terminal_tab;
mod panel;
mod terminal_pane;
mod widgets;

pub use panel::render;
