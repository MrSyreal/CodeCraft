use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use eframe::egui::{self, Color32, RichText};

const RELEASES_API_URL: &str = "https://api.github.com/repos/MrSyreal/CodeCraft/releases/latest";
const RELEASES_PAGE_URL: &str = "https://github.com/MrSyreal/CodeCraft/releases";

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub html_url: String,
    pub notes: String,
}

#[derive(Default)]
pub struct UpdateState {
    pub checking: bool,
    pub show_dialog: bool,
    pub latest: Option<ReleaseInfo>,
    pub last_error: Option<String>,
    rx: Option<Receiver<Result<ReleaseInfo, String>>>,
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let cleaned = raw.trim().trim_start_matches(['v', 'V']);
    let core = cleaned.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

pub fn start_update_check(state: &mut UpdateState) {
    if state.checking {
        return;
    }
    let (tx, rx) = channel();
    state.rx = Some(rx);
    state.checking = true;
    state.last_error = None;

    thread::spawn(move || {
        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(6))
            .build();
        let res = agent
            .get(RELEASES_API_URL)
            .set("User-Agent", "CodeCraft-IDE")
            .set("Accept", "application/vnd.github+json")
            .call()
            .map_err(|e| format!("Update-Check fehlgeschlagen: {}", e))
            .and_then(|resp| {
                let val: serde_json::Value = resp
                    .into_json()
                    .map_err(|e| format!("Ungültige Release-Antwort: {}", e))?;
                let tag = val["tag_name"]
                    .as_str()
                    .ok_or_else(|| "Kein tag_name im Release gefunden.".to_string())?;
                let html_url = val["html_url"]
                    .as_str()
                    .unwrap_or(RELEASES_PAGE_URL)
                    .to_string();
                let notes = val["body"]
                    .as_str()
                    .unwrap_or("")
                    .chars()
                    .take(600)
                    .collect::<String>();
                Ok(ReleaseInfo {
                    version: tag.to_string(),
                    html_url,
                    notes,
                })
            });
        let _ = tx.send(res);
    });
}

pub fn poll_and_render(ctx: &egui::Context, m: &mut crate::model::CodeCraftModel) {
    let mut incoming: Option<Result<ReleaseInfo, String>> = None;
    let mut disconnected = false;
    if let Some(rx) = &m.updater.rx {
        match rx.try_recv() {
            Ok(res) => incoming = Some(res),
            Err(TryRecvError::Empty) => ctx.request_repaint(),
            Err(TryRecvError::Disconnected) => disconnected = true,
        }
    }
    if let Some(res) = incoming {
        m.updater.checking = false;
        m.updater.rx = None;
        match res {
            Ok(info) => {
                let cur = current_version();
                if is_newer_version(cur, &info.version) {
                    m.status_message = format!(
                        "Update verfügbar: {} (aktuell v{})",
                        info.version, cur
                    );
                    m.updater.latest = Some(info);
                    m.updater.show_dialog = true;
                } else {
                    m.status_message = format!("CodeCraft v{} ist aktuell.", cur);
                    m.updater.latest = Some(info);
                }
            }
            Err(err) => {
                m.updater.last_error = Some(err.clone());
                m.status_message = err;
            }
        }
    } else if disconnected {
        m.updater.checking = false;
        m.updater.rx = None;
    }

    if !m.updater.show_dialog {
        return;
    }

    let mut open = true;
    let mut dismiss = false;
    let mut open_url: Option<String> = None;
    let latest_clone = m.updater.latest.clone();
    egui::Window::new(m.strings.tr("Update Available", "Update verfügbar"))
        .collapsible(false)
        .default_width(440.0)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 96.0])
        .open(&mut open)
        .show(ctx, |ui| {
            if let Some(info) = &latest_clone {
                ui.label(
                    RichText::new(format!(
                        "Neue Version {} verfügbar (installiert: v{})",
                        info.version,
                        current_version()
                    ))
                    .strong()
                    .color(Color32::from_rgb(130, 210, 145)),
                );
                if !info.notes.trim().is_empty() {
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                        ui.label(RichText::new(&info.notes).size(11.5));
                    });
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("⬇ Release-Seite öffnen").color(Color32::WHITE),
                            )
                            .fill(crate::ui::theme::current(ui.ctx()).accent),
                        )
                        .clicked()
                    {
                        open_url = Some(info.html_url.clone());
                    }
                    if ui.button("Später").clicked() {
                        dismiss = true;
                    }
                });
            }
        });

    if let Some(url) = open_url {
        crate::controller::open_url_in_browser(m, &url);
        m.updater.show_dialog = false;
    } else if !open || dismiss {
        m.updater.show_dialog = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_semver_variants() {
        assert_eq!(parse_semver("0.1.0"), Some((0, 1, 0)));
        assert_eq!(parse_semver("v1.2.10"), Some((1, 2, 10)));
        assert_eq!(parse_semver("V2.0.1-beta.1"), Some((2, 0, 1)));
        assert_eq!(parse_semver("invalid"), None);
    }

    #[test]
    fn compares_versions_correctly() {
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.2", "v0.1.10"));
        assert!(!is_newer_version("0.2.0", "v0.2.0"));
        assert!(!is_newer_version("0.3.0", "v0.2.9"));
    }

    #[test]
    fn current_version_is_valid_semver() {
        assert!(parse_semver(current_version()).is_some());
    }
}
