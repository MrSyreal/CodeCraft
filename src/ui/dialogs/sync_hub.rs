use std::sync::{Mutex, OnceLock};

use eframe::egui::{self, Color32, RichText};

use crate::model::CodeCraftModel;
use crate::sync::{
    self, RiskLevel, SignatureStatus, SyncManifest, DEFAULT_INTERNET_MANIFEST_URL, DEFAULT_LAN_PORT,
};

struct SyncUiState {
    lan_port_str: String,
    lan_token: String,
    remote_url: String,
    proposal_title: String,
    proposal_summary: String,
    last_manifest: Option<SyncManifest>,
    feedback: String,
}

impl Default for SyncUiState {
    fn default() -> Self {
        Self {
            lan_port_str: DEFAULT_LAN_PORT.to_string(),
            lan_token: String::new(),
            remote_url: DEFAULT_INTERNET_MANIFEST_URL.to_string(),
            proposal_title: "Performance- & Qualitäts-Optimierung".into(),
            proposal_summary: "Verifiziert mit CodeCraft Self-Test.".into(),
            last_manifest: None,
            feedback: "Opt-in: Kein Netzwerkverkehr aktiv, bis du eine Aktion startest.".into(),
        }
    }
}

static SYNC_UI: OnceLock<Mutex<SyncUiState>> = OnceLock::new();

fn ui_state() -> &'static Mutex<SyncUiState> {
    SYNC_UI.get_or_init(|| Mutex::new(SyncUiState::default()))
}

