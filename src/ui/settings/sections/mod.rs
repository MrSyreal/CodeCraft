mod editor_files;
mod window_app;
mod workbench_terminal;

use eframe::egui;
use crate::model::CodeCraftModel;
use super::prefs::IdePrefs;

#[derive(Clone, Copy)]
pub(super) struct SectionCtx<'a> {
    pub(super) cat: usize,
    pub(super) sub: &'a str,
    pub(super) q: &'a str,
    pub(super) only_modified: bool,
    pub(super) workspace_scope: bool,
}

pub(super) fn render_all(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    sc: SectionCtx<'_>,
) -> usize {
    let mut p = IdePrefs::get(ctx);
    let def = IdePrefs::default();
    let before = p.clone();
    let mut shown = 0usize;

    shown += editor_files::render(ui, ctx, m, &mut p, &def, sc);
    shown += workbench_terminal::render(ui, ctx, m, &mut p, &def, sc);
    shown += window_app::render(ui, ctx, m, &mut p, &def, sc);

    if p != before {
        p.set(ctx, m);
    }
    shown
}
