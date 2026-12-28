use crate::model::CodeCraftModel;
use std::path::PathBuf;

use crate::controller::*;


pub fn toggle_live_server(m: &mut CodeCraftModel, file_path: Option<&std::path::Path>) {
    if let Some((mut child, port)) = m.live_server.take() {
        let _ = child.kill();
        let _ = child.wait();
        m.status_message = format!("{} {}", m.strings.tr("Live Server stopped on port", "Live-Server gestoppt auf Port"), port);
        return;
    }

    let port: u16 = 8080;
    let doc_root = m
        .workspace_root
        .clone()
        .or_else(|| file_path.and_then(|p| p.parent().map(|d| d.to_path_buf())))
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let is_php = file_path
        .and_then(|p| p.extension())
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("php"))
        .unwrap_or(false);

    let spawn_res = if is_php {
        std::process::Command::new("php")
            .args(["-S", &format!("127.0.0.1:{}", port), "-t"])
            .arg(&doc_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
    } else {
        std::process::Command::new(crate::platform::python_executable())
            .args([
                "-m",
                "http.server",
                &port.to_string(),
                "--bind",
                "127.0.0.1",
                "--directory",
            ])
            .arg(&doc_root)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
    };

    match spawn_res {
        Ok(child) => {
            m.live_server = Some((child, port));
            let rel_url = file_path
                .and_then(|p| p.strip_prefix(&doc_root).ok())
                .map(|r| format!("http://127.0.0.1:{}/{}", port, r.to_string_lossy()))
                .unwrap_or_else(|| format!("http://127.0.0.1:{}/", port));
            m.status_message = format!("{} {}", m.strings.tr("Live Server started:", "Live-Server gestartet:"), rel_url);
            open_in_system_browser(std::path::Path::new(&rel_url));
        }
        Err(err) => {
            m.status_message = format!("{} {}", m.strings.tr("Live Server error:", "Live-Server Fehler:"), err);
        }
    }
}

