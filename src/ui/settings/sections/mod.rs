mod advanced;
mod completions_manager;
mod dev_tools;
mod editor_files;
mod multi_ai;
mod window_app;
mod workbench_terminal;

use super::prefs::IdePrefs;
use crate::model::CodeCraftModel;
use eframe::egui;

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
    shown += dev_tools::render(ui, ctx, m, &mut p, &def, sc);
    shown += multi_ai::render(ui, ctx, m, &mut p, &def, sc);
    shown += advanced::render(ui, ctx, m, &mut p, &def, sc);
    shown += completions_manager::render(ui, ctx, sc);

    if p != before {
        p.set(ctx, m);
    }
    shown
}

pub(super) fn maybe_scroll_anchor(ui: &mut egui::Ui, ctx: &egui::Context, anchor: &str) {
    let target_id = egui::Id::new("cc_settings_scroll_target");
    let pending: Option<String> = ctx.data(|d| d.get_temp(target_id));
    if pending.as_deref() == Some(anchor) {
        let (_, r) = ui.allocate_exact_size(egui::vec2(1.0, 1.0), egui::Sense::hover());
        r.scroll_to_me(Some(egui::Align::TOP));
        ctx.data_mut(|d| d.remove::<String>(target_id));
    }
}
