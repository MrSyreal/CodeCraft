use eframe::egui;

fn token_color(tok: &str, trimmed_line: &str, pal: &crate::ui::theme::ThemePalette) -> egui::Color32 {
    if trimmed_line.starts_with('#') {
        return egui::Color32::from_rgb(176, 114, 224); // Markdown-Header / Preprocessor
    }
    if trimmed_line.starts_with("//") || trimmed_line.starts_with("/*") || trimmed_line.starts_with("--") {
        return pal.text_muted.linear_multiply(0.55); // Kommentar
    }
    if tok.starts_with('"') || tok.starts_with('\'') || tok.starts_with('`') {
        return egui::Color32::from_rgb(209, 134, 92); // Strings / Inline-Code
    }
    if tok.starts_with("**") || tok.starts_with("__") || tok.starts_with('-') || tok.starts_with('*') {
        return egui::Color32::from_rgb(92, 168, 224); // Markdown-Bold / Listen
    }
    if matches!(
        tok,
        "fn" | "pub" | "let" | "mut" | "if" | "else" | "match" | "for" | "while" | "loop"
            | "struct" | "enum" | "impl" | "use" | "mod" | "return" | "async" | "await"
            | "def" | "class" | "import" | "from" | "const" | "var" | "function" | "export"
    ) {
        return egui::Color32::from_rgb(104, 184, 118); // Keywords
    }
    if tok.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return egui::Color32::from_rgb(220, 185, 95); // Zahlen
    }
    pal.text_muted.linear_multiply(0.62)
}

fn render_loupe(
    ctx: &egui::Context,
    g_idx: usize,
    map_rect: egui::Rect,
    pointer_y: f32,
    lines: &[&str],
    filename: &str,
    pal: &crate::ui::theme::ThemePalette,
) {
    let total = lines.len().max(1);
    let ratio = ((pointer_y - map_rect.top()) / map_rect.height().max(1.0)).clamp(0.0, 1.0);
    let center_line = ((ratio * (total.saturating_sub(1)) as f32).round() as usize).min(total - 1);
    let start = center_line.saturating_sub(3);
    let end = (start + 7).min(total);
    let snippet = lines[start..end].join("\n");

    let loupe_w = 430.0_f32.min((map_rect.left() - 16.0).max(200.0));
    let loupe_h = ((end - start) as f32 * 16.5 + 26.0).clamp(64.0, 180.0);
    let screen = ctx.screen_rect();
    let x = (map_rect.left() - loupe_w - 8.0).max(screen.left() + 8.0);
    let y = (pointer_y - loupe_h * 0.5).clamp(screen.top() + 8.0, (screen.bottom() - loupe_h - 8.0).max(screen.top() + 8.0));

    egui::Area::new(egui::Id::new(("cc_minimap_loupe", g_idx)))
        .order(egui::Order::Tooltip)
        .interactable(false)
        .fixed_pos(egui::pos2(x, y))
        .show(ctx, |ui| {
            egui::Frame::none()
                .fill(crate::ui::theme::blend(pal.bg_editor, pal.bg_chrome, 0.25))
                .stroke(egui::Stroke::new(1.0_f32, pal.border))
                .rounding(egui::Rounding::same(4.0))
                .inner_margin(egui::Margin::symmetric(8.0, 6.0))
                .shadow(egui::epaint::Shadow {
                    offset: egui::vec2(0.0, 4.0),
                    blur: 10.0,
                    spread: 0.0,
                    color: egui::Color32::from_black_alpha(120),
                })
                .show(ui, |ui| {
                    ui.set_width(loupe_w);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("L{}–{}", start + 1, end))
                                .size(10.5)
                                .color(pal.text_muted),
                        );
                    });
                    let mut job = crate::highlight::highlight_to_layout_job(&snippet, filename, 11.5);
                    job.wrap.max_width = loupe_w - 16.0;
                    job.wrap.max_rows = 8;
                    ui.label(job);
                });
        });
}

pub(super) fn minimap_layout_width(ui: &egui::Ui, content: &str) -> f32 {
    if !crate::ui::settings::editor_minimap_enabled(ui.ctx())
        || ui.available_width() < 460.0
        || ui.available_height() < 80.0
    {
        return 0.0;
    }
    let visible_lines = (ui.available_height() / 18.0).max(12.0) as usize;
    if content.lines().count() <= visible_lines {
        return 0.0;
    }
    crate::ui::settings::editor_minimap_width(ui.ctx())
}

pub(super) fn take_scroll_req(ctx: &egui::Context, g_idx: usize) -> Option<f32> {
    let id = egui::Id::new(("cc_minimap_scroll_req", g_idx));
    ctx.data_mut(|d| {
        let v = d.get_temp::<f32>(id);
        if v.is_some() {
            d.remove::<f32>(id);
        }
        v
    })
}

