use std::backtrace::Backtrace;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn crash_log_path() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let dir = PathBuf::from(home).join(".config").join("codecraft");
        let _ = fs::create_dir_all(&dir);
        return dir.join("crash.log");
    }
    std::env::temp_dir().join("codecraft-crash.log")
}

pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "<unbekannt>".into());
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "Unbekannter Panic-Payload".into()
        };
        let bt = Backtrace::force_capture();
        let report = format!(
            "=== CodeCraft Crash Report ===\n\
             Version:  {}\n\
             OS/Arch:  {}/{}\n\
             Unix-TS:  {}\n\
             Ort:      {}\n\
             Meldung:  {}\n\
             Backtrace:\n{}\n\
             ==============================\n\n",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::OS,
            std::env::consts::ARCH,
            ts,
            location,
            msg,
            bt
        );

        let path = crash_log_path();
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = f.write_all(report.as_bytes());
        }
        eprintln!("\n[CodeCraft] Absturz protokolliert in: {}", path.display());
        default_hook(info);
    }));
}
