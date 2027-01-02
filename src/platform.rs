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
        let tgt = target.as_ref();
        let mut last_err = None;
        for (bin, prefix) in [
            ("xdg-open", None),
            ("gio", Some("open")),
            ("sensible-browser", None),
        ] {
            let mut cmd = Command::new(bin);
            if let Some(arg0) = prefix {
                cmd.arg(arg0);
            }
            match cmd
                .arg(tgt)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
            {
                Ok(child) => return Ok(child),
                Err(e) => last_err = Some(e),
            }
        }
        Err(last_err.unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "No URL opener found")))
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

/// Plattformgerechtes Home-Verzeichnis (`USERPROFILE` auf Windows, `HOME` auf Unix).
pub fn home_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = std::env::var("USERPROFILE") {
            if !profile.trim().is_empty() {
                return PathBuf::from(profile);
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home);
            }
        }
        PathBuf::from(".")
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(home) = std::env::var("HOME") {
            if !home.trim().is_empty() {
                return PathBuf::from(home);
            }
        }
        PathBuf::from(".")
    }
}

/// Sucht eine ausführbare Datei ohne Subprozess im `PATH` (inkl. `PATHEXT` auf Windows
/// und üblicher Homebrew-/Cargo-Pfade auf macOS/Unix).
pub fn find_in_path(bin: &str) -> Option<PathBuf> {
    let trimmed = bin.trim();
    if trimmed.is_empty() {
        return None;
    }
    let direct = Path::new(trimmed);
    if direct.is_file() {
        return Some(direct.to_path_buf());
    }

    #[cfg_attr(target_os = "windows", allow(unused_mut))]
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();

    #[cfg(not(target_os = "windows"))]
    {
        let cargo_bin = home_dir().join(".cargo").join("bin");
        if !dirs.contains(&cargo_bin) {
            dirs.push(cargo_bin);
        }
        #[cfg(target_os = "macos")]
        for extra in ["/opt/homebrew/bin", "/usr/local/bin"] {
            let p = PathBuf::from(extra);
            if !dirs.contains(&p) {
                dirs.push(p);
            }
        }
    }

    #[cfg(target_os = "windows")]
    let exts: Vec<String> = if direct.extension().is_some() {
        vec![String::new()]
    } else {
        let mut v = vec![String::new()];
        let pathext = std::env::var("PATHEXT").unwrap_or_else(|_| ".EXE;.CMD;.BAT;.COM".into());
        for ext in pathext.split(';').filter(|s| !s.trim().is_empty()) {
            v.push(ext.trim().to_string());
        }
        v
    };

    for dir in dirs {
        #[cfg(target_os = "windows")]
        {
            for ext in &exts {
                let candidate = dir.join(format!("{}{}", trimmed, ext));
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let candidate = dir.join(trimmed);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Prüft plattformunabhängig, ob ein CLI-Tool im `PATH` verfügbar ist.
pub fn command_exists(bin: &str) -> bool {
    find_in_path(bin).is_some()
}

/// Ermittelt den verfügbaren Python-Interpreter (`python`/`py`/`python3`).
pub fn python_executable() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        for cand in ["python", "py", "python3"] {
            if command_exists(cand) {
                return cand;
            }
        }
        "python"
    }
    #[cfg(not(target_os = "windows"))]
    {
        for cand in ["python3", "python"] {
            if command_exists(cand) {
                return cand;
            }
        }
        "python3"
    }
}

/// Plattformgerechte UI-Sans-Schriftarten.
pub fn sans_font_candidates() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &[
            r"C:\Windows\Fonts\segoeui.ttf",
            r"C:\Windows\Fonts\arial.ttf",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "/System/Library/Fonts/SFNS.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/System/Library/Fonts/Helvetica.ttc",
        ]
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        &[
            "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
            "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    }
}

/// Plattformgerechte Monospace-Schriftarten für den Editor.
pub fn mono_font_candidates() -> &'static [&'static str] {
    #[cfg(target_os = "windows")]
    {
        &[
            r"C:\Windows\Fonts\consola.ttf",
            r"C:\Windows\Fonts\lucon.ttf",
            r"C:\Windows\Fonts\cour.ttf",
        ]
    }
    #[cfg(target_os = "macos")]
    {
        &[
            "/System/Library/Fonts/SFNSMono.ttf",
            "/System/Library/Fonts/Menlo.ttc",
            "/System/Library/Fonts/Monaco.ttf",
        ]
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        &[
            "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        ]
    }
}

#[cfg(test)]
#[path = "platform_tests.rs"]
mod tests;
