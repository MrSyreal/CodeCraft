use eframe::egui::{self, Color32, RichText};
use crate::live_stage::{
    ensure_sample_run_config, launch_scrcpy, missing_tool_hint, StageKind, StageTarget, HTML5_GAME_DEMO,
};
use crate::model::{BottomTab, CodeCraftModel};

pub(crate) fn launch_active_tab(m: &mut CodeCraftModel, force_app_win: bool) {
    let Some((tab_path, tab_content)) = m
        .tabs
        .get(m.active_tab)
        .map(|t| (t.path.clone(), t.content.clone()))
    else {
        return;
    };

    let open_app_win = force_app_win || m.live_stage.target == StageTarget::BrowserApp;
    let ws = m.workspace_root.clone();
    let plan = m
        .live_stage
        .start_for_tab(tab_path.as_deref(), &tab_content, ws.as_deref());

    if !m.browser.detached {
        m.show_bottom_panel = true;
    }
    m.bottom_tab = BottomTab::Browser;

    if plan.is_html_file {
        let lbl = plan
            .preview_url
            .clone()
            .unwrap_or_else(|| "preview://live-stage".into());
        m.browser.load_local_html(&lbl, &tab_content);
        if open_app_win {
            if let Some(p) = &tab_path {
                let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.clone());
                let url = format!("file://{}", abs.to_string_lossy());
                let _ = crate::browser::open_browser_app_window(&url);
            }
        }
    } else if let Some(url) = &plan.preview_url {
        m.browser.url_input = url.clone();
        if open_app_win {
            let _ = crate::browser::open_browser_app_window(url);
        } else {
            m.browser.navigate(url);
        }
    }

    m.event_bus.emit(crate::events::EventKind::LiveStageStarted, "live_stage", plan.label.clone());
    m.status_message = format!("{} {} {}", m.strings.t("live_stage.status_prefix"), plan.kind.icon(), plan.label);
}

pub(crate) fn on_file_saved(m: &mut CodeCraftModel) {
    m.event_bus.emit(crate::events::EventKind::FileSaved, "editor", "Ctrl+S");
    if m.live_stage.auto_reload && m.live_stage.running {
        launch_active_tab(m, false);
    }
}

pub(crate) fn render_live_stage_trigger(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let running = m.live_stage.running;
    let tip_run = m.strings.t("live_stage.run_tip");
    let tip_stop = m.strings.t("live_stage.stop_tip");
    let tip_auto = m.strings.t("live_stage.auto_tip");

    egui::ComboBox::from_id_salt("cc_live_stage_target")
        .selected_text(m.strings.t(m.live_stage.target.locale_key()))
        .width(106.0)
        .show_ui(ui, |ui| {
            for tgt in StageTarget::ALL {
                if ui.selectable_value(&mut m.live_stage.target, tgt, m.strings.t(tgt.locale_key())).clicked()
                    && tgt == StageTarget::Android
                {
                    m.live_stage.refresh_android_devices();
                }
            }
        });

    let run_lbl = if running { "↻ Live" } else { "▶ Live" };
    let btn_col = if running {
        Color32::from_rgb(34, 197, 94)
    } else {
        Color32::from_rgb(56, 189, 248)
    };
    if ui
        .add(egui::Button::new(RichText::new(run_lbl).size(11.5).strong().color(btn_col)).small())
        .on_hover_text(tip_run)
        .clicked()
    {
        launch_active_tab(m, false);
    }
    if running
        && ui
            .small_button(RichText::new("■").color(Color32::from_rgb(239, 68, 68)))
            .on_hover_text(tip_stop)
            .clicked()
    {
        m.live_stage.stop();
        m.event_bus.emit(crate::events::EventKind::LiveStageStopped, "live_stage", "stopped");
        m.status_message = m.strings.t("live_stage.stopped").to_string();
    }
    if ui
        .selectable_label(m.live_stage.auto_reload, "🔄")
        .on_hover_text(tip_auto)
        .clicked()
    {
        m.live_stage.auto_reload = !m.live_stage.auto_reload;
    }
}

