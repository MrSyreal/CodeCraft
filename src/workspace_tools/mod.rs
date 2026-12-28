mod ignore_budget;
pub mod repo_map;
pub use repo_map::build_repo_map;
use eframe::egui::{self, Color32};

use crate::controller;
use crate::commands::Command;
use crate::model::CodeCraftModel;


mod helpers;
mod project_search;
mod quick_open;
mod search_utils;

pub use helpers::*;
use project_search::render_project_search;
use quick_open::render_quick_open;
use search_utils::*;

pub(super) const BG_OVERLAY: Color32 = Color32::from_rgb(31, 31, 31);
pub(super) const BG_SELECT: Color32 = Color32::from_rgb(4, 57, 94);
pub(super) const BG_HOVER: Color32 = Color32::from_rgb(45, 45, 48);
pub(super) const BORDER_COL: Color32 = Color32::from_rgb(69, 69, 69);
pub(super) const TEXT_BRIGHT: Color32 = Color32::from_rgb(220, 220, 220);
pub(super) const TEXT_MUTED: Color32 = Color32::from_rgb(145, 145, 145);
pub(super) const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);


/// Verarbeitet globale Shortcuts (Strg+P, Strg+Shift+F), Datei-Sprünge (F12 / Suche) & Overlays.
pub fn render_overlays(m: &mut CodeCraftModel, ctx: &egui::Context) {
    // 1. Ausstehenden Datei-Sprung (von F12 oder Projekt-Suche) zuerst öffnen
    if let Some((ref target_path, _, _)) = m.pending_jump.clone() {
        let already_active = m
            .tabs
            .get(m.active_tab)
            .and_then(|t| t.path.as_ref())
            .map(|p| p == target_path)
            .unwrap_or(false);
        if !already_active {
            controller::execute_command(
                m,
                Command::OpenFile {
                    path: target_path.to_string_lossy().to_string(),
                },
                ctx,
            );
            ctx.request_repaint();
        }
    }

    // 2. Globale Tastenkürzel abfragen
    let (open_quick_p, open_proj_search, esc_pressed) = ctx.input(|i| {
        (
            i.modifiers.command && !i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::P),
            i.modifiers.command && i.modifiers.shift && !i.modifiers.alt && i.key_pressed(egui::Key::F),
            i.key_pressed(egui::Key::Escape),
        )
    });

    if open_quick_p {
        m.quick_open_visible = !m.quick_open_visible;
        m.project_search_visible = false;
        m.quick_open_query.clear();
        m.quick_open_selected = 0;
    }
    if open_proj_search {
        m.project_search_visible = !m.project_search_visible;
        m.quick_open_visible = false;
        m.project_search_last_query.clear();
    }
    if esc_pressed {
        m.quick_open_visible = false;
        m.project_search_visible = false;
    }

    if m.quick_open_visible {
        render_quick_open(m, ctx);
    }
    if m.project_search_visible {
        render_project_search(m, ctx);
    }
}

