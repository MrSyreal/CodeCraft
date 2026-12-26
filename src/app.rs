use crate::controller;
use crate::model::CodeCraftModel;
use crate::view;
use eframe::egui;

#[derive(Default)]
pub struct CodeCraftApp {
    model: CodeCraftModel,
    fonts_loaded: bool,
    models_scan_started: bool,
    model_scan_rx: Option<std::sync::mpsc::Receiver<Vec<String>>>,
}


fn setup_vs_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let sans_candidates = [
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    ];
    for path in sans_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("vs_ui_sans".to_owned(), egui::FontData::from_owned(bytes));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "vs_ui_sans".to_owned());
            break;
        }
    }

    let mono_candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("vs_code_mono".to_owned(), egui::FontData::from_owned(bytes));
            fonts
                .families
                .entry(egui::FontFamily::Monospace)
                .or_default()
                .insert(0, "vs_code_mono".to_owned());
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn apply_vs_global_menu_style(ctx: &egui::Context) {
    ctx.style_mut(|style| {
        // IDE-Schriftgrößen global
        style.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.5));
        style.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        style.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.5));
        style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));

        // Einheitliches Design für alle Popups, Menüs & Kontextmenüs
        style.spacing.menu_margin = egui::Margin::symmetric(5.0, 5.0);
        style.spacing.menu_spacing = 2.0;
        style.spacing.item_spacing.y = 3.0;

        style.visuals.menu_rounding = egui::Rounding::same(6.0);
        style.visuals.window_rounding = egui::Rounding::same(6.0);
        style.visuals.popup_shadow = egui::epaint::Shadow {
            offset: egui::vec2(0.0, 6.0),
            blur: 18.0,
            spread: 0.0,
            color: egui::Color32::from_black_alpha(140),
        };

        style.visuals.widgets.hovered.rounding = egui::Rounding::same(4.0);
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;

        style.visuals.widgets.active.rounding = egui::Rounding::same(4.0);
    });
}

impl eframe::App for CodeCraftApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.models_scan_started {
            self.models_scan_started = true;
            let mut cfg = self.model.agents_config.for_role(&self.model.active_role).clone();
            cfg.provider = "auto".into();
            if let Some(prof) = self.model.llm_profiles.get(self.model.active_llm_profile) {
                if !prof.base_url.trim().is_empty() {
                    cfg.server = prof.base_url.clone();
                }
            }
            let urls = self.model.agents_config.discovery_urls.clone();
            let ctx_clone = ctx.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            self.model_scan_rx = Some(rx);
            std::thread::spawn(move || {
                let found = crate::controller::discover_models(&cfg, &urls);
                let _ = tx.send(found);
                ctx_clone.request_repaint();
            });
        }
        if let Some(rx) = &self.model_scan_rx {
            match rx.try_recv() {
                Ok(found) => {
                    self.model.available_models = found;
                    self.model_scan_rx = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.model_scan_rx = None;
                }
            }
        }
        if !self.fonts_loaded {
            setup_vs_fonts(ctx);
            self.fonts_loaded = true;
        }
        controller::apply_theme_visuals(ctx, self.model.theme_preset, &self.model.custom_theme);
        apply_vs_global_menu_style(ctx);
        let cc_settings_loaded = ctx.data_mut(|d| {
            let loaded = d.get_temp::<bool>(egui::Id::new("cc_settings_loaded")).unwrap_or(false);
            if !loaded {
                d.insert_temp(egui::Id::new("cc_settings_loaded"), true);
            }
            loaded
        });
        if !cc_settings_loaded {
            crate::ui::settings::load_settings_json(ctx, &mut self.model);
        }
        controller::ensure_textures(&mut self.model, ctx);
        controller::handle_shortcuts(&mut self.model, ctx);
        controller::poll_agent(&mut self.model, ctx);
        if self.model.terminals.iter_mut().any(|s| s.pty.poll()) { ctx.request_repaint(); }
        controller::poll_terminal(&mut self.model, ctx);
        self.model.lsp.poll();
        crate::updater::poll_and_render(ctx, &mut self.model);
        if let Some((bp_path, bp_line)) = self.model.dap.poll(&mut self.model.debug, &mut self.model.terminal_lines) {
            controller::open_file_at_line(&mut self.model, ctx, &bp_path, Some(bp_line));
            self.model.pending_jump = Some((bp_path, bp_line, 1));
            ctx.request_repaint();
        }
        if !self.model.ext_initial_loaded {
            controller::load_local_extensions(&mut self.model);
            controller::load_local_themes_and_snippets(&mut self.model);
        }
        controller::poll_ext_search(&mut self.model, ctx);
        crate::editor_actions::capture_line_shortcuts(ctx);
        view::render(&mut self.model, ctx);
        crate::workspace_tools::render_overlays(&mut self.model, ctx);
        crate::self_test::render_self_test_window(&mut self.model, ctx);
    }
}
