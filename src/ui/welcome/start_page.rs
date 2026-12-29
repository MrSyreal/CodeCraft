use eframe::egui::{self, Color32, RichText, Rounding, Stroke, Vec2};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

fn welcome_action_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    primary: bool,
    pal: &crate::ui::theme::ThemePalette,
) -> egui::Response {
    let text_col = if primary { Color32::WHITE } else { pal.text_bright };
    let fill = if primary { pal.accent } else { pal.bg_chrome };
    let stroke = if primary {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, pal.border)
    };
    ui.scope(|ui| {
        if !primary {
            let v = ui.visuals_mut();
            v.widgets.hovered.weak_bg_fill = pal.hover_bg;
            v.widgets.hovered.bg_fill = pal.hover_bg;
            v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent.linear_multiply(0.55));
            v.widgets.active.weak_bg_fill = pal.hover_bg;
            v.widgets.active.bg_fill = pal.hover_bg;
        }
        ui.add(
            egui::Button::new(RichText::new(label).size(12.5).color(text_col))
                .fill(fill)
                .stroke(stroke)
                .rounding(Rounding::same(5.0))
                .min_size(Vec2::new(width, 30.0)),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
    })
    .inner
}

fn render_start_actions(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    btn_w: f32,
    pal: &crate::ui::theme::ThemePalette,
) {
    ui.label(
        RichText::new(m.strings.tr("Start", "Start"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(10.0);
    if welcome_action_button(
        ui,
        m.strings.tr("📁 Open Folder", "📁 Ordner öffnen"),
        btn_w,
        true,
        pal,
    )
    .clicked()
    {
        controller::execute_command(m, Command::OpenFolder, ctx);
    }
    ui.add_space(6.0);
    if welcome_action_button(
        ui,
        m.strings.tr("💻 Open PTY Terminal", "💻 PTY-Terminal öffnen"),
        btn_w,
        false,
        pal,
    )
    .clicked()
    {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Terminal;
        let ws = m.workspace_root.clone();
        m.active_pty_mut().start(ws.as_deref());
    }
    ui.add_space(6.0);
    if welcome_action_button(
        ui,
        m.strings.tr(
            "🔍 Search in Workspace (Ctrl+Shift+F)",
            "🔍 Im Workspace suchen (Strg+Umschalt+F)",
        ),
        btn_w,
        false,
        pal,
    )
    .clicked()
    {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Search;
    }
    ui.add_space(6.0);
    if welcome_action_button(
        ui,
        m.strings.tr("🐞 Open Debug & Tests", "🐞 Debuggen & Tests öffnen"),
        btn_w,
        false,
        pal,
    )
    .clicked()
    {
        m.show_left_sidebar = true;
        m.sidebar_mode = SidebarMode::Debug;
    }
}

fn render_get_started(
    ui: &mut egui::Ui,
    m: &CodeCraftModel,
    pal: &crate::ui::theme::ThemePalette,
) {
    ui.label(
        RichText::new(m.strings.tr("Get Started", "Erste Schritte"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(10.0);
    ui.label(
        RichText::new(m.strings.tr(
            "1. Open a project folder in the Explorer on the left.",
            "1. Öffne links einen Projektordner im Explorer.",
        ))
        .color(pal.text_bright),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(m.strings.tr(
            "2. Select a file – highlighting & suggestions start automatically.",
            "2. Wähle eine Datei – Highlighting & Vorschläge starten automatisch.",
        ))
        .color(pal.text_bright),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(m.strings.tr(
            "3. Use the AI agents on the right (Planner, Coder, Reviewer).",
            "3. Nutze die KI-Agenten rechts (Planner, Coder, Reviewer).",
        ))
        .color(pal.text_bright),
    );
    ui.add_space(16.0);

    ui.label(
        RichText::new(m.strings.tr("Key Shortcuts", "Wichtige Tastenkürzel"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(8.0);
    for (keys, desc) in [
        (m.strings.tr("Ctrl + F / H", "Strg + F / H"), m.strings.tr("Find & Replace", "Suchen & Ersetzen")),
        (m.strings.tr("Ctrl + Shift + F", "Strg + Umschalt + F"), m.strings.tr("Global Search", "Globale Suche")),
        (m.strings.tr("Ctrl + G", "Strg + G"), m.strings.tr("Go to Line", "Gehe zu Zeile")),
        ("Tab / ↑↓", m.strings.tr("Autocomplete", "Autovervollständigung")),
        ("F5 / F10 / F11", m.strings.tr("Debug / Over / Into", "Debuggen / Over / Into")),
    ] {
        ui.horizontal(|ui| {
            ui.monospace(RichText::new(keys).color(pal.accent).size(11.5));
            ui.label(RichText::new(format!("– {}", desc)).color(pal.text_muted).size(11.5));
        });
    }
}

pub(super) fn render_start(
    ui: &mut egui::Ui,
    m: &mut CodeCraftModel,
    ctx: &egui::Context,
    content_w: f32,
) {
    let pal = crate::ui::theme::current(ui.ctx());
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        let active_logo = if pal.is_light {
            m.logo_tex_light.as_ref().or(m.logo_tex.as_ref())
        } else {
            m.logo_tex.as_ref()
        };
        if let Some(tex) = active_logo {
            let size = tex.size_vec2();
            let max_w = 440.0_f32.min(content_w * 0.72);
            let aspect = if size.x > 0.0 { size.y / size.x } else { 1.0 };
            ui.image((tex.id(), Vec2::new(max_w, max_w * aspect)));
        }
        ui.add_space(12.0);
        ui.label(
            RichText::new(m.strings.tr("Welcome to CodeCraft", "Willkommen bei CodeCraft"))
                .size(26.0)
                .strong()
                .color(pal.text_bright),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(m.strings.tr(
                "Your cross-platform IDE with local AI agents, real PTY terminal, syntax highlighting and built-in debugger.",
                "Deine plattformübergreifende IDE mit lokalen KI-Agenten, echtem PTY-Terminal, Syntax-Highlighting und integriertem Debugger.",
            ))
            .size(13.5)
            .color(pal.text_muted),
        );
    });

    ui.add_space(28.0);
    if content_w >= 580.0 {
        let gap = 40.0_f32;
        let left_w = (content_w * 0.42).clamp(240.0, 320.0);
        let right_w = (content_w - left_w - gap).max(200.0);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(left_w);
                    ui.set_max_width(left_w);
                    render_start_actions(ui, m, ctx, left_w, &pal);
                },
            );
            ui.add_space(gap);
            ui.allocate_ui_with_layout(
                Vec2::new(right_w, 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_min_width(right_w);
                    ui.set_max_width(right_w);
                    render_get_started(ui, m, &pal);
                },
            );
        });
    } else {
        let btn_w = content_w.min(320.0);
        render_start_actions(ui, m, ctx, btn_w, &pal);
        ui.add_space(18.0);
        render_get_started(ui, m, &pal);
    }
}
