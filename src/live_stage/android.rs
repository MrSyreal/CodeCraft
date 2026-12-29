use std::path::Path;
use std::process::{Child, Command, Stdio};

pub fn list_adb_devices() -> Vec<String> {
    let Ok(out) = Command::new("adb")
        .arg("devices")
        .stdin(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    stdout
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();
            let serial = parts.next()?;
            let state = parts.next()?;
            if state == "device" {
                Some(serial.to_string())
            } else {
                None
            }
        })
        .collect()
}

pub fn android_run_command(root: &Path) -> (String, String, Vec<String>) {
    if root.join("pubspec.yaml").exists() {
        return (
            "Flutter Android Run".into(),
            "flutter".into(),
            vec!["run".into()],
        );
    }
    if root.join("gradlew").exists() {
        return (
            "Android Gradle (installDebug)".into(),
            "sh".into(),
            vec![
                "-c".into(),
                "./gradlew installDebug && adb logcat -v time *:E".into(),
            ],
        );
    }
    if root.join("build.gradle").exists() || root.join("build.gradle.kts").exists() {
        return (
            "Gradle Android (installDebug)".into(),
            "sh".into(),
            vec![
                "-c".into(),
                "gradle installDebug && adb logcat -v time *:E".into(),
            ],
        );
    }
    (
        "Android ADB Logcat".into(),
        "adb".into(),
        vec!["logcat".into(), "-v".into(), "time".into(), "*:W".into()],
    )
}

pub fn launch_scrcpy() -> std::io::Result<Child> {
    Command::new("scrcpy")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}
