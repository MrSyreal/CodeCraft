use crate::controller;
use crate::model::CodeCraftModel;

#[derive(Clone)]
pub(super) struct InstalledOllamaModel {
    pub(super) name: String,
    pub(super) size_label: String,
    pub(super) meta_label: String,
}

pub(super) fn fetch_installed_ollama_models(base_url: &str) -> Vec<InstalledOllamaModel> {
    let base = base_url.trim_end_matches('/');
    let url = format!("{}/api/tags", base);
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_millis(800))
        .timeout_read(std::time::Duration::from_secs(3))
        .build();

    if let Ok(resp) = agent.get(&url).call() {
        if let Ok(val) = resp.into_json::<serde_json::Value>() {
            if let Some(arr) = val["models"].as_array() {
                let mut out: Vec<InstalledOllamaModel> = arr
                    .iter()
                    .filter_map(|item| {
                        let name = item["name"].as_str()?.trim().to_string();
                        if name.is_empty() {
                            return None;
                        }
                        let bytes = item["size"].as_u64().unwrap_or(0);
                        let size_label = if bytes >= 1_000_000_000 {
                            format!("{:.1} GB", bytes as f64 / 1_000_000_000.0)
                        } else if bytes >= 1_000_000 {
                            format!("{:.0} MB", bytes as f64 / 1_000_000.0)
                        } else {
                            String::new()
                        };
                        let family = item["details"]["family"].as_str().unwrap_or("");
                        let quant = item["details"]["quantization_level"].as_str().unwrap_or("");
                        let meta_label = match (family.is_empty(), quant.is_empty()) {
                            (false, false) => format!("{} · {}", family, quant),
                            (false, true) => family.to_string(),
                            (true, false) => quant.to_string(),
                            (true, true) => String::new(),
                        };
                        Some(InstalledOllamaModel { name, size_label, meta_label })
                    })
                    .collect();
                out.sort_by(|a, b| a.name.cmp(&b.name));
                return out;
            }
        }
    }

    // CLI-Fallback: `ollama list`
    if let Ok(out) = std::process::Command::new("ollama").arg("list").output() {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            let mut list = Vec::new();
            for (i, line) in txt.lines().enumerate() {
                if i == 0 && line.to_ascii_lowercase().starts_with("name") {
                    continue;
                }
                let cols: Vec<&str> = line.split_whitespace().collect();
                if let Some(name) = cols.first() {
                    let size_label = if cols.len() >= 4 {
                        format!("{} {}", cols[2], cols[3])
                    } else {
                        String::new()
                    };
                    list.push(InstalledOllamaModel {
                        name: (*name).to_string(),
                        size_label,
                        meta_label: String::new(),
                    });
                }
            }
            list.sort_by(|a, b| a.name.cmp(&b.name));
            return list;
        }
    }

    Vec::new()
}


pub(super) fn localize_catalog_hint(de: &'static str, is_en: bool) -> &'static str {
    if !is_en {
        return de;
    }
    match de {
        "Standard-Daemon auf http://127.0.0.1:11434" => "Default daemon at http://127.0.0.1:11434",
        "Lokaler GGUF-Server (OpenAI-kompatibel)" => "Local GGUF server (OpenAI-compatible)",
        "High-Throughput-Server für GPU-Setups" => "High-throughput server for GPU setups",
        "Desktop-App & CLI für lokale GGUF-Modelle" => "Desktop app & CLI for local GGUF models",
        "Ultra-schnell / Autocomplete" => "Ultra-fast / autocomplete",
        "Schneller Coding-Agent" => "Fast coding agent",
        "Starker Rust/Code-Agent" => "Strong Rust/code agent",
        "Sehr starkes Code-Modell" => "Very strong coding model",
        "Großes Agenten-Code-Modell" => "Large agentic coding model",
        "Repo- & Patch-Spezialist" => "Repo & patch specialist",
        "Fill-in-Middle & Code" => "Fill-in-the-middle & code",
        "MoE-Coding & Diffs" => "MoE coding & diffs",
        "Code-Vervollständigung" => "Code completion",
        "Kompaktes Reasoning" => "Compact reasoning",
        "Schrittweises Reasoning" => "Step-by-step reasoning",
        "Tiefes Reasoning" => "Deep reasoning",
        "Reasoning-Fokus" => "Reasoning focus",
        "Kompaktes Open-Reasoning" => "Compact open reasoning",
        "Logik & Analyse" => "Logic & analysis",
        "Ausgewogenes Allround-Modell" => "Balanced all-round model",
        "Moderner Allrounder" => "Modern all-rounder",
        "Starker Allrounder + Vision" => "Strong all-rounder + vision",
        "Solider Standard-Chat" => "Solid default chat",
        "Schwergewicht (viel VRAM)" => "Heavyweight (high VRAM)",
        "Multimodal / Screenshots" => "Multimodal / screenshots",
        "EU-Allrounder & Tools" => "EU all-rounder & tools",
        "Starkes Deutsch & Instruktionen" => "Strong German & instructions",
        "Sehr leicht für CPU/Laptop" => "Very lightweight for CPU/laptop",
        "Schneller Kurzkontext" => "Fast short-context model",
        "Embeddings / RAG" => "Embeddings / RAG",
        "Präzise Embeddings" => "Accurate embeddings",
        other => other,
    }
}

pub(super) fn is_binary_installed_cached(ctx: &egui::Context, bin: &str) -> bool {
    let id = egui::Id::new(("cc_bin_installed", bin));
    if let Some(cached) = ctx.data(|d| d.get_temp::<bool>(id)) {
        return cached;
    }
    let found = std::process::Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(id, found));
    found
}

pub(super) struct InstallRx(pub(super) std::sync::Mutex<std::sync::mpsc::Receiver<String>>);

pub(super) fn spawn_tracked_install_job(
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
    label: &str,
    cmd: &str,
) {
    let job_log_id = egui::Id::new("cc_install_job_log");
    let job_pid_id = egui::Id::new("cc_install_job_pid");
    let job_rx_id = egui::Id::new("cc_install_job_rx");

    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let cmd_owned = cmd.to_string();
    let label_owned = label.to_string();

    match std::process::Command::new("bash")
        .arg("-lc")
        .arg(&cmd_owned)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
    {
        Ok(mut child) => {
            let pid = child.id();
            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            std::thread::spawn(move || {
                use std::io::{BufRead, BufReader};
                if let Some(out) = stdout {
                    for line in BufReader::new(out).lines().map_while(Result::ok) {
                        let _ = tx.send(line);
                    }
                }
                if let Some(err) = stderr {
                    for line in BufReader::new(err).lines().map_while(Result::ok) {
                        let _ = tx.send(format!("[err] {line}"));
                    }
                }
                let status = child.wait();
                let _ = tx.send(format!("[fertig: {:?}]", status.map(|st| st.code())));
            });
            ctx.data_mut(|d| {
                d.insert_temp(job_pid_id, pid);
                d.insert_temp(job_rx_id, std::sync::Arc::new(InstallRx(std::sync::Mutex::new(rx))));
                d.insert_temp(job_log_id, format!("$ {cmd_owned}
"));
            });
            m.api_test_status = format!("Installation gestartet ({label_owned}, PID {pid}).");
        }
        Err(e) => {
            controller::start_terminal_command_async(m, cmd);
            m.api_test_status = format!("Fallback-Terminal gestartet ({e}).");
        }
    }
}

