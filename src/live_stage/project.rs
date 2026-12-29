use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::detect::{StageKind, StagePlan};

pub fn find_upward(start: &Path, marker: &str) -> Option<PathBuf> {
    let mut cur = if start.is_file() { start.parent()? } else { start };
    for _ in 0..5 {
        if cur.join(marker).exists() {
            return Some(cur.to_path_buf());
        }
        cur = cur.parent()?;
    }
    None
}

fn has_extension_in_dir(dir: &Path, ext: &str) -> bool {
    std::fs::read_dir(dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.eq_ignore_ascii_case(ext))
        })
}

pub fn detect_docker_plan(start: &Path) -> Option<StagePlan> {
    for compose in ["compose.yaml", "compose.yml", "docker-compose.yml", "docker-compose.yaml"] {
        if let Some(root) = find_upward(start, compose) {
            return Some(StagePlan {
                kind: StageKind::Container,
                label: format!("Docker Compose ({compose})"),
                command: Some(("docker".into(), vec!["compose".into(), "up".into()])),
                work_dir: root,
                env: BTreeMap::new(),
                preview_url: Some("http://127.0.0.1:8080/".into()),
                is_html_file: false,
            });
        }
    }
    if let Some(root) = find_upward(start, "Dockerfile") {
        let cmd = "docker build -t cc_live_img . && docker run --rm --name cc_live_ctr -p 8080:8080 cc_live_img";
        return Some(StagePlan {
            kind: StageKind::Container,
            label: "Docker Image".into(),
            command: Some(("sh".into(), vec!["-c".into(), cmd.into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: Some("http://127.0.0.1:8080/".into()),
            is_html_file: false,
        });
    }
    None
}

pub fn detect_embedded_plan(start: &Path) -> Option<StagePlan> {
    if let Some(root) = find_upward(start, "platformio.ini") {
        return Some(StagePlan {
            kind: StageKind::EmbeddedIoT,
            label: "PlatformIO Upload & Monitor".into(),
            command: Some((
                "sh".into(),
                vec!["-c".into(), "pio run -t upload && pio device monitor".into()],
            )),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "Embed.toml") {
        return Some(StagePlan {
            kind: StageKind::EmbeddedIoT,
            label: "probe-rs Flash & RTT".into(),
            command: Some(("probe-rs".into(), vec!["run".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    let dir = if start.is_file() { start.parent().unwrap_or(start) } else { start };
    if has_extension_in_dir(dir, "ino") {
        let p_str = start.to_string_lossy().into_owned();
        return Some(StagePlan {
            kind: StageKind::EmbeddedIoT,
            label: "Arduino Sketch".into(),
            command: Some(("arduino-cli".into(), vec!["compile".into(), "--upload".into(), p_str])),
            work_dir: dir.to_path_buf(),
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    None
}

pub fn detect_wasm_plan(start: &Path) -> Option<StagePlan> {
    if let Some(root) = find_upward(start, "Trunk.toml") {
        return Some(StagePlan {
            kind: StageKind::WasmApp,
            label: "Trunk WASM Serve".into(),
            command: Some(("trunk".into(), vec!["serve".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: Some("http://127.0.0.1:8080/".into()),
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "Cargo.toml") {
        let cargo = std::fs::read_to_string(root.join("Cargo.toml")).unwrap_or_default();
        if cargo.contains("wasm-bindgen") || cargo.contains("leptos") || cargo.contains("yew") {
            return Some(StagePlan {
                kind: StageKind::WasmApp,
                label: "wasm-pack Build".into(),
                command: Some(("wasm-pack".into(), vec!["build".into(), "--target".into(), "web".into()])),
                work_dir: root,
                env: BTreeMap::new(),
                preview_url: Some("http://127.0.0.1:8080/".into()),
                is_html_file: false,
            });
        }
    }
    if start.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "c" | "cpp" | "cc")) {
        let dir = start.parent().unwrap_or(start);
        let p_str = start.to_string_lossy().into_owned();
        let cmd = format!("emcc \"{p_str}\" -o /tmp/cc_live_wasm.html");
        return Some(StagePlan {
            kind: StageKind::WasmApp,
            label: "Emscripten WASM".into(),
            command: Some(("sh".into(), vec!["-c".into(), cmd])),
            work_dir: dir.to_path_buf(),
            env: BTreeMap::new(),
            preview_url: Some("file:///tmp/cc_live_wasm.html".into()),
            is_html_file: false,
        });
    }
    None
}

pub fn detect_test_plan(start: &Path) -> StagePlan {
    let dir = if start.is_file() { start.parent().unwrap_or(start) } else { start };
    if let Some(root) = find_upward(start, "Cargo.toml") {
        return StagePlan {
            kind: StageKind::TestRunner,
            label: "cargo test".into(),
            command: Some(("cargo".into(), vec!["test".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        };
    }
    if let Some(root) = find_upward(start, "package.json") {
        return StagePlan {
            kind: StageKind::TestRunner,
            label: "npm test".into(),
            command: Some(("npm".into(), vec!["test".into(), "--".into(), "--watchAll=false".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        };
    }
    if let Some(root) = find_upward(start, "go.mod") {
        return StagePlan {
            kind: StageKind::TestRunner,
            label: "go test ./...".into(),
            command: Some(("go".into(), vec!["test".into(), "./...".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        };
    }
    if let Some(root) = find_upward(start, "CMakeLists.txt") {
        return StagePlan {
            kind: StageKind::TestRunner,
            label: "ctest".into(),
            command: Some(("ctest".into(), vec!["--test-dir".into(), "build".into(), "--output-on-failure".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        };
    }
    StagePlan {
        kind: StageKind::TestRunner,
        label: "pytest".into(),
        command: Some(("pytest".into(), vec!["-q".into()])),
        work_dir: dir.to_path_buf(),
        env: BTreeMap::new(),
        preview_url: None,
        is_html_file: false,
    }
}

pub fn detect_project_plan(start: &Path) -> Option<StagePlan> {
    if let Some(root) = find_upward(start, "project.godot") {
        return Some(StagePlan {
            kind: StageKind::NativeAppOrGame,
            label: "Godot Game Project".into(),
            command: Some(("godot".into(), vec!["--path".into(), root.to_string_lossy().into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "pubspec.yaml") {
        return Some(StagePlan {
            kind: StageKind::NativeAppOrGame,
            label: "Flutter App".into(),
            command: Some(("flutter".into(), vec!["run".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "CMakeLists.txt") {
        let cmd = "cmake -S . -B build && cmake --build build && find build -maxdepth 2 -type f -executable -perm -111 | head -n 1 | xargs -r sh -c '\"$1\"' _";
        return Some(StagePlan {
            kind: StageKind::NativeAppOrGame,
            label: "CMake C/C++ Project".into(),
            command: Some(("sh".into(), vec!["-c".into(), cmd.into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "pom.xml") {
        return Some(StagePlan {
            kind: StageKind::CliProgram,
            label: "Maven Java Project".into(),
            command: Some(("mvn".into(), vec!["-q".into(), "compile".into(), "exec:java".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "gradlew") {
        return Some(StagePlan {
            kind: StageKind::NativeAppOrGame,
            label: "Gradle Project".into(),
            command: Some(("sh".into(), vec!["-c".into(), "./gradlew run".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "build.gradle").or_else(|| find_upward(start, "build.gradle.kts")) {
        return Some(StagePlan {
            kind: StageKind::NativeAppOrGame,
            label: "Gradle Project".into(),
            command: Some(("gradle".into(), vec!["run".into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "package.json") {
        let pkg = std::fs::read_to_string(root.join("package.json")).unwrap_or_default();
        let script = if pkg.contains("\"dev\"") { "dev" } else { "start" };
        let url = if pkg.contains("vite") {
            "http://127.0.0.1:5173/"
        } else {
            "http://127.0.0.1:3000/"
        };
        return Some(StagePlan {
            kind: StageKind::WebServer,
            label: format!("Node / npm ({script})"),
            command: Some(("npm".into(), vec!["run".into(), script.into()])),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: Some(url.into()),
            is_html_file: false,
        });
    }
    if let Some(root) = find_upward(start, "Makefile") {
        let mk = std::fs::read_to_string(root.join("Makefile")).unwrap_or_default();
        let args = if mk.contains("\nrun:") || mk.starts_with("run:") {
            vec!["run".into()]
        } else {
            Vec::new()
        };
        return Some(StagePlan {
            kind: StageKind::CliProgram,
            label: "Make Project".into(),
            command: Some(("make".into(), args)),
            work_dir: root,
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    let dir = if start.is_file() { start.parent().unwrap_or(start) } else { start };
    if has_extension_in_dir(dir, "csproj") {
        return Some(StagePlan {
            kind: StageKind::CliProgram,
            label: ".NET / C# Project".into(),
            command: Some(("dotnet".into(), vec!["run".into()])),
            work_dir: dir.to_path_buf(),
            env: BTreeMap::new(),
            preview_url: None,
            is_html_file: false,
        });
    }
    None
}

pub fn missing_tool_hint(bin: &str) -> &'static str {
    match bin {
        "javac" | "java" => "Java JDK fehlt → sudo apt install default-jdk",
        "mvn" => "Maven fehlt → sudo apt install maven",
        "gradle" => "Gradle fehlt → sudo apt install gradle",
        "cmake" => "CMake fehlt → sudo apt install cmake build-essential",
        "make" => "Make fehlt → sudo apt install make build-essential",
        "gcc" | "g++" => "C/C++ Compiler fehlt → sudo apt install build-essential",
        "php" => "PHP fehlt → sudo apt install php-cli",
        "node" | "npm" => "Node.js fehlt → sudo apt install nodejs npm",
        "go" => "Go fehlt → sudo apt install golang-go",
        "python3" | "pytest" => "Python 3 / pytest fehlt → sudo apt install python3 python3-pytest",
        "godot" => "Godot fehlt → sudo apt install godot3 (oder godotengine.org)",
        "flutter" => "Flutter SDK fehlt → https://docs.flutter.dev/get-started/install/linux",
        "adb" => "Android ADB fehlt → sudo apt install adb",
        "scrcpy" => "scrcpy fehlt → sudo apt install scrcpy",
        "docker" => "Docker fehlt → sudo apt install docker.io docker-compose-v2",
        "trunk" => "Trunk fehlt → cargo install trunk",
        "wasm-pack" => "wasm-pack fehlt → cargo install wasm-pack",
        "emcc" => "Emscripten fehlt → https://emscripten.org/docs/getting_started/",
        "pio" => "PlatformIO fehlt → pip install platformio",
        "arduino-cli" => "arduino-cli fehlt → https://arduino.github.io/arduino-cli/",
        "probe-rs" => "probe-rs fehlt → cargo install probe-rs-tools",
        "ctest" => "CTest fehlt → sudo apt install cmake",
        "dotnet" => ".NET SDK fehlt → sudo apt install dotnet-sdk-8.0",
        "lua" => "Lua fehlt → sudo apt install lua5.4",
        "ruby" => "Ruby fehlt → sudo apt install ruby",
        _ => "Tool nicht im PATH gefunden — bitte SDK/Runtime installieren.",
    }
}
