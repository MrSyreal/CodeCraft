use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use super::{OptimizationProposal, build_local_manifest, sanitize_for_share};

struct LanServerHandle {
    stop_flag: Arc<AtomicBool>,
    bound_port: u16,
}

static LAN_SERVER: OnceLock<Mutex<Option<LanServerHandle>>> = OnceLock::new();
static PROPOSALS_STORE: OnceLock<Mutex<Vec<OptimizationProposal>>> = OnceLock::new();
static LAN_TOKEN: OnceLock<Mutex<String>> = OnceLock::new();

fn lan_token_slot() -> &'static Mutex<String> {
    LAN_TOKEN.get_or_init(|| Mutex::new(String::new()))
}

pub fn set_lan_token(token: &str) {
    if let Ok(mut g) = lan_token_slot().lock() {
        *g = token.trim().to_string();
    }
}

pub fn get_lan_token() -> String {
    lan_token_slot()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

fn server_slot() -> &'static Mutex<Option<LanServerHandle>> {
    LAN_SERVER.get_or_init(|| Mutex::new(None))
}

fn proposals_store() -> &'static Mutex<Vec<OptimizationProposal>> {
    PROPOSALS_STORE.get_or_init(|| Mutex::new(Vec::new()))
}


pub fn list_received_proposals() -> Vec<OptimizationProposal> {
    proposals_store()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default()
}

pub fn is_lan_server_running() -> Option<u16> {
    server_slot()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|h| h.bound_port))
}


fn write_http_json(stream: &mut TcpStream, status: &str, body: &str) {
    let resp = format!(
        "HTTP/1.1 {}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        status,
        body.len(),
        body
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn handle_lan_connection(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut buf = vec![0u8; 65536];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let path = parts.next().unwrap_or("");

    match (method, path) {
        ("GET", "/health") => {
            write_http_json(
                &mut stream,
                "200 OK",
                r#"{"status":"ok","app":"CodeCraft","version":"0.1.0"}"#,
            );
        }
        ("GET", "/manifest.json") => {
            let manifest = build_local_manifest();
            let json = serde_json::to_string_pretty(&manifest).unwrap_or_else(|_| "{}".into());
            write_http_json(&mut stream, "200 OK", &json);
        }
        ("POST", "/api/proposals") => {
            let expected_token = get_lan_token();
            if !expected_token.is_empty() {
                let header_block = req.split("\r\n\r\n").next().unwrap_or("");
                let provided = header_block
                    .lines()
                    .find_map(|line| {
                        let (k, v) = line.split_once(':')?;
                        if k.trim().eq_ignore_ascii_case("x-codecraft-token") {
                            Some(v.trim())
                        } else {
                            None
                        }
                    })
                    .unwrap_or("");
                if provided != expected_token {
                    write_http_json(
                        &mut stream,
                        "401 Unauthorized",
                        r#"{"accepted":false,"error":"Ungültiger oder fehlender X-CodeCraft-Token"}"#,
                    );
                    return;
                }
            }
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("").trim();
            if let Err(err) = sanitize_for_share(body) {
                let err_json = serde_json::json!({ "accepted": false, "error": err }).to_string();
                write_http_json(&mut stream, "400 Bad Request", &err_json);
                return;
            }
            match serde_json::from_str::<OptimizationProposal>(body) {
                Ok(prop) => {
                    let count = if let Ok(mut store) = proposals_store().lock() {
                        store.push(prop);
                        store.len()
                    } else {
                        0
                    };
                    let ok_json = serde_json::json!({ "accepted": true, "count": count }).to_string();
                    write_http_json(&mut stream, "200 OK", &ok_json);
                }
                Err(e) => {
                    let err_json = serde_json::json!({ "accepted": false, "error": e.to_string() }).to_string();
                    write_http_json(&mut stream, "400 Bad Request", &err_json);
                }
            }
        }
        _ => {
            write_http_json(&mut stream, "404 Not Found", r#"{"error":"not_found"}"#);
        }
    }
}

/// Startet den lokalen LAN-Sync-Server (Port 0 = OS wählt freien Port für Tests).
pub fn start_lan_server(port: u16) -> Result<u16, String> {
    if let Some(active_port) = is_lan_server_running() {
        return Ok(active_port);
    }
    let listener = TcpListener::bind(("0.0.0.0", port))
        .map_err(|e| format!("LAN-Server konnte Port {} nicht binden: {}", port, e))?;
    let bound_port = listener
        .local_addr()
        .map(|a| a.port())
        .unwrap_or(port);
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Non-blocking Modus fehlgeschlagen: {}", e))?;

    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_flag = Arc::clone(&stop_flag);

    std::thread::spawn(move || {
        while !thread_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, _)) => handle_lan_connection(stream),
                Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(_) => break,
            }
        }
    });

    if let Ok(mut slot) = server_slot().lock() {
        *slot = Some(LanServerHandle {
            stop_flag,
            bound_port,
        });
    }
    Ok(bound_port)
}

pub fn stop_lan_server() {
    if let Ok(mut slot) = server_slot().lock() {
        if let Some(handle) = slot.take() {
            handle.stop_flag.store(true, Ordering::Relaxed);
        }
    }
}