pub(super) struct MinimapParams<'a> {
    pub g_idx: usize,
    pub content: &'a str,
    pub filename: &'a str,
    pub active_line: usize,
    pub scroll_offset_y: f32,
    pub content_h: f32,
    pub viewport_h: f32,
}

pub(super) fn render_editor_minimap(ui: &mut egui::Ui, params: MinimapParams<'_>) {
    let MinimapParams {
        g_idx,
        content,
        filename,
        active_line,
        scroll_offset_y,
        content_h,
        viewport_h,
    } = params;
    if !crate::ui::settings::editor_minimap_enabled(ui.ctx()) {
        return;
    }
    let map_w = crate::ui::settings::editor_minimap_width(ui.ctx());
    let avail = ui.available_size();
    if avail.x < 24.0 || avail.y < 80.0 {
        return;
    }
    let w = map_w.min(avail.x);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, avail.y), egui::Sense::click_and_drag());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let pal = crate::ui::theme::current(ui.ctx());
    let p = ui.painter();
    p.rect_filled(
        rect,
        egui::Rounding::ZERO,
        crate::ui::theme::blend(pal.bg_chrome, pal.bg_editor, 0.35),
    );
    p.vline(rect.left(), rect.y_range(), egui::Stroke::new(1.0_f32, pal.border));

    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len().max(1);
    let step = (total_lines / 220).max(1);
    let bar_h = (rect.height() / (total_lines.min(220) as f32)).clamp(1.2, 2.8);
    let usable_w = (w - 10.0).max(8.0);

    for (idx, line) in lines.iter().enumerate().step_by(step).take(220) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let y = rect.top() + (idx as f32 / total_lines as f32) * (rect.height() - bar_h);
        let indent_chars = line.chars().take_while(|c| *c == ' ' || *c == '\t').count().min(24);
        let mut x = rect.left() + 5.0 + (indent_chars as f32 / 90.0) * usable_w;
        let max_x = rect.right() - 4.0;

        for tok in trimmed.split_whitespace().take(10) {
            let rem = max_x - x;
            if rem < 1.0 {
                break;
            }
            let raw_w = (tok.chars().count() as f32 / 90.0) * usable_w;
            let seg_w = raw_w.min(rem).max(1.0_f32.min(rem));
            let r = egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(seg_w, bar_h.max(1.0)));
            p.rect_filled(r, egui::Rounding::same(0.4), token_color(tok, trimmed, &pal));
            x += seg_w + 1.5;
        }
    }

    // Sichtbarer Viewport-Rahmen (Kate-Stil)
    let eff_content_h = content_h.max(viewport_h).max(1.0);
    let thumb_ratio = (viewport_h / eff_content_h).clamp(0.05, 1.0);
    let thumb_h = (rect.height() * thumb_ratio).clamp(20.0, rect.height().max(20.0));
    let max_scroll = (eff_content_h - viewport_h).max(0.0);
    let scroll_frac = if max_scroll > 0.5 {
        (scroll_offset_y / max_scroll).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_y = rect.top() + scroll_frac * (rect.height() - thumb_h);
    let thumb = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 1.0, thumb_y),
        egui::vec2((w - 2.0).max(2.0), thumb_h),
    );
    p.rect_filled(thumb, egui::Rounding::same(1.5), pal.accent.linear_multiply(0.16));
    p.rect_stroke(thumb, egui::Rounding::same(1.5), egui::Stroke::new(1.2_f32, pal.accent.linear_multiply(0.85)));

    // Cursorzeilen-Markierung
    let cur_frac = (active_line.saturating_sub(1).min(total_lines) as f32) / (total_lines as f32);
    let cur_y = rect.top() + cur_frac * (rect.height() - 2.0);
    p.hline(
        (rect.left() + 2.0)..=(rect.right() - 2.0),
        cur_y,
        egui::Stroke::new(1.5_f32, pal.accent),
    );

    // Kate-Lupe beim Hovern über der Minimap
    if resp.hovered() {
        if let Some(pos) = ui.ctx().pointer_hover_pos() {
            render_loupe(ui.ctx(), g_idx, rect, pos.y, &lines, filename, &pal);
        }
    }

    // Klick / Drag -> Ziel-Scroll-Offset anfordern
    if (resp.clicked() || resp.dragged()) && max_scroll > 0.5 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let ratio = ((pos.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
            let target_y = (ratio * eff_content_h - viewport_h * 0.5).clamp(0.0, max_scroll);
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new(("cc_minimap_scroll_req", g_idx)), target_y));
            ui.ctx().request_repaint();
        }
    }
}
