pub mod android;
pub mod config;
pub mod demo_game;
pub mod detect;
pub mod lang_detect;
pub mod project;

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

pub use android::{launch_scrcpy, list_adb_devices};
pub use config::ensure_sample_run_config;
pub use detect::{detect_stage, StageKind, StagePlan, StageTarget, HTML5_GAME_DEMO};
pub use project::missing_tool_hint;

const MAX_LOG_LINES: usize = 300;

pub struct LiveStageState {
    pub target: StageTarget,
    pub auto_reload: bool,
    pub running: bool,
    pub active_label: String,
    pub active_kind: Option<StageKind>,
    pub android_devices: Vec<String>,
    pub logs: Vec<String>,
    pub last_exit: Option<i32>,
    child: Option<Child>,
    log_rx: Option<Receiver<String>>,
}

impl Default for LiveStageState {
    fn default() -> Self {
        Self {
            target: StageTarget::Auto,
            auto_reload: true,
            running: false,
            active_label: String::new(),
            active_kind: None,
            android_devices: Vec::new(),
            logs: Vec::new(),
            last_exit: None,
            child: None,
            log_rx: None,
        }
    }
}

impl Drop for LiveStageState {
    fn drop(&mut self) {
        self.stop();
    }
}

impl LiveStageState {
    pub fn push_log(&mut self, line: impl Into<String>) {
        self.logs.push(line.into());
        if self.logs.len() > MAX_LOG_LINES {
            let excess = self.logs.len() - MAX_LOG_LINES;
            self.logs.drain(0..excess);
        }
    }

    pub fn refresh_android_devices(&mut self) {
        self.android_devices = list_adb_devices();
    }

    pub fn stop(&mut self) {
        if matches!(self.active_kind, Some(StageKind::Container)) {
            let _ = Command::new("docker")
                .args(["stop", "cc_live_ctr"])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .output();
        }
        if let Some(mut ch) = self.child.take() {
            let _ = ch.kill();
            let _ = ch.wait();
        }
        self.running = false;
        self.log_rx = None;
    }

    pub fn start_for_tab(
        &mut self,
        path: Option<&Path>,
        content: &str,
        workspace: Option<&Path>,
    ) -> StagePlan {
        self.stop();
        self.logs.clear();
        self.last_exit = None;

        if self.target == StageTarget::Android {
            self.refresh_android_devices();
        }

        let plan = detect_stage(path, content, workspace, self.target);
        self.active_label = plan.label.clone();
        self.active_kind = Some(plan.kind);
        self.push_log(format!("▶ {} {}", plan.kind.icon(), plan.label));

        if let Some((bin, args)) = &plan.command {
            let mut cmd = Command::new(bin);
            cmd.args(args)
                .current_dir(&plan.work_dir)
                .envs(&plan.env)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            match cmd.spawn() {
                Ok(mut ch) => {
                    let (tx, rx) = mpsc::channel();
                    if let Some(out) = ch.stdout.take() {
                        let tx_out = tx.clone();
                        std::thread::spawn(move || {
                            for line in BufReader::new(out).lines().map_while(Result::ok) {
                                if tx_out.send(line).is_err() {
                                    break;
                                }
                            }
                        });
                    }
                    if let Some(err) = ch.stderr.take() {
                        std::thread::spawn(move || {
                            for line in BufReader::new(err).lines().map_while(Result::ok) {
                                if tx.send(format!("[err] {line}")).is_err() {
                                    break;
                                }
                            }
                        });
                    }
                    self.child = Some(ch);
                    self.log_rx = Some(rx);
                    self.running = true;
                }
                Err(e) => {
                    self.push_log(format!("⚠ Startfehler ({bin}): {e}"));
                    self.push_log(format!("💡 {}", missing_tool_hint(bin)));
                    self.running = false;
                }
            }
        } else {
            self.running = true;
        }

        plan
    }

    pub fn poll(&mut self) {
        if let Some(rx) = &self.log_rx {
            let mut collected = Vec::new();
            while let Ok(line) = rx.try_recv() {
                collected.push(line);
            }
            for line in collected {
                self.push_log(line);
            }
        }
        if let Some(ch) = &mut self.child {
            if let Ok(Some(status)) = ch.try_wait() {
                self.last_exit = status.code();
                self.child = None;
                self.running = false;
                self.push_log(format!("■ Exit: {:?}", self.last_exit));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_web_game_php_java_python_and_cpp() {
        let html = detect_stage(Some(Path::new("/tmp/game.html")), "<canvas></canvas>", None, StageTarget::Auto);
        assert_eq!(html.kind, StageKind::WebStatic);
        assert!(html.is_html_file);

        let php = detect_stage(Some(Path::new("/tmp/index.php")), "<?php echo 1; ?>", None, StageTarget::Auto);
        assert_eq!(php.kind, StageKind::WebServer);

        let java_ui = detect_stage(Some(Path::new("/tmp/App.java")), "import javax.swing.*;", None, StageTarget::Auto);
        assert_eq!(java_ui.kind, StageKind::NativeAppOrGame);

        let py_game = detect_stage(Some(Path::new("/tmp/pong.py")), "import pygame", None, StageTarget::Auto);
        assert_eq!(py_game.kind, StageKind::NativeAppOrGame);

        let cpp_game = detect_stage(Some(Path::new("/tmp/main.cpp")), "#include <SDL2/SDL.h>", None, StageTarget::Auto);
        assert_eq!(cpp_game.kind, StageKind::NativeAppOrGame);
    }

    #[test]
    fn detects_run_json_cmake_and_android_target() {
        let tmp = std::env::temp_dir().join("cc_live_stage_test_ws");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("CMakeLists.txt"), "cmake_minimum_required(VERSION 3.16)").unwrap();

        let cmake = detect_stage(None, "", Some(&tmp), StageTarget::Auto);
        assert_eq!(cmake.label, "CMake C/C++ Project");

        let cfg_path = ensure_sample_run_config(&tmp).unwrap();
        assert!(cfg_path.exists());
        let custom = detect_stage(None, "", Some(&tmp), StageTarget::Auto);
        assert_eq!(custom.label, "Custom Project Run");

        let android = detect_stage(None, "", Some(&tmp), StageTarget::Android);
        assert_eq!(android.kind, StageKind::AndroidDevice);

        assert!(missing_tool_hint("javac").contains("default-jdk"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn detects_docker_tests_wasm_cli_and_embedded_targets() {
        let tmp = std::env::temp_dir().join("cc_live_stage_all_targets");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("compose.yaml"), "services: {}").unwrap();
        std::fs::write(tmp.join("platformio.ini"), "[env:esp32]").unwrap();
        std::fs::write(tmp.join("Trunk.toml"), "[build]").unwrap();

        assert_eq!(detect_stage(None, "", Some(&tmp), StageTarget::Docker).kind, StageKind::Container);
        assert_eq!(detect_stage(None, "", Some(&tmp), StageTarget::Tests).kind, StageKind::TestRunner);
        assert_eq!(detect_stage(None, "", Some(&tmp), StageTarget::Wasm).kind, StageKind::WasmApp);
        assert_eq!(detect_stage(None, "", Some(&tmp), StageTarget::EmbeddedIoT).kind, StageKind::EmbeddedIoT);
        let cli = detect_stage(Some(&tmp.join("app.py")), "import pygame", Some(&tmp), StageTarget::Cli);
        assert_eq!(cli.kind, StageKind::CliProgram);
        let srv = detect_stage(Some(&tmp.join("app.py")), "print(1)", Some(&tmp), StageTarget::Server);
        assert_eq!(srv.kind, StageKind::WebServer);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
