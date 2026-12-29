use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Instant;

pub mod runners;
pub mod structural;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimMode {
    Auto,
    SandboxOnly,
    AiTraceOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimStage {
    Sandbox,
    Structural,
    AiTrace,
}

#[derive(Clone, Debug)]
pub struct SimResult {
    pub stage: SimStage,
    pub language: String,
    pub runner_label: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub install_hint: Option<String>,
    pub ai_prompt: Option<String>,
}

pub struct SimulatorState {
    pub mode: SimMode,
    pub stdin_input: String,
    pub timeout_secs: u64,
    pub running: bool,
    pub last_result: Option<SimResult>,
    rx: Option<Receiver<SimResult>>,
}

impl Default for SimulatorState {
    fn default() -> Self {
        Self {
            mode: SimMode::Auto,
            stdin_input: String::new(),
            timeout_secs: 5,
            running: false,
            last_result: None,
            rx: None,
        }
    }
}

pub fn detect_language(path: Option<&Path>, code: &str) -> String {
    if let Some(ext) = path.and_then(|p| p.extension()).and_then(|e| e.to_str()) {
        let lower = ext.to_ascii_lowercase();
        return match lower.as_str() {
            "rs" => "rust",
            "py" => "python",
            "js" | "mjs" | "cjs" => "javascript",
            "ts" | "tsx" => "typescript",
            "c" | "h" => "c",
            "cpp" | "cc" | "cxx" | "hpp" => "cpp",
            "go" => "go",
            "java" => "java",
            "sh" | "bash" => "bash",
            "php" => "php",
            "rb" => "ruby",
            "lua" => "lua",
            "pl" => "perl",
            "zig" => "zig",
            "sql" => "sql",
            "ps1" => "powershell",
            "json" => "json",
            "jsonc" => "jsonc",
            "html" | "htm" => "html",
            "svg" => "svg",
            "xml" => "xml",
            "css" => "css",
            "scss" => "scss",
            "yml" | "yaml" => "yaml",
            "toml" => "toml",
            "md" | "markdown" => "markdown",
            other => return other.to_string(),
        }
        .to_string();
    }
    let trimmed = code.trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        "json".into()
    } else if trimmed.starts_with("<!DOCTYPE") || trimmed.starts_with("<html") {
        "html".into()
    } else if trimmed.contains("fn main()") {
        "rust".into()
    } else if trimmed.starts_with("#!/") && trimmed.contains("python") {
        "python".into()
    } else {
        "plaintext".into()
    }
}

pub fn build_ai_trace_prompt(lang: &str, code: &str, stdin_data: &str) -> String {
    let stdin_part = if stdin_data.trim().is_empty() {
        "(leer)".to_string()
    } else {
        stdin_data.to_string()
    };
    format!(
        "Simuliere die Ausführung dieses {}-Codes Schritt für Schritt (Dry-Run ohne echte Ausführung).\n\
         Gib aus:\n\
         1. Erwartete Ausgabe (stdout)\n\
         2. Kurzer Variablen-/Ablauf-Trace\n\
         3. Mögliche Fehler oder Edge-Cases\n\n\
         Stdin:\n{}\n\n\
         Code:\n```{}\n{}\n```",
        lang, stdin_part, lang, code
    )
}

pub fn run_ai_trace_direct(
    lang: &str,
    prompt: &str,
    profile: &crate::llm::LlmProviderProfile,
    install_hint: Option<String>,
) -> SimResult {
    let t0 = Instant::now();
    let messages = vec![
        crate::llm::ChatMessage {
            role: "system".to_string(),
            content: "You are a precise code execution simulator. Perform an exact step-by-step dry-run in the same language as the prompt. Structure the reply as: 1) Expected stdout, 2) Short variable/flow trace, 3) Possible errors or edge cases.".to_string(),
        },
        crate::llm::ChatMessage {
            role: "user".to_string(),
            content: prompt.to_string(),
        },
    ];
    let runner_label = format!("KI-Trace ({} · {})", profile.kind_badge(), profile.model);
    match crate::llm::send_chat_request(profile, &messages) {
        Ok(reply) => SimResult {
            stage: SimStage::AiTrace,
            language: lang.to_string(),
            runner_label,
            exit_code: Some(0),
            duration_ms: t0.elapsed().as_millis() as u64,
            stdout: reply,
            stderr: String::new(),
            install_hint,
            ai_prompt: Some(prompt.to_string()),
        },
        Err(err) => SimResult {
            stage: SimStage::AiTrace,
            language: lang.to_string(),
            runner_label,
            exit_code: Some(1),
            duration_ms: t0.elapsed().as_millis() as u64,
            stdout: String::new(),
            stderr: format!("KI-Trace fehlgeschlagen: {}", err),
            install_hint,
            ai_prompt: Some(prompt.to_string()),
        },
    }
}

