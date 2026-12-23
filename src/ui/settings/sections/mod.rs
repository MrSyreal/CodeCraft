mod editor_files;
mod window_app;
mod workbench_terminal;

use eframe::egui;
use crate::model::CodeCraftModel;
use super::prefs::IdePrefs;

#[allow(clippy::too_many_arguments)]
pub(super) fn render_all(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    cat: usize,
    sub: &str,
    q: &str,
    only_modified: bool,
    workspace_scope: bool,
) -> usize {
    let mut p = IdePrefs::get(ctx);
    let def = IdePrefs::default();
    let before = p.clone();
    let mut shown = 0usize;

    shown += editor_files::render(ui, ctx, m, &mut p, &def, cat, sub, q, only_modified, workspace_scope);
    shown += workbench_terminal::render(ui, ctx, m, &mut p, &def, cat, sub, q, only_modified, workspace_scope);
    shown += window_app::render(ui, ctx, m, &mut p, &def, cat, sub, q, only_modified, workspace_scope);

    if p != before {
        p.set(ctx, m);
    }
    shown
}
