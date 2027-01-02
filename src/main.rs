mod crash_log;
mod platform;
mod self_test;
mod workspace_tools;
mod editor_actions;
mod completions;
mod ui;
mod llm;
mod sandbox;
mod simulator;
mod gui_designer;
mod variables;
mod browser;
mod live_stage;
mod wizards;
mod requirements;
mod events;
mod db;
mod search;
mod testing;
mod updater;
mod dap;
mod debug;
mod git;
mod terminal;
mod diff;
mod diagnostics;
mod installer;
mod lsp;
mod autocomplete;
mod highlight;
mod model;
mod controller;
mod view;
mod agent;
mod app;
mod chat_sessions;
mod commands;
mod editor;
// Vorbereitete Logik für Multi-Cursor (UI folgt); noch ohne Aufrufer.
#[allow(dead_code)]
mod multi_cursor;
mod i18n;

use app::CodeCraftApp;
use eframe::egui::IconData;

fn load_icon() -> Option<IconData> {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn main() -> eframe::Result<()> {
    crash_log::install_panic_hook();
    if std::env::args().any(|a| a == "--self-test") {
        let as_json = std::env::args().any(|a| a == "--json");
        let ok = if as_json {
            self_test::run_cli_self_test_json()
        } else {
            self_test::run_cli_self_test()
        };
        std::process::exit(if ok { 0 } else { 1 });
    }
    let mut viewport = eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("CodeCraft")
            ;
    if let Some(icon) = load_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "CodeCraft",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(eframe::egui::Visuals::dark());
            Ok(Box::new(CodeCraftApp::default()))
        }),
    )
}