pub(super) fn render_live_stage_strip(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    m.live_stage.poll();
    if m.live_stage.running {
        ctx.request_repaint_after(std::time::Duration::from_millis(120));
    }

    let pal = crate::ui::theme::current(ctx);
    ui.horizontal_wrapped(|ui| {
        let state_txt = if m.live_stage.running {
            format!("● {}", m.live_stage.active_label)
        } else {
            m.strings.t("live_stage.idle").to_string()
        };
        let state_col = if m.live_stage.running {
            Color32::from_rgb(34, 197, 94)
        } else {
            pal.text_muted
        };
        ui.label(RichText::new(state_txt).small().strong().color(state_col));

        if ui
            .small_button(format!("⚙ {}", m.strings.t("live_stage.run_json")))
            .on_hover_text(m.strings.t("live_stage.run_json_tip"))
            .clicked()
        {
            if let Some(ws) = m.workspace_root.clone() {
                match ensure_sample_run_config(&ws) {
                    Ok(p) => {
                        crate::controller::execute_command(
                            m,
                            crate::commands::Command::OpenFile {
                                path: p.to_string_lossy().to_string(),
                            },
                            ctx,
                        );
                    }
                    Err(e) => m.live_stage.push_log(format!("⚠ run.json: {e}")),
                }
            }
        }

        if ui
            .small_button(format!("📱 {}", m.strings.t("live_stage.scrcpy")))
            .on_hover_text(m.strings.t("live_stage.scrcpy_tip"))
            .clicked()
        {
            m.live_stage.refresh_android_devices();
            if !m.live_stage.android_devices.is_empty() {
                m.event_bus.emit(
                    crate::events::EventKind::AndroidDeviceDetected,
                    "adb",
                    m.live_stage.android_devices.join(", "),
                );
            }
            if let Err(e) = launch_scrcpy() {
                m.live_stage.push_log(format!("⚠ scrcpy: {e}"));
                m.live_stage.push_log(format!("💡 {}", missing_tool_hint("scrcpy")));
            }
        }

        if !m.live_stage.android_devices.is_empty() {
            ui.label(
                RichText::new(format!("ADB: {}", m.live_stage.android_devices.join(", ")))
                    .small()
                    .color(pal.accent),
            );
        }

        if ui
            .small_button(format!("🎮 {}", m.strings.t("live_stage.demo_game")))
            .on_hover_text(m.strings.t("live_stage.demo_game_tip"))
            .clicked()
        {
            let tmp = std::env::temp_dir().join("codecraft_mini_game.html");
            let _ = std::fs::write(&tmp, HTML5_GAME_DEMO);
            let url = format!("file://{}", tmp.display());
            m.browser.load_local_html(&url, HTML5_GAME_DEMO);
            let _ = crate::browser::open_browser_app_window(&url);
            m.live_stage.active_label = m.strings.t("live_stage.demo_title").to_string();
            m.live_stage.active_kind = Some(StageKind::WebStatic);
            m.live_stage.running = true;
        }
    });

    if !m.live_stage.logs.is_empty() {
        egui::CollapsingHeader::new(
            RichText::new(format!(
                "📋 {} ({})",
                m.strings.t("live_stage.logs"),
                m.live_stage.logs.len()
            ))
            .small(),
        )
        .id_salt("cc_live_stage_logs")
        .default_open(matches!(
            m.live_stage.active_kind,
            Some(StageKind::CliProgram | StageKind::NativeAppOrGame | StageKind::AndroidDevice)
        ))
        .show(ui, |ui| {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                for line in m.live_stage.logs.iter().rev().take(40).rev() {
                    ui.label(RichText::new(line).monospace().size(11.0));
                }
            });
        });
    }
}

pub(in crate::ui) fn render_extensions_strip(ui: &mut egui::Ui, ctx: &egui::Context, m: &mut CodeCraftModel) {
    super::extensions_stage_ui::render_events_wizards_db_strip(ui, ctx, m);
}
