use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::android::android_run_command;
use super::config::load_run_config;
use super::project::{
    detect_docker_plan, detect_embedded_plan, detect_project_plan, detect_test_plan,
    detect_wasm_plan,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StageTarget {
    #[default]
    Auto,
    DesktopNative,
    BrowserApp,
    Android,
    Server,
    Docker,
    Tests,
    Wasm,
    Cli,
    EmbeddedIoT,
}

impl StageTarget {
    pub const ALL: [StageTarget; 10] = [
        StageTarget::Auto,
        StageTarget::DesktopNative,
        StageTarget::BrowserApp,
        StageTarget::Android,
        StageTarget::Server,
        StageTarget::Docker,
        StageTarget::Tests,
        StageTarget::Wasm,
        StageTarget::Cli,
        StageTarget::EmbeddedIoT,
    ];

    pub fn locale_key(self) -> &'static str {
        match self {
            StageTarget::Auto => "live_stage.target.auto",
            StageTarget::DesktopNative => "live_stage.target.desktop",
            StageTarget::BrowserApp => "live_stage.target.browser",
            StageTarget::Android => "live_stage.target.android",
            StageTarget::Server => "live_stage.target.server",
            StageTarget::Docker => "live_stage.target.docker",
            StageTarget::Tests => "live_stage.target.tests",
            StageTarget::Wasm => "live_stage.target.wasm",
            StageTarget::Cli => "live_stage.target.cli",
            StageTarget::EmbeddedIoT => "live_stage.target.iot",
        }
    }

}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StageKind {
    WebStatic,
    WebServer,
    NativeAppOrGame,
    CliProgram,
    AndroidDevice,
    Container,
    TestRunner,
    WasmApp,
    EmbeddedIoT,
}

impl StageKind {
    pub fn icon(self) -> &'static str {
        match self {
            StageKind::WebStatic => "🌐",
            StageKind::WebServer => "🖧",
            StageKind::NativeAppOrGame => "🎮",
            StageKind::CliProgram => "⚙",
            StageKind::AndroidDevice => "📱",
            StageKind::Container => "🐳",
            StageKind::TestRunner => "🧪",
            StageKind::WasmApp => "🕸",
            StageKind::EmbeddedIoT => "🔌",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StagePlan {
    pub kind: StageKind,
    pub label: String,
    pub command: Option<(String, Vec<String>)>,
    pub work_dir: PathBuf,
    pub env: BTreeMap<String, String>,
    pub preview_url: Option<String>,
    pub is_html_file: bool,
}

pub fn detect_stage(
    path: Option<&Path>,
    content: &str,
    workspace: Option<&Path>,
    target: StageTarget,
) -> StagePlan {
    let work_dir = path
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .or_else(|| workspace.map(Path::to_path_buf))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let start_dir = path.unwrap_or(&work_dir);

    match target {
        StageTarget::Android => {
            let root = workspace.map(Path::to_path_buf).unwrap_or(work_dir);
            let (label, bin, args) = android_run_command(&root);
            return StagePlan {
                kind: StageKind::AndroidDevice,
                label,
                command: Some((bin, args)),
                work_dir: root,
                env: BTreeMap::new(),
                preview_url: None,
                is_html_file: false,
            };
        }
        StageTarget::Docker => {
            if let Some(plan) = detect_docker_plan(start_dir).or_else(|| workspace.and_then(detect_docker_plan)) {
                return plan;
            }
            return StagePlan {
                kind: StageKind::Container,
                label: "Docker Compose".into(),
                command: Some(("docker".into(), vec!["compose".into(), "up".into()])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: Some("http://127.0.0.1:8080/".into()),
                is_html_file: false,
            };
        }
        StageTarget::Tests => return detect_test_plan(start_dir),
        StageTarget::Wasm => {
            if let Some(plan) = detect_wasm_plan(start_dir).or_else(|| workspace.and_then(detect_wasm_plan)) {
                return plan;
            }
        }
        StageTarget::EmbeddedIoT => {
            if let Some(plan) = detect_embedded_plan(start_dir).or_else(|| workspace.and_then(detect_embedded_plan)) {
                return plan;
            }
        }
        _ => {}
    }

    if target == StageTarget::Auto {
        if let Some(ws) = workspace {
            if let Some(cfg) = load_run_config(ws) {
                let cwd = cfg
                    .cwd
                    .as_deref()
                    .map(|c| ws.join(c))
                    .unwrap_or_else(|| ws.to_path_buf());
                let kind = match cfg.kind.as_deref().unwrap_or("") {
                    "web" => StageKind::WebServer,
                    "android" => StageKind::AndroidDevice,
                    "docker" => StageKind::Container,
                    "wasm" => StageKind::WasmApp,
                    "iot" => StageKind::EmbeddedIoT,
                    "cli" => StageKind::CliProgram,
                    _ => StageKind::NativeAppOrGame,
                };
                let label = if cfg.name.trim().is_empty() {
                    format!("run.json ({})", cfg.command)
                } else {
                    cfg.name
                };
                return StagePlan {
                    kind,
                    label,
                    command: Some((cfg.command, cfg.args)),
                    work_dir: cwd,
                    env: cfg.env,
                    preview_url: cfg.preview_url,
                    is_html_file: false,
                };
            }
        }
    }

    let ext = path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let fname = path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("buffer");
    let low = content.to_ascii_lowercase();

    if matches!(ext.as_str(), "html" | "htm" | "svg") && target != StageTarget::Server {
        return StagePlan {
            kind: StageKind::WebStatic,
            label: format!("Web / HTML5 ({fname})"),
            command: None,
            work_dir,
            env: BTreeMap::new(),
            preview_url: path.map(|p| format!("file://{}", p.display())),
            is_html_file: true,
        };
    }

    if matches!(target, StageTarget::Auto | StageTarget::DesktopNative | StageTarget::Server) {
        if let Some(proj) = detect_project_plan(start_dir).or_else(|| workspace.and_then(detect_project_plan)) {
            if !matches!(ext.as_str(), "php" | "cgi" | "py" | "sh" | "bash") {
                return proj;
            }
        }
    }

    super::lang_detect::detect_language_plan(super::lang_detect::LangDetectCtx {
        ext: ext.as_str(),
        fname,
        low: &low,
        path,
        workspace,
        work_dir,
        target,
        content,
    })
}

pub use super::demo_game::HTML5_GAME_DEMO;
