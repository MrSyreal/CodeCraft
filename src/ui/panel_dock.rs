use eframe::egui;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockZone {
    Bottom,
    Left,
    Right,
    Floating,
}

#[derive(Clone, Debug)]
pub struct PanelDockEntry {
    pub zone: DockZone,
    pub floating_rect: egui::Rect,
    pub width: f32,
}

impl Default for PanelDockEntry {
    fn default() -> Self {
        Self {
            zone: DockZone::Bottom,
            floating_rect: egui::Rect::from_min_size(egui::pos2(140.0, 120.0), egui::vec2(760.0, 440.0)),
            width: 300.0,
        }
    }
}

#[derive(Default)]
pub struct PanelDockState {
    pub panels: BTreeMap<String, PanelDockEntry>,
    pub gui_tree_width: f32,
    pub gui_inspector_width: f32,
}

impl PanelDockState {
    pub fn ensure_gui_widths(&mut self) {
        if self.gui_tree_width < 120.0 {
            self.gui_tree_width = 185.0;
        }
        if self.gui_inspector_width < 200.0 {
            self.gui_inspector_width = 305.0;
        }
    }

    pub fn entry_mut(&mut self, panel_id: &str) -> &mut PanelDockEntry {
        self.panels.entry(panel_id.to_string()).or_default()
    }

    pub fn set_zone(&mut self, panel_id: &str, zone: DockZone) {
        self.entry_mut(panel_id).zone = zone;
    }
}

pub fn render_resizable_divider(
    ui: &mut egui::Ui,
    id_salt: &str,
    width: &mut f32,
    min_w: f32,
    max_w: f32,
    default_w: f32,
    invert_delta: bool,
) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(6.0, ui.available_height().max(24.0)), egui::Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if resp.double_clicked() {
        *width = default_w;
    }
    if resp.dragged() {
        let dx = resp.drag_delta().x;
        *width = if invert_delta { *width - dx } else { *width + dx };
        *width = width.clamp(min_w, max_w);
    }
    let stroke_color = if resp.dragged() || resp.hovered() {
        egui::Color32::from_rgb(56, 189, 248)
    } else {
        ui.visuals().widgets.noninteractive.bg_stroke.color
    };
    ui.painter().line_segment(
        [egui::pos2(rect.center().x, rect.top()), egui::pos2(rect.center().x, rect.bottom())],
        egui::Stroke::new(1.5_f32, stroke_color),
    );
    let _ = id_salt;
}

pub fn render_floating_extensions_window(
    ctx: &egui::Context,
    m: &mut crate::model::CodeCraftModel,
) {
    let is_floating = m
        .panel_dock
        .panels
        .get("extensions_strip")
        .is_some_and(|e| e.zone == DockZone::Floating);
    if !is_floating {
        return;
    }

    let rect = m
        .panel_dock
        .entry_mut("extensions_strip")
        .floating_rect;
    let mut open = true;
    let mut updated_rect = rect;
    let mut dock_back: Option<DockZone> = None;

    egui::Window::new(format!("{} / {} / {}",
        m.strings.t("events.panel_title"),
        m.strings.tr("Wizards", "Assistenten"),
        m.strings.t("db.panel_title"),
    ))
    .id(egui::Id::new("cc_floating_extensions_win"))
    .default_pos(rect.min)
    .default_size(rect.size())
    .resizable(true)
    .open(&mut open)
    .show(ctx, |ui| {
        ui.horizontal(|ui| {
            if ui.small_button(m.strings.t("gui.dock_bottom")).clicked() {
                dock_back = Some(DockZone::Bottom);
            }
            if ui.small_button("L").clicked() {
                dock_back = Some(DockZone::Left);
            }
            if ui.small_button("R").clicked() {
                dock_back = Some(DockZone::Right);
            }
        });
        ui.separator();
        super::bottom_panel::live_stage_ui::render_extensions_strip(ui, ctx, m);
        updated_rect = ui.min_rect();
    });

    if let Some(zone) = dock_back {
        m.panel_dock.set_zone("extensions_strip", zone);
        m.event_bus.emit(
            crate::events::EventKind::LiveStageStopped,
            "panel_dock",
            format!("docked -> {zone:?}"),
        );
    } else if !open {
        m.panel_dock.set_zone("extensions_strip", DockZone::Bottom);
    } else {
        m.panel_dock.entry_mut("extensions_strip").floating_rect = updated_rect;
    }
}
