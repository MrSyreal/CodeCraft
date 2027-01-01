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
        RichText::new(m.strings.t("tr.start_a6122a"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(10.0);
    if welcome_action_button(
        ui,
        m.strings.t("tr.open_folder_71bc57"),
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
        m.strings.t("tr.open_pty_terminal_943b6d"),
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
        m.strings.t("tr.search_in_workspace_ctrl_shift_f_d30a59"),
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
        m.strings.t("tr.open_debug_tests_84cd55"),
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
        RichText::new(m.strings.t("tr.get_started_e0c433"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(10.0);
    ui.label(
        RichText::new(m.strings.t("tr.1_open_a_project_folder_in_the_explorer_on_the_lef_3a0cde"))
        .color(pal.text_bright),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(m.strings.t("tr.2_select_a_file_highlighting_suggestions_start_aut_2b9d39"))
        .color(pal.text_bright),
    );
    ui.add_space(2.0);
    ui.label(
        RichText::new(m.strings.t("tr.3_use_the_ai_agents_on_the_right_planner_coder_rev_141b72"))
        .color(pal.text_bright),
    );
    ui.add_space(16.0);

    ui.label(
        RichText::new(m.strings.t("tr.key_shortcuts_5389cb"))
            .size(16.0)
            .strong()
            .color(pal.text_bright),
    );
    ui.add_space(8.0);
    for (keys, desc) in [
        (m.strings.t("tr.ctrl_f_h_2e3c32"), m.strings.t("tr.find_replace_ec59a5")),
        (m.strings.t("tr.ctrl_shift_f_c82075"), m.strings.t("tr.global_search_bb9343")),
        (m.strings.t("tr.ctrl_g_2cd466"), m.strings.t("tr.go_to_line_65d89e")),
        ("Tab / ↑↓", m.strings.t("tr.autocomplete_84f83b")),
        ("F5 / F10 / F11", m.strings.t("tr.debug_over_into_220115")),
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
            RichText::new(m.strings.t("tr.welcome_to_codecraft_3cbfe9"))
                .size(26.0)
                .strong()
                .color(pal.text_bright),
        );
        ui.add_space(6.0);
        ui.label(
            RichText::new(m.strings.t("tr.your_cross_platform_ide_with_local_ai_agents_real__d6acb8"))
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