pub(super) fn render(ctx: &egui::Context, m: &mut CodeCraftModel) {
    let is_en = m.strings.tr("en", "de") == "en";
    let t = |en: &'static str, de: &'static str| if is_en { en } else { de };
    if !m.show_sync_hub {
        return;
    }

    let mut open = m.show_sync_hub;
    let mut copy_bundle: Option<String> = None;
    let mut open_github = false;
    let mut reload_agents = false;
    let mut review_prompt: Option<String> = None;

    egui::Window::new(m.strings.tr(
        "CodeCraft Sync-Hub (LAN & Internet)",
        "CodeCraft Sync-Hub (LAN & Internet)",
    ))
    .open(&mut open)
    .default_width(690.0)
    .resizable(true)
    .show(ctx, |ui| {
        let theme = crate::ui::theme::current(ui.ctx());
        let Ok(mut st) = ui_state().lock() else { return };

        // 1. LAN-Hub Server + optionaler LAN-Token
        ui.strong("1. Lokaler LAN-Hub (Peer-Sync im Heimnetz)");
        ui.horizontal(|ui| {
            ui.label("Port:");
            ui.add_sized([64.0, 20.0], egui::TextEdit::singleline(&mut st.lan_port_str));
            ui.label("LAN-Token (optional):");
            if ui
                .add_sized(
                    [150.0, 20.0],
                    egui::TextEdit::singleline(&mut st.lan_token).password(true),
                )
                .changed()
            {
                sync::set_lan_token(&st.lan_token);
            }
            if let Some(active_port) = sync::is_lan_server_running() {
                ui.label(
                    RichText::new(format!("● Aktiv :{}", active_port))
                        .color(Color32::from_rgb(80, 200, 120)),
                );
                if ui.button(t("Stop", "Stoppen")).clicked() {
                    sync::stop_lan_server();
                    st.feedback = "LAN-Hub gestoppt.".into();
                }
            } else if ui.button("▶ LAN-Hub starten").clicked() {
                sync::set_lan_token(&st.lan_token);
                let port = st
                    .lan_port_str
                    .trim()
                    .parse::<u16>()
                    .unwrap_or(DEFAULT_LAN_PORT);
                match sync::start_lan_server(port) {
                    Ok(p) => {
                        st.feedback =
                            format!("LAN-Hub aktiv: http://127.0.0.1:{}/manifest.json", p);
                    }
                    Err(e) => st.feedback = e,
                }
            }
        });
        ui.separator();

        // 2. Einheitlicher Pull-Client (LAN & Internet)
        ui.strong("2. Optimierungen & Updates abrufen (LAN oder Internet)");
        ui.horizontal(|ui| {
            if ui.small_button("🌐 Internet (GitHub)").clicked() {
                st.remote_url = DEFAULT_INTERNET_MANIFEST_URL.to_string();
            }
            if ui.small_button("🏠 Lokal (LAN)").clicked() {
                let port = sync::is_lan_server_running().unwrap_or(DEFAULT_LAN_PORT);
                st.remote_url = format!("http://127.0.0.1:{}/manifest.json", port);
            }
        });
        ui.horizontal(|ui| {
            ui.label("Manifest-URL:");
            ui.add_sized([410.0, 20.0], egui::TextEdit::singleline(&mut st.remote_url));
            if ui.button("⬇ Abrufen").clicked() {
                match sync::fetch_manifest(&st.remote_url) {
                    Ok(manifest) => {
                        st.feedback = if is_en { format!("Manifest v{} loaded ({} proposals, source: {}).",
                            manifest.version,
                            manifest.proposals.len(),
                            manifest.source
                        ) } else { format!("Manifest v{} geladen ({} Vorschläge, Quelle: {}).",
                            manifest.version,
                            manifest.proposals.len(),
                            manifest.source
                        ) };
                        st.last_manifest = Some(manifest);
                    }
                    Err(e) => st.feedback = e,
                }
            }
        });
        if let Some(manifest) = st.last_manifest.clone() {
            let sig_status = sync::verify_manifest_signature(&manifest, None);
            let (sig_txt, sig_col) = match sig_status {
                SignatureStatus::Valid => (t("🔐 Ed25519 valid", "🔐 Ed25519 gültig"), Color32::from_rgb(80, 200, 120)),
                SignatureStatus::Unsigned => ("⚠ Unsigniert", Color32::from_rgb(235, 185, 70)),
                SignatureStatus::Invalid => (t("❌ Invalid signature!", "❌ Signatur ungültig!"), Color32::from_rgb(235, 95, 95)),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(sig_txt).color(sig_col).strong().size(11.5));
                ui.label(
                    RichText::new(if is_en { format!("v{} | {} | {} proposals",
                        manifest.version,
                        manifest.source,
                        manifest.proposals.len()
                    ) } else { format!("v{} | {} | {} Vorschläge",
                        manifest.version,
                        manifest.source,
                        manifest.proposals.len()
                    ) })
                    .size(11.5)
                    .color(theme.text_muted),
                );
                if manifest.agents_json.is_some()
                    && sig_status != SignatureStatus::Invalid
                    && ui.small_button(t("Apply agents.json", "agents.json übernehmen")).clicked()
                {
                    match sync::apply_manifest_agents_json(&manifest) {
                        Ok(msg) => {
                            st.feedback = msg;
                            reload_agents = true;
                        }
                        Err(e) => st.feedback = e,
                    }
                }
            });
        }
        ui.separator();

        // 3. Eigene verifizierte Optimierung teilen
        ui.strong("3. Eigene Optimierung teilen (anonymisiert, ohne API-Keys)");
        ui.horizontal(|ui| {
            ui.label("Titel:");
            ui.add_sized([250.0, 20.0], egui::TextEdit::singleline(&mut st.proposal_title));
            ui.label("Notiz:");
            ui.add_sized(
                [250.0, 20.0],
                egui::TextEdit::singleline(&mut st.proposal_summary),
            );
        });
        ui.horizontal(|ui| {
            if ui.button("📡 An LAN-Hub / Relay senden").clicked() {
                sync::set_lan_token(&st.lan_token);
                match sync::create_local_proposal(&st.proposal_title, &st.proposal_summary, 34, 0) {
                    Ok(prop) => match sync::push_proposal_to_hub(&st.remote_url, &prop) {
                        Ok(resp) => st.feedback = format!("Erfolgreich gesendet: {}", resp),
                        Err(e) => st.feedback = e,
                    },
                    Err(e) => st.feedback = e,
                }
            }
            if ui.button(t("🌐 Copy & open GitHub PR bundle", "🌐 GitHub-PR-Bundle kopieren & öffnen")).clicked() {
                match sync::create_local_proposal(&st.proposal_title, &st.proposal_summary, 34, 0) {
                    Ok(prop) => {
                        copy_bundle = Some(sync::build_pr_markdown(&prop));
                        open_github = true;
                        st.feedback = t("Anonymized PR bundle copied & GitHub opened.", "Anonymisiertes PR-Bundle kopiert & GitHub geöffnet.").into();
                    }
                    Err(e) => st.feedback = e,
                }
            }
        });

        // 4. Empfangene Vorschläge mit Statik-Ampel (Stufe 1) & KI-Review (Stufe 2)
        let mut all_proposals = sync::list_received_proposals();
        if let Some(ref manifest) = st.last_manifest {
            for p in &manifest.proposals {
                if !all_proposals.iter().any(|x| x.id == p.id) {
                    all_proposals.push(p.clone());
                }
            }
        }
        if !all_proposals.is_empty() {
            ui.separator();
            ui.strong(if is_en { format!("Proposals for review ({}) — Stage 1: Static check | Stage 2: AI review:",
                all_proposals.len()
            ) } else { format!("Vorschläge zur Prüfung ({}) — Stufe 1: Statik-Ampel | Stufe 2: KI-Review:",
                all_proposals.len()
            ) });
            egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                for p in all_proposals.iter().rev().take(6) {
                    let audit = sync::audit_proposal_static(p);
                    let (badge, color) = match audit.level {
                        RiskLevel::Low => ("🟢 Niedrig", Color32::from_rgb(80, 200, 120)),
                        RiskLevel::Medium => ("🟡 Mittel", Color32::from_rgb(235, 185, 70)),
                        RiskLevel::High => ("🔴 Hoch", Color32::from_rgb(235, 95, 95)),
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(badge).color(color).strong().size(11.5))
                            .on_hover_text(audit.findings.join("\n"));
                        ui.label(
                            RichText::new(format!(
                                "{} ({} PASS/{} FAIL)",
                                p.title, p.verified_pass, p.verified_fail
                            ))
                            .size(11.5),
                        );
                        if ui
                            .small_button("✦ KI-Review")
                            .on_hover_text(
                                t("Reviews diff text-only via AI for utility & safety (without executing code)", "Prüft Diff rein textuell durch die KI auf Nutzen & Sicherheit (ohne Code auszuführen)"),
                            )
                            .clicked()
                        {
                            review_prompt = Some(sync::build_ai_review_prompt(p, &audit));
                        }
                    });
                }
            });
        }

        ui.separator();
        ui.label(RichText::new(&st.feedback).size(11.5).color(theme.text_muted));
    });

    if let Some(md) = copy_bundle {
        ctx.copy_text(md);
    }
    if open_github {
        crate::controller::open_url_in_browser(m, "https://github.com/MrSyreal/CodeCraft/issues/new");
    }
    if reload_agents {
        crate::controller::reload_agents_config(m);
    }
    if let Some(prompt) = review_prompt {
        m.show_right_chat = true;
        crate::controller::send_agent_message(m, Some(prompt));
        m.status_message =
            t("Proposal sent for AI safety & quality review (no code executed).", "Vorschlag zur KI-Sicherheits- & Qualitätsprüfung übergeben (kein Code ausgeführt).")
                .into();
    }
    m.show_sync_hub = open;
}
