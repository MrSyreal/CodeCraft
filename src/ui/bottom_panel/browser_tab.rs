use eframe::egui::{self, RichText};
use crate::browser::{resolve_link, HtmlBlock};
use crate::model::CodeCraftModel;

fn render_browser_body(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel, id_suffix: &str) {
    m.browser.poll();
    if m.browser.loading {
        ctx.request_repaint_after(std::time::Duration::from_millis(80));
    }

    let pal = crate::ui::theme::current(ctx);
    let t_title = m.strings.t("browser.title");
    let t_run_active = m.strings.t("browser.run_active");
    let t_app_win = m.strings.t("browser.app_window");
    let t_external = m.strings.t("browser.open_external");
    let t_detach = m.strings.t("browser.detach");
    let t_rendered = m.strings.t("browser.view_rendered");
    let t_source = m.strings.t("browser.view_source");
    let t_headers = m.strings.t("browser.view_headers");
    let t_empty = m.strings.t("browser.empty_hint");

    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("🌐 {t_title}")).strong().color(pal.accent));
        ui.separator();

        if ui.add_enabled(m.browser.can_back(), egui::Button::new("◀").small()).clicked() {
            m.browser.go_back();
        }
        if ui.add_enabled(m.browser.can_forward(), egui::Button::new("▶").small()).clicked() {
            m.browser.go_forward();
        }
        if ui.small_button(if m.browser.loading { "⏳" } else { "↻" }).clicked() {
            m.browser.reload();
        }

        let resp = ui.add(
            egui::TextEdit::singleline(&mut m.browser.url_input)
                .desired_width(230.0)
                .hint_text("http://127.0.0.1:8080/"),
        );
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let url = m.browser.url_input.clone();
            m.browser.navigate(&url);
        }
        if ui.small_button("→").clicked() {
            let url = m.browser.url_input.clone();
            m.browser.navigate(&url);
        }

        ui.separator();
        for port in [8080u16, 3000, 5173, 8000, 5000] {
            if ui.small_button(format!(":{port}")).clicked() {
                m.browser.navigate(&format!("http://127.0.0.1:{port}/"));
            }
        }

        ui.separator();
        if ui.small_button(format!("▶ {t_run_active}")).clicked() {
            if let Some((tab_path, tab_content)) = m
                .tabs
                .get(m.active_tab)
                .map(|t| (t.path.clone(), t.content.clone()))
            {
                let is_html = tab_path
                    .as_ref()
                    .and_then(|p| p.extension())
                    .and_then(|e| e.to_str())
                    .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "svg"))
                    .unwrap_or(false);
                if is_html {
                    let lbl = tab_path
                        .as_ref()
                        .map(|p| format!("file://{}", p.display()))
                        .unwrap_or_else(|| "preview://active".into());
                    m.browser.load_local_html(&lbl, &tab_content);
                } else {
                    if m.live_server.is_none() {
                        crate::controller::toggle_live_server(m, tab_path.as_deref());
                    }
                    let port = m.live_server.as_ref().map(|(_, p)| *p).unwrap_or(8080);
                    let rel = tab_path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    m.browser.navigate(&format!("http://127.0.0.1:{port}/{rel}"));
                }
            }
        }

        if ui.selectable_label(m.browser.detached, "⬈").on_hover_text(t_detach).clicked() {
            m.browser.detached = !m.browser.detached;
        }
        if ui.small_button(format!("🪟 {t_app_win}")).clicked() {
            let url = crate::browser::normalize_url(&m.browser.url_input);
            if let Err(e) = crate::browser::open_browser_app_window(&url) {
                m.browser.error = Some(e.to_string());
            }
        }
        if ui.small_button(format!("🌐 {t_external}")).clicked() {
            let url = crate::browser::normalize_url(&m.browser.url_input);
            crate::controller::open_url_in_browser(m, &url);
        }
    });

    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut m.browser.view_mode, 0, t_rendered);
        ui.selectable_value(&mut m.browser.view_mode, 1, t_source);
        ui.selectable_value(&mut m.browser.view_mode, 2, t_headers);
        ui.separator();
        if let Some(code) = m.browser.status_code {
            let col = if code < 400 { pal.accent } else { egui::Color32::from_rgb(239, 68, 68) };
            ui.label(RichText::new(format!("HTTP {code}")).small().strong().color(col));
        }
        if !m.browser.content_type.is_empty() {
            ui.label(RichText::new(&m.browser.content_type).small().color(pal.text_muted));
        }
        if !m.browser.page_title.is_empty() {
            ui.label(RichText::new(format!("— {}", m.browser.page_title)).small().strong());
        }
        if let Some(err) = &m.browser.error {
            ui.label(RichText::new(format!("⚠ {err}")).small().color(egui::Color32::from_rgb(239, 68, 68)));
        }
    });

    super::live_stage_ui::render_live_stage_strip(ui, ctx, m);
    super::live_stage_ui::render_extensions_strip(ui, ctx, m);
    ui.separator();

    egui::ScrollArea::vertical()
        .id_salt(format!("cc_internal_browser_{id_suffix}"))
        .show(ui, |ui| {
            if m.browser.view_mode == 1 {
                let mut src = m.browser.raw_body.clone();
                ui.add(
                    egui::TextEdit::multiline(&mut src)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(f32::INFINITY)
                        .desired_rows(10),
                );
                return;
            }
            if m.browser.view_mode == 2 {
                egui::Grid::new(format!("cc_browser_hdrs_{id_suffix}")).striped(true).show(ui, |ui| {
                    for (k, v) in &m.browser.headers {
                        ui.strong(k);
                        ui.label(v);
                        ui.end_row();
                    }
                });
                return;
            }

            if m.browser.blocks.is_empty() {
                ui.label(RichText::new(t_empty).color(pal.text_muted));
                return;
            }

            let mut nav_target: Option<String> = None;
            let base = m.browser.current_url.clone();
            for block in &m.browser.blocks {
                match block {
                    HtmlBlock::Heading { level, text } => {
                        let sz = match level {
                            1 => 20.0_f32,
                            2 => 16.5_f32,
                            _ => 14.0_f32,
                        };
                        ui.label(RichText::new(text).size(sz).strong());
                    }
                    HtmlBlock::Paragraph(text) => {
                        ui.label(text);
                    }
                    HtmlBlock::Link { text, href } => {
                        if ui.link(text).on_hover_text(href).clicked() {
                            nav_target = Some(resolve_link(&base, href));
                        }
                    }
                    HtmlBlock::Code(code) => {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.label(RichText::new(code).monospace().size(11.5));
                        });
                    }
                    HtmlBlock::Separator => {
                        ui.separator();
                    }
                }
            }
            if let Some(target) = nav_target {
                m.browser.navigate(&target);
            }
        });
}

