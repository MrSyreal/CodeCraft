use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, RichText};

use crate::model::{BottomTab, CodeCraftModel};

#[derive(Clone, Debug)]
struct DoctorEntry {
    category: &'static str,
    name: String,
    ok: bool,
    detail: String,
    fix_cmd: Option<String>,
}

#[derive(Clone, Debug)]
struct DoctorReport {
    entries: Vec<DoctorEntry>,
    markdown: String,
}

static DOCTOR_CACHE: OnceLock<Mutex<Option<DoctorReport>>> = OnceLock::new();

fn cache() -> &'static Mutex<Option<DoctorReport>> {
    DOCTOR_CACHE.get_or_init(|| Mutex::new(None))
}

fn check_cmd(bin: &str, args: &[&str]) -> (bool, String) {
    match Command::new(bin).args(args).output() {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let first = stdout
                .lines()
                .next()
                .or_else(|| stderr.lines().next())
                .unwrap_or("verfügbar")
                .trim()
                .to_string();
            (true, first)
        }
        _ => (false, "nicht gefunden".to_string()),
    }
}

fn install_hint(bin: &str) -> Option<String> {
    let is_win = cfg!(target_os = "windows");
    match bin {
        "rust-analyzer" => Some("rustup component add rust-analyzer".into()),
        "pyright" => Some("npm install -g pyright".into()),
        "typescript-language-server" => Some("npm install -g typescript typescript-language-server".into()),
        "clangd" => Some(if is_win { "winget install LLVM.LLVM".into() } else { "sudo apt install -y clangd".into() }),
        "git" => Some(if is_win { "winget install Git.Git".into() } else { "sudo apt install -y git".into() }),
        "python3" => Some(if is_win { "winget install Python.Python.3.12".into() } else { "sudo apt install -y python3 python3-venv python3-pip".into() }),
        "node" => Some(if is_win { "winget install OpenJS.NodeJS.LTS".into() } else { "sudo apt install -y nodejs npm".into() }),
        _ => None,
    }
}

fn ping_llm_endpoint(base_url: &str, model: &str) -> (bool, String) {
    let base = base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return (false, "Keine Base-URL konfiguriert".into());
    }
    let is_local = base.contains("127.0.0.1") || base.contains("localhost") || base.contains("192.168.");
    let timeout = if is_local {
        Duration::from_millis(900)
    } else {
        Duration::from_millis(1800)
    };
    let probe_url = if base.ends_with("/v1") || base.ends_with("/openai") {
        format!("{}/models", base)
    } else if base.contains("11434") {
        format!("{}/api/tags", base)
    } else {
        base.to_string()
    };

    let t0 = Instant::now();
    let agent = ureq::AgentBuilder::new().timeout(timeout).build();
    match agent.get(&probe_url).call() {
        Ok(resp) => {
            let ms = t0.elapsed().as_millis();
            let status = resp.status();
            let body = resp.into_string().unwrap_or_default();
            let model_found = !model.is_empty() && body.contains(model);
            if status < 400 {
                let model_info = if model_found {
                    format!("Modell '{}' geladen", model)
                } else {
                    format!("Modell: {} (nicht in Liste)", model)
                };
                (true, format!("Online ({} ms) | {}", ms, model_info))
            } else {
                (false, format!("HTTP {} ({} ms) | {}", status, ms, base))
            }
        }
        Err(ureq::Error::Status(code, _)) => {
            let ms = t0.elapsed().as_millis();
            // 401/403 bei Cloud-APIs heißt: Endpoint ist erreichbar, erwartet aber Auth-Header
            if matches!(code, 401 | 403) && !is_local {
                (true, format!("Erreichbar ({} ms, Auth nötig) | Modell: {}", ms, model))
            } else {
                (false, format!("HTTP {} ({} ms) | {}", code, ms, base))
            }
        }
        Err(_) => (false, format!("Nicht erreichbar ({})", base)),
    }
}

