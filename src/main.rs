mod workspace_tools;
mod editor_actions;
mod completions;
mod ui;
mod llm;
mod search;
mod testing;
mod debug;
mod git;
mod terminal;
mod diff;
mod installer;
mod lsp;
mod autocomplete;
mod highlight;
mod model;
mod controller;
mod view;
mod agent;
mod app;
mod commands;
mod editor;
mod i18n;

use app::CodeCraftApp;
use eframe::egui::IconData;

fn load_icon() -> IconData {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes)
        .expect("assets/icon.png konnte nicht geladen werden")
        .into_rgba8();
    let (width, height) = img.dimensions();
    IconData {
        rgba: img.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--self-test") {
        #[cfg(feature = "maintainer-qa")]
        {
            let ok = self_test::run_cli_self_test();
            std::process::exit(if ok { 0 } else { 1 });
        }

        #[cfg(not(feature = "maintainer-qa"))]
        {
            eprintln!("--self-test requires building with `--features maintainer-qa`.");
            std::process::exit(2);
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("CodeCraft")
            .with_icon(load_icon()),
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