pub(super) fn render_browser_tab(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    if m.browser.detached {
        let pal = crate::ui::theme::current(ctx);
        ui.horizontal(|ui| {
            ui.label(RichText::new(m.strings.t("browser.detached_hint")).color(pal.text_muted));
            if ui.small_button(format!("📌 {}", m.strings.t("browser.redock"))).clicked() {
                m.browser.detached = false;
            }
        });
        return;
    }
    render_browser_body(ui, ctx, m, "docked");
}

pub(super) fn render_floating_browser(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.browser.detached {
        return;
    }
    let mut open = m.browser.detached;
    let title = format!("🌐 {}", m.strings.t("browser.title"));
    egui::Window::new(title)
        .id(egui::Id::new("cc_floating_browser_window"))
        .open(&mut open)
        .resizable(true)
        .default_size([720.0, 440.0])
        .show(ctx, |ui| {
            render_browser_body(ui, ctx, m, "floating");
        });
    m.browser.detached = open;
}

pub(crate) fn open_path_in_internal_browser(m: &mut CodeCraftModel, path: &std::path::Path) {
    if !m.browser.detached { m.show_bottom_panel = true; }
    m.bottom_tab = crate::model::BottomTab::Browser;
    let is_html = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| matches!(e.to_ascii_lowercase().as_str(), "html" | "htm" | "svg"))
        .unwrap_or(false);
    if is_html {
        let content = m
            .tabs
            .iter()
            .find(|t| t.path.as_deref() == Some(path))
            .map(|t| t.content.clone())
            .or_else(|| std::fs::read_to_string(path).ok())
            .unwrap_or_default();
        let lbl = format!("file://{}", path.display());
        m.browser.load_local_html(&lbl, &content);
    } else {
        if m.live_server.is_none() {
            crate::controller::toggle_live_server(m, Some(path));
        }
        let port = m.live_server.as_ref().map(|(_, p)| *p).unwrap_or(8080);
        let rel = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        m.browser.navigate(&format!("http://127.0.0.1:{port}/{rel}"));
    }
}