pub fn execute_simulation(mode: SimMode, lang: &str, code: &str, stdin_data: &str, timeout_secs: u64) -> SimResult {
    if mode == SimMode::AiTraceOnly {
        return SimResult {
            stage: SimStage::AiTrace,
            language: lang.to_string(),
            runner_label: "KI-Trace / Dry-Run".into(),
            exit_code: Some(0),
            duration_ms: 0,
            stdout: format!(
                "KI-Trace-Vorlage für '{}' bereit (Stufe 3).\nWähle ein bereites LLM-Profil für die Direkt-Simulation oder klicke auf „In KI-Chat simulieren“.",
                lang
            ),
            stderr: String::new(),
            install_hint: runners::lookup_toolchain(lang).map(|s| s.install_hint.to_string()),
            ai_prompt: Some(build_ai_trace_prompt(lang, code, stdin_data)),
        };
    }

    if structural::is_structural_lang(lang) {
        return structural::run_structural(lang, code);
    }

    if let Some(spec) = runners::lookup_toolchain(lang) {
        if runners::binary_exists(spec.binary) {
            return runners::run_sandbox_simulation(lang, &spec, code, stdin_data, timeout_secs);
        }
        if mode == SimMode::SandboxOnly {
            return SimResult {
                stage: SimStage::Sandbox,
                language: lang.to_string(),
                runner_label: format!("Toolchain '{}' fehlt", spec.binary),
                exit_code: Some(127),
                duration_ms: 0,
                stdout: String::new(),
                stderr: format!("Lokale Toolchain '{}' wurde nicht im PATH gefunden.", spec.binary),
                install_hint: Some(spec.install_hint.to_string()),
                ai_prompt: Some(build_ai_trace_prompt(lang, code, stdin_data)),
            };
        }
        return SimResult {
            stage: SimStage::AiTrace,
            language: lang.to_string(),
            runner_label: format!("KI-Trace-Fallback ('{}' nicht installiert)", spec.binary),
            exit_code: Some(0),
            duration_ms: 0,
            stdout: format!(
                "Lokale Toolchain '{}' nicht gefunden — wechsle auf Stufe 3 (KI-Trace-Fallback).\nNutze „⚡ KI-Trace direkt“ oder „✨ In KI-Chat simulieren“, oder installiere die Toolchain unten.",
                spec.binary
            ),
            stderr: String::new(),
            install_hint: Some(spec.install_hint.to_string()),
            ai_prompt: Some(build_ai_trace_prompt(lang, code, stdin_data)),
        };
    }

    SimResult {
        stage: SimStage::AiTrace,
        language: lang.to_string(),
        runner_label: format!("KI-Trace-Fallback ({})", lang),
        exit_code: Some(0),
        duration_ms: 0,
        stdout: format!(
            "Für '{}' ist kein lokaler Sandbox-Runner hinterlegt — Stufe 3 (KI-Trace / Dry-Run) ist für alle 91 Sprachen bereit.",
            lang
        ),
        stderr: String::new(),
        install_hint: None,
        ai_prompt: Some(build_ai_trace_prompt(lang, code, stdin_data)),
    }
}

impl SimulatorState {
    pub fn start_async(
        &mut self,
        path: Option<&Path>,
        code: String,
        llm_profile: Option<crate::llm::LlmProviderProfile>,
    ) {
        let lang = detect_language(path, &code);
        let mode = self.mode;
        let stdin_data = self.stdin_input.clone();
        let timeout_secs = self.timeout_secs.clamp(1, 30);
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.running = true;
        thread::spawn(move || {
            let mut res = execute_simulation(mode, &lang, &code, &stdin_data, timeout_secs);
            if mode == SimMode::AiTraceOnly {
                if let (Some(profile), Some(prompt)) = (llm_profile.as_ref(), res.ai_prompt.clone()) {
                    if profile.is_ready() {
                        let hint = res.install_hint.clone();
                        res = run_ai_trace_direct(&lang, &prompt, profile, hint);
                    }
                }
            }
            let _ = tx.send(res);
        });
    }

    pub fn start_ai_trace_async(
        &mut self,
        lang: String,
        prompt: String,
        profile: crate::llm::LlmProviderProfile,
        install_hint: Option<String>,
    ) {
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.running = true;
        thread::spawn(move || {
            let res = run_ai_trace_direct(&lang, &prompt, &profile, install_hint);
            let _ = tx.send(res);
        });
    }

    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.rx {
            if let Ok(res) = rx.try_recv() {
                self.last_result = Some(res);
                self.running = false;
                self.rx = None;
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulates_json_structurally() {
        let res = execute_simulation(SimMode::Auto, "json", "{\"a\": 1, \"b\": true}", "", 3);
        assert_eq!(res.stage, SimStage::Structural);
        assert_eq!(res.exit_code, Some(0));
        assert!(res.stdout.contains("2 Keys"));
    }

    #[test]
    fn simulates_unknown_language_via_ai_trace_fallback() {
        let res = execute_simulation(SimMode::Auto, "cobol", "DISPLAY 'HI'.", "", 3);
        assert_eq!(res.stage, SimStage::AiTrace);
        assert!(res.ai_prompt.as_deref().unwrap_or("").contains("cobol"));
    }

    #[test]
    fn ai_trace_only_returns_stage_3_prompt() {
        let res = execute_simulation(SimMode::AiTraceOnly, "python", "print(42)", "", 3);
        assert_eq!(res.stage, SimStage::AiTrace);
        assert!(res.ai_prompt.as_deref().unwrap_or("").contains("print(42)"));
    }

    #[test]
    fn simulates_shell_in_sandbox() {
        if cfg!(unix) {
            let res = execute_simulation(SimMode::Auto, "bash", "echo SIM_OK", "", 5);
            assert_eq!(res.stage, SimStage::Sandbox);
            assert_eq!(res.exit_code, Some(0));
            assert!(res.stdout.contains("SIM_OK"));
        }
    }
}
