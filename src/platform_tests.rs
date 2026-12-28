use super::*;

#[test]
fn config_dir_ends_with_codecraft() {
    assert_eq!(
        config_dir().file_name().and_then(|s| s.to_str()),
        Some("codecraft")
    );
}

#[test]
fn default_shell_profile_is_in_available_profiles() {
    let def = default_shell_profile();
    assert!(default_shell_profile_names().contains(&def));
    assert!(shell_profiles().iter().any(|(label, _)| *label == def));
}

#[test]
fn home_dir_is_non_empty() {
    assert!(!home_dir().as_os_str().is_empty());
}

#[test]
fn shell_command_executes_echo() {
    let out = shell_command("echo codecraft_ok")
        .output()
        .expect("shell_command sollte ausführbar sein");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("codecraft_ok"), "unerwartete Ausgabe: {stdout}");
}

#[test]
fn command_exists_distinguishes_real_and_missing_binaries() {
    assert!(!command_exists("nonexistent_codecraft_binary_xyz_999"));
    #[cfg(target_os = "windows")]
    assert!(command_exists("cmd"));
    #[cfg(not(target_os = "windows"))]
    assert!(command_exists("sh"));
}
