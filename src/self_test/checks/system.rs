use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Instant;

use eframe::egui::{self};

use crate::completions::{
    cursor_line_col, get_completions,
};
use crate::lsp::LspClient;
use crate::editor::EditorTab;
use crate::model::CodeCraftModel;
use crate::workspace_tools::{detect_run_command, line_col_to_char_idx};


use super::*;

pub(super) fn run_system_and_layout_checks(cases: &mut Vec<TestCaseResult>) -> (Vec<String>, Vec<String>) {
    let mut missing_lsp_servers = Vec::new();
    let mut layout_findings = Vec::new();

    // =========================================================
    // EBENE 3: Live-System-Integration & Stress-Tests
    // =========================================================
    record(cases, "System / I/O", "Temporärer Workspace, Auto-Run & Shell-Echo", || {
        let tmp = std::env::temp_dir().join("codecraft_selftest_ws");
        let _ = std::fs::remove_dir_all(&tmp);
        let res = (|| -> Result<String, String> {
            std::fs::create_dir_all(tmp.join("src")).map_err(|e| e.to_string())?;
            std::fs::create_dir_all(tmp.join("target")).map_err(|e| e.to_string())?;
            std::fs::write(tmp.join("Cargo.toml"), "[package]\nname=\"demo\"\n").map_err(|e| e.to_string())?;
            std::fs::write(tmp.join("src/main.rs"), "fn main() {}\n").map_err(|e| e.to_string())?;
            std::fs::write(tmp.join("target/ignored.rs"), "fn ignored() {}\n").map_err(|e| e.to_string())?;

            let m = CodeCraftModel {
                workspace_root: Some(tmp.clone()),
                ..Default::default()
            };
            let run = detect_run_command(&m);
            if run.map(|(l, _)| l) != Some("cargo run") {
                return Err("Auto-Run hat Cargo.toml nicht als 'cargo run' erkannt".into());
            }

            let out = std::process::Command::new("sh")
                .args(["-c", "echo codecraft_ok"])
                .output()
                .map_err(|e| e.to_string())?;
            let stdout = String::from_utf8_lossy(&out.stdout);
            if stdout.trim() != "codecraft_ok" {
                return Err(format!("Shell-Echo unerwartet: {:?}", stdout));
            }
            let _ = std::fs::remove_dir_all(&tmp);
            Ok("Workspace I/O, Auto-Run ('cargo run') & Shell-Ausführung OK".into())
        })();
        match res {
            Ok(msg) => (TestStatus::Pass, msg),
            Err(e) => (TestStatus::Fail, e),
        }
    });

    record(cases, "Performance", "Stress-Test: 20.000-Zeilen-Datei (Cursor & Autocomplete)", || {
        let mut big = String::with_capacity(420_000);
        for i in 0..20_000 {
            big.push_str(&format!("let zeile_{} = {};\n", i, i));
        }
        let t0 = Instant::now();
        let (ln, col) = cursor_line_col(&big, big.chars().count());
        let back = line_col_to_char_idx(&big, ln, col);
        let items = get_completions("Rust", &big, "zeile_1999", &[]);
        let ms = t0.elapsed().as_millis();
        if ln == 20_001 && back == big.chars().count() && !items.is_empty() {
            if ms > 150 {
                (
                    TestStatus::Fail,
                    format!("Performance-Budget überschritten ({} ms > 150 ms bei 20.000 Zeilen)", ms),
                )
            } else {
                (TestStatus::Pass, format!("20.000 Zeilen in {} ms exakt verarbeitet ({} Treffer)", ms, items.len()))
            }
        } else {
            (TestStatus::Fail, format!("ln={}, back={}, items={}", ln, back, items.len()))
        }
    });

    record(cases, "System / LSP", "Installierte Sprachserver & LSP-Client-Verfügbarkeit", || {
        let probes = [
            ("Rust", "rust-analyzer"),
            ("Python", "pyright-langserver"),
            ("C++", "clangd"),
            ("TypeScript", "typescript-language-server"),
            ("Go", "gopls"),
        ];
        let mut found = Vec::new();
        for (lang, bin) in probes {
            let ok = std::process::Command::new("which")
                .arg(bin)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                found.push(format!("{} ({})", lang, bin));
            } else {
                missing_lsp_servers.push(format!("{} -> {}", lang, bin));
            }
        }
        let client = LspClient::default();
        let st_rs = client.server_status("Rust");
        if found.is_empty() {
            (
                TestStatus::Warn,
                format!("Kein externer LSP-Server gefunden (Fallback aktiv; Rust: {})", st_rs),
            )
        } else {
            (TestStatus::Pass, format!("Gefundene LSP-Server: {}", found.join(", ")))
        }
    });

    record(cases, "System / KI", "Lokale KI-Discovery & Modell-Scan (Ollama/OpenAI)", || {
        let m = CodeCraftModel::default();
        let mut cfg = m.agents_config.for_role(&m.active_role).clone();
        cfg.provider = "auto".into();
        let models = crate::controller::discover_models(&cfg, &m.agents_config.discovery_urls);
        let active_model = m
            .llm_profiles
            .get(m.active_llm_profile)
            .map(|p| p.model.clone())
            .unwrap_or_else(|| "auto".into());
        if models.is_empty() {
            (
                TestStatus::Warn,
                "Kein lokaler Ollama-/OpenAI-Endpunkt erreichbar (0 Modelle)".into(),
            )
        } else if active_model != "auto" && !models.contains(&active_model) {
            (
                TestStatus::Warn,
                format!(
                    "{} Modelle erkannt, aber Standard-Profilmodell '{}' fehlt lokal",
                    models.len(),
                    active_model
                ),
            )
        } else {
            let preview = models.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
            (
                TestStatus::Pass,
                format!(
                    "{} Modelle erkannt (z. B. {}); aktives Modell '{}' verfügbar",
                    models.len(),
                    preview,
                    active_model
                ),
            )
        }
    });

    // =========================================================
    // EBENE 4: Headless-Layout- & Multi-Resolution-Audit
    // =========================================================
    record(cases, "Layout / UI", "Headless Voll-UI-Audit (1920x1080, 1280x720, 900x600)", || {
        let sizes = [(1920.0_f32, 1080.0_f32), (1280.0, 720.0), (900.0, 600.0)];
        let mut max_frame_ms = 0u128;
        let mut panic_err: Option<String> = None;

        for (w, h) in sizes {
            let ctx = egui::Context::default();
            let mut m = CodeCraftModel {
                show_left_sidebar: true,
                show_right_chat: true,
                show_bottom_panel: true,
                ..Default::default()
            };
            m.tabs.push(EditorTab::new_untitled(1));
            m.active_tab = 0;
            m.welcome_active = false;

            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(w, h))),
                ..Default::default()
            };

            // 1 Warmup-Frame (Font-Atlas & Layout-Caches), danach echte Frame-Zeit messen
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let _ = ctx.run(raw.clone(), |c| {
                    crate::view::render(&mut m, c);
                });
            }));
            let t0 = Instant::now();
            let res = catch_unwind(AssertUnwindSafe(|| {
                let _ = ctx.run(raw, |c| {
                    crate::view::render(&mut m, c);
                });
            }));
            let dt = t0.elapsed().as_millis();
            max_frame_ms = max_frame_ms.max(dt);

            if res.is_err() {
                panic_err = Some(format!("UI-Panic bei {}x{}", w as u32, h as u32));
                break;
            }
            if w <= 900.0 {
                let chat_src = read_file_or_empty("src/ui/chat");
                let sb_src = read_file_or_empty("src/ui/sidebar/mod.rs");
                let has_responsive_panels = (chat_src.contains(".max_width(") || chat_src.contains(".width_range("))
                    && (sb_src.contains(".max_width(") || sb_src.contains(".width_range("));
                if !has_responsive_panels {
                    layout_findings.push(format!(
                        "Bei {}x{} mit allen 3 Panels (Sidebar + Chat + Bottom) sollte Auto-Collapse oder kompakte Panel-Breite geprüft werden (Frame: {} ms)",
                        w as u32, h as u32, dt
                    ));
                }
            }
            let max_allowed_ms: u128 = if cfg!(debug_assertions) { 33 } else { 16 };
            if dt > max_allowed_ms {
                layout_findings.push(format!(
                    "Frame-Zeit bei {}x{} lag bei {} ms (Ziel <= {} ms)",
                    w as u32, h as u32, dt, max_allowed_ms
                ));
            }
        }

        if let Some(err) = panic_err {
            (TestStatus::Fail, err)
        } else if !layout_findings.is_empty() {
            (
                TestStatus::Warn,
                format!("Alle 3 Auflösungen panikfrei (max {} ms); {} Layout-Hinweis(e): {}", max_frame_ms, layout_findings.len(), layout_findings.join(" | ")),
            )
        } else {
            if max_frame_ms > 16 {
                (TestStatus::Fail, format!("UI-Frametime-Budget überschritten (max {} ms > 16 ms)", max_frame_ms))
            } else {
                (TestStatus::Pass, format!("Alle 3 Auflösungen panikfrei & flüssig (max {} ms)", max_frame_ms))
            }
        }
    });
    (missing_lsp_servers, layout_findings)
}