fn run_doctor_scan(m: &CodeCraftModel) -> DoctorReport {
    let mut entries = Vec::new();

    // 1. Toolchains
    for (bin, args) in [
        ("cargo", &["--version"][..]),
        ("rustc", &["--version"][..]),
        ("git", &["--version"][..]),
        ("python3", &["--version"][..]),
        ("node", &["--version"][..]),
    ] {
        let (ok, detail) = check_cmd(bin, args);
        entries.push(DoctorEntry {
            category: "Toolchain",
            name: bin.to_string(),
            ok,
            detail,
            fix_cmd: if ok { None } else { install_hint(bin) },
        });
    }

    // 2. LSP-Server
    for bin in ["rust-analyzer", "pyright", "typescript-language-server", "clangd"] {
        let (ok, detail) = check_cmd(bin, &["--version"]);
        entries.push(DoctorEntry {
            category: "LSP",
            name: bin.to_string(),
            ok,
            detail,
            fix_cmd: if ok { None } else { install_hint(bin) },
        });
    }

    // 3. Workspace & Build-Profile
    let ws = m
        .workspace_root
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from(".")));
    let profiles = crate::diagnostics::discover_build_profiles(&ws);
    entries.push(DoctorEntry {
        category: "Workspace",
        name: "Build-Profile".to_string(),
        ok: !profiles.is_empty(),
        detail: if profiles.is_empty() {
            m.strings.tr("No profiles detected", "Keine Profile erkannt").to_string()
        } else {
            let names: Vec<String> = profiles.iter().take(4).map(|p| p.label.clone()).collect();
            format!("{} erkannt ({})", profiles.len(), names.join(", "))
        },
        fix_cmd: None,
    });

    // 4. Aktiver KI-Provider (Live-Ping, anonymisiert ohne API-Key)
    if let Some(p) = m.llm_profiles.get(m.active_llm_profile) {
        let (ok, detail) = ping_llm_endpoint(&p.base_url, &p.model);
        entries.push(DoctorEntry {
            category: "KI / LLM",
            name: p.name.clone(),
            ok,
            detail,
            fix_cmd: if !ok && p.base_url.contains("11434") {
                Some("ollama serve".into())
            } else {
                None
            },
        });
    } else {
        entries.push(DoctorEntry {
            category: "KI / LLM",
            name: "Provider".to_string(),
            ok: false,
            detail: "Kein aktives LLM-Profil konfiguriert".to_string(),
            fix_cmd: None,
        });
    }

    // Markdown-Bericht für Bug-Reports & KI-Analyse (ohne API-Keys)
    let mut md = String::from("# CodeCraft Doctor – System-Diagnose\n\n");
    md.push_str(&format!("- **OS:** `{}` ({})\n", std::env::consts::OS, std::env::consts::ARCH));
    md.push_str("- **Version:** `CodeCraft v0.1.0`\n\n");
    md.push_str("| Bereich | Prüfung | Status | Details |\n|---|---|---|---|\n");
    for e in &entries {
        let icon = if e.ok { "OK" } else { "Fehlt" };
        md.push_str(&format!("| {} | {} | {} | {} |\n", e.category, e.name, icon, e.detail));
    }

    DoctorReport { entries, markdown: md }
}

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    let is_en = m.strings.tr("en", "de") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    if !m.show_doctor {
        return;
    }

    let needs_scan = cache().lock().map(|g| g.is_none()).unwrap_or(false);
    if needs_scan {
        let rep = run_doctor_scan(m);
        if let Ok(mut g) = cache().lock() {
            *g = Some(rep);
        }
    }

    let mut open = m.show_doctor;
    let mut trigger_rescan = false;
    let mut copy_md: Option<String> = None;
    let mut run_fix: Option<String> = None;
    let mut ask_ai_md: Option<String> = None;

    egui::Window::new(m.strings.tr("CodeCraft Doctor — System Diagnostics", "CodeCraft Doctor — System-Diagnose"))
        .open(&mut open)
        .default_width(680.0)
        .resizable(true)
        .show(ctx, |ui| {
            let theme = crate::ui::theme::current(ui.ctx());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(m.strings.tr(
                        "Toolchains, LSP & live AI endpoint check (no API keys):",
                        "Toolchains, LSP & Live-KI-Ping (ohne API-Keys):",
                    ))
                    .size(11.5)
                    .color(theme.text_muted),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(m.strings.tr("Re-check", "Erneut prüfen")).clicked() {
                        trigger_rescan = true;
                    }
                    if let Ok(guard) = cache().lock() {
                        if let Some(rep) = guard.as_ref() {
                            if ui.button(m.strings.tr("Copy Report", "Bericht kopieren")).clicked() {
                                copy_md = Some(rep.markdown.clone());
                            }
                            if ui
                                .button(RichText::new("✦ Mit KI optimieren").color(Color32::from_rgb(130, 185, 255)))
                                .on_hover_text(t("Send Doctor report to the AI agent for concrete setup & optimization suggestions", "Doctor-Bericht an den KI-Agenten übergeben für konkrete Setup- & Optimierungsvorschläge"))
                                .clicked()
                            {
                                ask_ai_md = Some(rep.markdown.clone());
                            }
                        }
                    }
                });
            });
            ui.separator();

            if let Ok(guard) = cache().lock() {
                if let Some(rep) = guard.as_ref() {
                    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        egui::Grid::new("doctor_grid")
                            .striped(true)
                            .num_columns(5)
                            .spacing([10.0, 6.0])
                            .show(ui, |ui| {
                                ui.strong("Bereich");
                                ui.strong(t("Check", "Prüfung"));
                                ui.strong("Status");
                                ui.strong("Details");
                                ui.strong("Aktion");
                                ui.end_row();

                                for e in &rep.entries {
                                    ui.label(RichText::new(e.category).size(11.5).color(theme.text_muted));
                                    ui.label(RichText::new(&e.name).strong().size(11.5));
                                    if e.ok {
                                        ui.label(RichText::new("✓ OK").color(Color32::from_rgb(80, 200, 120)).size(11.5));
                                    } else {
                                        ui.label(RichText::new("⚠ Fehlt").color(Color32::from_rgb(235, 175, 70)).size(11.5));
                                    }
                                    ui.label(RichText::new(&e.detail).size(11.5));
                                    if let Some(ref cmd) = e.fix_cmd {
                                        if ui
                                            .small_button("Install / Fix")
                                            .on_hover_text(if is_en { format!("Run in terminal: {}", cmd) } else { format!("Im Terminal ausführen: {}", cmd) })
                                            .clicked()
                                        {
                                            run_fix = Some(cmd.clone());
                                        }
                                    } else {
                                        ui.label("");
                                    }
                                    ui.end_row();
                                }
                            });
                    });
                }
            }
        });

    if trigger_rescan {
        let rep = run_doctor_scan(m);
        if let Ok(mut g) = cache().lock() {
            *g = Some(rep);
        }
        m.status_message = "System-Diagnose (Doctor) aktualisiert.".into();
    }
    if let Some(cmd) = run_fix {
        m.show_bottom_panel = true;
        m.bottom_tab = BottomTab::Terminal;
        crate::controller::start_terminal_command_async(m, &cmd);
        m.status_message = format!("Doctor Auto-Fix gestartet: {}", cmd);
    }
    if let Some(md) = copy_md {
        ctx.copy_text(md);
        m.status_message = t("Diagnostics report (without API keys) copied to clipboard.", "Diagnose-Bericht (ohne API-Keys) in Zwischenablage kopiert.").into();
    }
    if let Some(md) = ask_ai_md {
        m.show_right_chat = true;
        let prompt = format!(
            "Analysiere diesen CodeCraft-Doctor-Bericht und gib mir konkrete, priorisierte Schritte zur Behebung fehlender Komponenten und zur Optimierung meiner lokalen Entwicklungsumgebung:\n\n{}",
            md
        );
        crate::controller::send_agent_message(m, Some(prompt));
        m.status_message = t("Doctor report sent to AI agent.", "Doctor-Bericht an KI-Agenten übergeben.").into();
    }
    m.show_doctor = open;
}
