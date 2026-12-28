use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

/// Plattformgerechtes CodeCraft-Konfigurationsverzeichnis:
/// - Windows: %APPDATA%\codecraft (Fallback: %USERPROFILE%\.config\codecraft)
/// - macOS:   $XDG_CONFIG_HOME/codecraft oder ~/Library/Application Support/codecraft
/// - Linux:   $XDG_CONFIG_HOME/codecraft oder ~/.config/codecraft
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.trim().is_empty() {
                return PathBuf::from(appdata).join("codecraft");
            }
        }
        if let Ok(profile) = std::env::var("USERPROFILE") {
            if !profile.trim().is_empty() {
                return PathBuf::from(profile).join(".config").join("codecraft");
            }
        }
        PathBuf::from(".").join("codecraft")
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("codecraft");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("codecraft");
            }
        }
        PathBuf::from(".").join("codecraft")
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("codecraft");
            }
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".config").join("codecraft")
    }
}

/// Öffnet eine URL oder Datei mit dem System-Standardprogramm.
pub fn open_external<S: AsRef<OsStr>>(target: S) -> std::io::Result<Child> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(target)
            .spawn()
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(target).spawn()
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(target).spawn()
    }
}

/// Öffnet einen Ordner im System-Dateimanager.
pub fn reveal_in_file_manager(path: &Path) -> std::io::Result<Child> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer").arg(path).spawn()
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open").arg(path).spawn()
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        Command::new("xdg-open").arg(path).spawn()
    }
}

/// Erzeugt ein plattformgerechtes Shell-Kommando (`cmd /C` unter Windows, `sh -c` unter Unix).
pub fn shell_command(cmd: &str) -> Command {
    #[cfg(target_os = "windows")]
    {
        let mut c = Command::new("cmd");
        c.args(["/C", cmd]);
        c
    }
    #[cfg(not(target_os = "windows"))]
    {
        let mut c = Command::new("sh");
        c.args(["-c", cmd]);
        c
    }
}

/// Erzeugt ein Login-Shell-Kommando (für Installer/Tool-Checks mit vollständigem PATH).
pub fn login_shell_command(cmd: &str) -> Command {
    #[cfg(target_os = "windows")]
    {
        shell_command(cmd)
    }
    #[cfg(not(target_os = "windows"))]
    {
        if Path::new("/bin/bash").exists() || Path::new("/usr/bin/bash").exists() {
            let mut c = Command::new("bash");
            c.args(["-lc", cmd]);
            c
        } else {
            shell_command(cmd)
        }
    }
}

/// Standard-Shell-Profilname für das aktuelle Betriebssystem.
pub fn default_shell_profile() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "powershell"
    }
    #[cfg(target_os = "macos")]
    {
        "zsh"
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        "bash"
    }
}

/// Verfügbare Terminal-Profile (Label, Executable) für das aktuelle Betriebssystem.
pub fn shell_profiles() -> &'static [(&'static str, &'static str)] {
    #[cfg(target_os = "windows")]
    {
        &[
            ("powershell", "powershell.exe"),
            ("cmd", "cmd.exe"),
            ("pwsh", "pwsh.exe"),
            ("python", "python"),
            ("JavaScript-Debugterminal", "node"),
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            ("zsh", "/bin/zsh"),
            ("bash", "/bin/bash"),
            ("sh", "/bin/sh"),
            ("python3", "python3"),
            ("JavaScript-Debugterminal", "node"),
        ]
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        &[
            ("bash", "/bin/bash"),
            ("zsh", "/bin/zsh"),
            ("sh", "/bin/sh"),
            ("python3", "python3"),
            ("JavaScript-Debugterminal", "node"),
        ]
    }
}

/// Terminal-Profile für das Split-Menü.
pub fn split_shell_profiles() -> &'static [(&'static str, &'static str)] {
    let all = shell_profiles();
    &all[..all.len().saturating_sub(1)]
}

/// Profilnamen für die Einstellungs-Auswahl.
pub fn default_shell_profile_names() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &["powershell", "cmd", "pwsh", "python"]
    }
    #[cfg(target_os = "macos")]
    {
        &["zsh", "bash", "sh", "python3"]
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        &["bash", "zsh", "sh", "python3"]
    }
}

#[cfg(test)]
mod tests {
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
}
