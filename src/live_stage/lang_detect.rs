use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::detect::{StageKind, StagePlan, StageTarget};
use super::project::find_upward;

pub(super) struct LangDetectCtx<'a> {
    pub ext: &'a str,
    pub fname: &'a str,
    pub low: &'a str,
    pub path: Option<&'a Path>,
    pub workspace: Option<&'a Path>,
    pub work_dir: PathBuf,
    pub target: StageTarget,
    pub content: &'a str,
}

pub(super) fn detect_language_plan(ctx: LangDetectCtx<'_>) -> StagePlan {
    let LangDetectCtx {
        ext,
        fname,
        low,
        path,
        workspace,
        work_dir,
        target,
        content,
    } = ctx;
    let _ = content;
    let p_str = path.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    match ext {
        "php" => StagePlan {
            kind: StageKind::WebServer,
            label: format!("PHP Server ({fname})"),
            command: Some((
                "php".into(),
                vec!["-S".into(), "127.0.0.1:8080".into(), "-t".into(), work_dir.to_string_lossy().into()],
            )),
            work_dir,
            env: BTreeMap::new(),
            preview_url: Some(format!("http://127.0.0.1:8080/{fname}")),
            is_html_file: false,
        },
        "cgi" => StagePlan {
            kind: StageKind::WebServer,
            label: format!("CGI Server ({fname})"),
            command: Some((
                "python3".into(),
                vec!["-m".into(), "http.server".into(), "--cgi".into(), "8080".into()],
            )),
            work_dir,
            env: BTreeMap::new(),
            preview_url: Some(format!("http://127.0.0.1:8080/{fname}")),
            is_html_file: false,
        },
        "java" => {
            let is_gui = low.contains("javax.swing") || low.contains("javafx") || low.contains("java.awt");
            StagePlan {
                kind: if target != StageTarget::Cli && is_gui { StageKind::NativeAppOrGame } else { StageKind::CliProgram },
                label: format!("Java ({fname})"),
                command: Some(("java".into(), vec![p_str])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: None,
                is_html_file: false,
            }
        }
        "py" => {
            let is_web = low.contains("flask") || low.contains("fastapi") || low.contains("uvicorn") || low.contains("http.server");
            let is_gui = low.contains("pygame") || low.contains("tkinter") || low.contains("pyside") || low.contains("pyqt") || low.contains("arcade");
            let kind = if target == StageTarget::Cli {
                StageKind::CliProgram
            } else if target == StageTarget::Server || is_web {
                StageKind::WebServer
            } else if is_gui {
                StageKind::NativeAppOrGame
            } else {
                StageKind::CliProgram
            };
            StagePlan {
                kind,
                label: format!("Python ({fname})"),
                command: Some(("python3".into(), vec!["-u".into(), p_str])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: if kind == StageKind::WebServer { Some("http://127.0.0.1:5000/".into()) } else { None },
                is_html_file: false,
            }
        }
        "rs" => {
            let is_gui = low.contains("eframe") || low.contains("bevy") || low.contains("macroquad") || low.contains("sdl2") || low.contains("ggez");
            let is_web = low.contains("axum") || low.contains("actix") || low.contains("rocket") || low.contains("tiny_http");
            let kind = if target == StageTarget::Cli {
                StageKind::CliProgram
            } else if target == StageTarget::Server || is_web {
                StageKind::WebServer
            } else if is_gui {
                StageKind::NativeAppOrGame
            } else {
                StageKind::CliProgram
            };
            if let Some(cargo_dir) = path.and_then(|p| find_upward(p, "Cargo.toml")).or_else(|| workspace.and_then(|w| find_upward(w, "Cargo.toml"))) {
                StagePlan {
                    kind,
                    label: format!("Cargo Run ({fname})"),
                    command: Some(("cargo".into(), vec!["run".into()])),
                    work_dir: cargo_dir,
                    env: BTreeMap::new(),
                    preview_url: if kind == StageKind::WebServer { Some("http://127.0.0.1:8080/".into()) } else { None },
                    is_html_file: false,
                }
            } else {
                let cmd = format!("rustc \"{p_str}\" -o /tmp/cc_live_rs && /tmp/cc_live_rs");
                StagePlan {
                    kind,
                    label: format!("Rust ({fname})"),
                    command: Some(("sh".into(), vec!["-c".into(), cmd])),
                    work_dir,
                    env: BTreeMap::new(),
                    preview_url: None,
                    is_html_file: false,
                }
            }
        }
        "c" | "cpp" | "cc" | "cxx" => {
            let is_gui = low.contains("sdl") || low.contains("imgui") || low.contains("raylib") || low.contains("gtk") || low.contains("qapplication");
            let compiler = if ext == "c" { "gcc" } else { "g++" };
            let cmd = format!("{compiler} \"{p_str}\" -o /tmp/cc_live_native && /tmp/cc_live_native");
            StagePlan {
                kind: if target != StageTarget::Cli && is_gui { StageKind::NativeAppOrGame } else { StageKind::CliProgram },
                label: format!("C/C++ ({fname})"),
                command: Some(("sh".into(), vec!["-c".into(), cmd])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: None,
                is_html_file: false,
            }
        }
        "js" | "mjs" | "ts" => {
            let is_web = low.contains("express") || low.contains("createserver") || low.contains("listen(");
            let kind = if target != StageTarget::Cli && (target == StageTarget::Server || is_web) {
                StageKind::WebServer
            } else {
                StageKind::CliProgram
            };
            StagePlan {
                kind,
                label: format!("Node ({fname})"),
                command: Some(("node".into(), vec![p_str])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: if kind == StageKind::WebServer { Some("http://127.0.0.1:3000/".into()) } else { None },
                is_html_file: false,
            }
        }
        "go" => {
            let is_web = low.contains("listenandserve");
            let kind = if target != StageTarget::Cli && (target == StageTarget::Server || is_web) {
                StageKind::WebServer
            } else {
                StageKind::CliProgram
            };
            StagePlan {
                kind,
                label: format!("Go ({fname})"),
                command: Some(("go".into(), vec!["run".into(), p_str])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: if kind == StageKind::WebServer { Some("http://127.0.0.1:8080/".into()) } else { None },
                is_html_file: false,
            }
        }
        "sh" | "bash" => StagePlan {
            kind: StageKind::CliProgram,
            label: format!("Shell ({fname})"),
            command: Some(("bash".into(), vec![p_str])),
            work_dir,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        },
        "lua" | "rb" | "pl" => {
            let bin = match ext {
                "lua" => "lua",
                "rb" => "ruby",
                _ => "perl",
            };
            StagePlan {
                kind: StageKind::CliProgram,
                label: format!("{bin} ({fname})"),
                command: Some((bin.into(), vec![p_str])),
                work_dir,
                env: BTreeMap::new(),
                preview_url: None,
                is_html_file: false,
            }
        }
        _ => StagePlan {
            kind: StageKind::WebStatic,
            label: format!("Preview ({fname})"),
            command: None,
            work_dir,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: content.trim_start().starts_with('<'),
        },
    }
}
