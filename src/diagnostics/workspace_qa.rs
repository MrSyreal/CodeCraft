use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use walkdir::WalkDir;

use super::parser::parse_compiler_output;
use super::profiles::discover_build_profiles;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Rust,
    Python,
    NodeJs,
    Go,
    Cpp,
    Web,
    Generic,
}

impl ProjectKind {
    pub fn label(&self) -> &'static str {
        match self {
            ProjectKind::Rust => "Rust (Cargo)",
            ProjectKind::Python => "Python",
            ProjectKind::NodeJs => "Node.js / JS / TS",
            ProjectKind::Go => "Go",
            ProjectKind::Cpp => "C / C++",
            ProjectKind::Web => "Web (HTML/CSS/JS)",
            ProjectKind::Generic => "Generic Workspace",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StageStatus {
    Pass,
    Warn,
    Fail,
    Skipped,
}

impl StageStatus {
    pub fn badge(self) -> &'static str {
        match self {
            StageStatus::Pass => "PASS",
            StageStatus::Warn => "WARN",
            StageStatus::Fail => "FAIL",
            StageStatus::Skipped => "SKIPPED",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct QaStageResult {
    pub stage: String,
    pub command: Option<String>,
    pub status: StageStatus,
    pub duration_ms: u128,
    pub summary: String,
    pub findings: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceQaConfig {
    #[serde(default)]
    pub fail_fast: Option<bool>,
    #[serde(default)]
    pub max_file_lines: Option<usize>,
    #[serde(default)]
    pub build_cmd: Option<String>,
    #[serde(default)]
    pub test_cmd: Option<String>,
}

#[derive(Clone, Debug)]
pub struct WorkspaceQaOptions {
    pub fail_fast: bool,
    pub write_report: String,
    pub run_commands: bool,
    pub check_hygiene: bool,
    pub check_build: bool,
    pub check_tests: bool,
    pub max_file_lines: Option<usize>,
    pub custom_build_cmd: Option<String>,
    pub custom_test_cmd: Option<String>,
}

impl Default for WorkspaceQaOptions {
    fn default() -> Self {
        Self {
            fail_fast: true,
            write_report: "on_fail".into(),
            run_commands: true,
            check_hygiene: true,
            check_build: true,
            check_tests: true,
            max_file_lines: None,
            custom_build_cmd: None,
            custom_test_cmd: None,
        }
    }
}

impl WorkspaceQaOptions {
    pub fn from_live_settings() -> Self {
        use crate::ui::settings::live;
        let non_empty = |s: String| (!s.trim().is_empty()).then_some(s);
        let lim = live::qa_max_file_lines();
        Self {
            fail_fast: live::qa_fail_fast(),
            write_report: live::qa_write_report(),
            run_commands: true,
            check_hygiene: live::qa_check_hygiene(),
            check_build: live::qa_check_build(),
            check_tests: live::qa_check_tests(),
            max_file_lines: (lim > 0).then_some(lim),
            custom_build_cmd: non_empty(live::qa_custom_build_cmd()),
            custom_test_cmd: non_empty(live::qa_custom_test_cmd()),
        }
    }
}

fn skipped_stage(stage: &str, command: Option<String>, reason: &str) -> QaStageResult {
    QaStageResult {
        stage: stage.into(),
        command,
        status: StageStatus::Skipped,
        duration_ms: 0,
        summary: reason.into(),
        findings: Vec::new(),
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorkspaceQaReport {
    pub timestamp_unix: u64,
    pub workspace: String,
    pub project_kind: ProjectKind,
    pub sandbox_backend: String,
    pub detected_profiles: usize,
    pub stages: Vec<QaStageResult>,
    pub overall: StageStatus,
    pub report_md_path: Option<String>,
    pub report_json_path: Option<String>,
}

pub fn detect_project_kind(workspace: &Path) -> ProjectKind {
    if workspace.join("Cargo.toml").exists() {
        ProjectKind::Rust
    } else if workspace.join("package.json").exists() {
        ProjectKind::NodeJs
    } else if workspace.join("pyproject.toml").exists()
        || workspace.join("requirements.txt").exists()
        || workspace.join("setup.py").exists()
    {
        ProjectKind::Python
    } else if workspace.join("go.mod").exists() {
        ProjectKind::Go
    } else if workspace.join("CMakeLists.txt").exists() || workspace.join("Makefile").exists() {
        ProjectKind::Cpp
    } else if workspace.join("index.html").exists() {
        ProjectKind::Web
    } else {
        ProjectKind::Generic
    }
}

fn load_project_qa_config(workspace: &Path) -> Option<WorkspaceQaConfig> {
    let raw = fs::read_to_string(workspace.join(".codecraft/qa.json")).ok()?;
    serde_json::from_str(&raw).ok()
}

fn is_ignored_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "venv" | "dist" | "build" | "__pycache__" | ".codecraft"
    )
}

fn run_static_hygiene(workspace: &Path, max_lines: Option<usize>) -> QaStageResult {
    let t0 = Instant::now();
    let mut findings = Vec::new();
    let mut checked_files = 0usize;
    let secret_markers = [
        concat!("sk-", "ant-"),
        concat!("sk-", "proj-"),
        concat!("AIza", "Sy"),
        concat!("gh", "p_"),
        concat!("-----BEGIN ", "PRIVATE KEY-----"),
    ];

    for entry in WalkDir::new(workspace)
        .max_depth(5)
        .into_iter()
        .filter_entry(|e| e.depth() == 0 || !is_ignored_dir(&e.file_name().to_string_lossy()))
        .filter_map(|e| e.ok())
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let meta_len = entry.metadata().map(|m| m.len()).unwrap_or(0);
        if meta_len > 512 * 1024 {
            continue;
        }
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        checked_files += 1;
        let rel = path.strip_prefix(workspace).unwrap_or(path).display().to_string();

        if content.lines().any(|l| l.starts_with("<<<<<<< ") || l.starts_with(">>>>>>> ")) {
            findings.push(format!("[FAIL] {rel}: Unaufgelöster Git-Merge-Konfliktmarker"));
        }
        for marker in secret_markers {
            if content.contains(marker) {
                findings.push(format!("[FAIL] {rel}: Potenzieller Secret-Marker ({marker}...)"));
            }
        }
        if path.extension().and_then(|e| e.to_str()) == Some("json")
            && serde_json::from_str::<serde_json::Value>(&content).is_err()
        {
            findings.push(format!("[FAIL] {rel}: Ungültiges JSON"));
        }
        if let Some(limit) = max_lines {
            let line_count = content.lines().count();
            if line_count > limit {
                findings.push(format!("[WARN] {rel}: {line_count} Zeilen (Limit: {limit})"));
            }
        }
    }

    let has_fail = findings.iter().any(|f| f.starts_with("[FAIL]"));
    let status = if has_fail {
        StageStatus::Fail
    } else if !findings.is_empty() {
        StageStatus::Warn
    } else {
        StageStatus::Pass
    };

    QaStageResult {
        stage: "1. Statik & Hygiene".into(),
        command: None,
        status,
        duration_ms: t0.elapsed().as_millis(),
        summary: format!("{checked_files} Dateien geprüft, {} Befund(e)", findings.len()),
        findings,
    }
}

fn default_commands(kind: &ProjectKind, cfg: Option<&WorkspaceQaConfig>) -> (Option<String>, Option<String>) {
    let build = cfg.and_then(|c| c.build_cmd.clone()).or_else(|| match kind {
        ProjectKind::Rust => Some("cargo check --all-targets".into()),
        ProjectKind::Go => Some("go vet ./...".into()),
        ProjectKind::Python => Some("python3 -m compileall -q .".into()),
        ProjectKind::NodeJs => Some("npm run --if-present build".into()),
        _ => None,
    });
    let test = cfg.and_then(|c| c.test_cmd.clone()).or_else(|| match kind {
        ProjectKind::Rust => Some("cargo test".into()),
        ProjectKind::Go => Some("go test ./...".into()),
        ProjectKind::Python => Some("pytest -q || python3 -m unittest discover".into()),
        ProjectKind::NodeJs => Some("npm test --if-present".into()),
        _ => None,
    });
    (build, test)
}

fn run_shell_stage(workspace: &Path, stage: &str, cmd: &str) -> QaStageResult {
    let t0 = Instant::now();
    match crate::sandbox::run_shell_command(workspace, cmd, false) {
        Ok(res) => {
            let combined = format!(
                "{}\n{}",
                String::from_utf8_lossy(&res.output.stdout),
                String::from_utf8_lossy(&res.output.stderr)
            );
            let diags = parse_compiler_output(&combined, workspace);
            let mut findings: Vec<String> = diags
                .iter()
                .take(12)
                .map(|d| format!("{}:{} — {}", d.file.display(), d.line, d.message))
                .collect();
            let ok = res.output.status.success();
            if !ok && findings.is_empty() {
                for ln in combined.lines().rev().filter(|l| !l.trim().is_empty()).take(5) {
                    findings.push(ln.trim().to_string());
                }
            }
            QaStageResult {
                stage: stage.into(),
                command: Some(cmd.into()),
                status: if ok { StageStatus::Pass } else { StageStatus::Fail },
                duration_ms: t0.elapsed().as_millis(),
                summary: format!(
                    "Sandbox: {} | Exit: {:?} | {} Diagnose(n)",
                    res.backend.label(),
                    res.output.status.code(),
                    diags.len()
                ),
                findings,
            }
        }
        Err(e) => QaStageResult {
            stage: stage.into(),
            command: Some(cmd.into()),
            status: StageStatus::Fail,
            duration_ms: t0.elapsed().as_millis(),
            summary: format!("Ausführung fehlgeschlagen: {e}"),
            findings: vec![e],
        },
    }
}

pub fn format_markdown_report(rep: &WorkspaceQaReport) -> String {
    let mut out = format!(
        "# CodeCraft Workspace QA Report\n\n\
         - **Status:** `{}`\n\
         - **Projekt:** {} ({} Build-Profile erkannt)\n\
         - **Sandbox:** `{}`\n\
         - **Workspace:** `{}`\n\n\
         | Stufe | Status | Dauer | Befehl | Zusammenfassung |\n\
         | :--- | :---: | ---: | :--- | :--- |\n",
        rep.overall.badge(),
        rep.project_kind.label(),
        rep.detected_profiles,
        rep.sandbox_backend,
        rep.workspace
    );
    for s in &rep.stages {
        let cmd = s.command.as_deref().unwrap_or("—");
        out.push_str(&format!(
            "| {} | `{}` | {} ms | `{}` | {} |\n",
            s.stage,
            s.status.badge(),
            s.duration_ms,
            cmd,
            s.summary
        ));
    }
    let all_findings: Vec<(&str, &String)> = rep
        .stages
        .iter()
        .flat_map(|s| s.findings.iter().map(move |f| (s.stage.as_str(), f)))
        .collect();
    if !all_findings.is_empty() {
        out.push_str("\n## Befunde\n\n");
        for (stage, item) in all_findings {
            out.push_str(&format!("- **{stage}:** {item}\n"));
        }
    }
    out
}

fn write_reports(workspace: &Path, rep: &mut WorkspaceQaReport) {
    let dir: PathBuf = workspace.join(".codecraft/reports");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let md_path = dir.join("latest.md");
    let json_path = dir.join("latest.json");
    let hist_path = dir.join("history.jsonl");

    let md = format_markdown_report(rep);
    if fs::write(&md_path, md).is_ok() {
        rep.report_md_path = Some(md_path.display().to_string());
    }
    if let Ok(js) = serde_json::to_string_pretty(rep) {
        if fs::write(&json_path, js).is_ok() {
            rep.report_json_path = Some(json_path.display().to_string());
        }
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&hist_path) {
        let entry = serde_json::json!({
            "ts": rep.timestamp_unix,
            "project": rep.project_kind.label(),
            "overall": rep.overall.badge(),
            "stages": rep.stages.len()
        });
        let _ = writeln!(f, "{}", entry);
    }
}

pub fn run_workspace_qa(workspace: &Path, opts: &WorkspaceQaOptions) -> WorkspaceQaReport {
    let cfg = load_project_qa_config(workspace);
    let fail_fast = cfg.as_ref().and_then(|c| c.fail_fast).unwrap_or(opts.fail_fast);
    let project_kind = detect_project_kind(workspace);
    let profiles = discover_build_profiles(workspace);
    let mut stages = Vec::new();

    // Stufe 1: Statik & Hygiene
    let max_lines = cfg.as_ref().and_then(|c| c.max_file_lines).or(opts.max_file_lines);
    let s1_failed = if opts.check_hygiene {
        let s1 = run_static_hygiene(workspace, max_lines);
        let failed = s1.status == StageStatus::Fail;
        stages.push(s1);
        failed
    } else {
        stages.push(skipped_stage("1. Statik & Hygiene", None, "In Einstellungen deaktiviert"));
        false
    };

    let (def_build, def_test) = default_commands(&project_kind, cfg.as_ref());
    let build_cmd = cfg.as_ref().and_then(|c| c.build_cmd.clone()).or_else(|| opts.custom_build_cmd.clone()).or(def_build);
    let test_cmd = cfg.as_ref().and_then(|c| c.test_cmd.clone()).or_else(|| opts.custom_test_cmd.clone()).or(def_test);

    // Stufe 2: Build & Lint
    let mut build_failed = false;
    if !opts.check_build {
        stages.push(skipped_stage("2. Build & Lint", build_cmd, "In Einstellungen deaktiviert"));
    } else if !opts.run_commands {
        stages.push(skipped_stage("2. Build & Lint", build_cmd, "Übersprungen (Nur Statik-Modus)"));
    } else if s1_failed && fail_fast {
        build_failed = true;
        stages.push(skipped_stage("2. Build & Lint", build_cmd, "Übersprungen wegen Fail-Fast nach Stufe 1"));
    } else if let Some(cmd) = build_cmd {
        let s2 = run_shell_stage(workspace, "2. Build & Lint", &cmd);
        build_failed = s2.status == StageStatus::Fail;
        stages.push(s2);
    }

    // Stufe 3: Tests
    if !opts.check_tests {
        stages.push(skipped_stage("3. Tests", test_cmd, "In Einstellungen deaktiviert"));
    } else if !opts.run_commands {
        stages.push(skipped_stage("3. Tests", test_cmd, "Übersprungen (Nur Statik-Modus)"));
    } else if build_failed && fail_fast {
        stages.push(skipped_stage("3. Tests", test_cmd, "Übersprungen wegen Fail-Fast nach Build-Fehler"));
    } else if let Some(cmd) = test_cmd {
        stages.push(run_shell_stage(workspace, "3. Tests", &cmd));
    }

    let overall = if stages.iter().any(|s| s.status == StageStatus::Fail) {
        StageStatus::Fail
    } else if stages.iter().any(|s| s.status == StageStatus::Warn) {
        StageStatus::Warn
    } else {
        StageStatus::Pass
    };

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut report = WorkspaceQaReport {
        timestamp_unix: ts,
        workspace: workspace.display().to_string(),
        project_kind,
        sandbox_backend: crate::sandbox::active_backend().label().to_string(),
        detected_profiles: profiles.len(),
        stages,
        overall,
        report_md_path: None,
        report_json_path: None,
    };

    let should_write = match opts.write_report.as_str() {
        "always" => true,
        "on_fail" => report.overall == StageStatus::Fail || report.overall == StageStatus::Warn,
        _ => false,
    };
    if should_write {
        write_reports(workspace, &mut report);
    }

    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    #[test]
    fn workspace_qa_runs_chained_stages_and_writes_reports() {
        let dir = std::env::temp_dir().join(format!("codecraft_wqa_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        fs::write(dir.join("broken.json"), "{ invalid json").unwrap();

        let opts = WorkspaceQaOptions {
            fail_fast: true,
            write_report: "always".into(),
            run_commands: false,
            ..Default::default()
        };
        let rep = run_workspace_qa(&dir, &opts);
        assert_eq!(rep.project_kind, ProjectKind::Rust);
        assert_eq!(rep.overall, StageStatus::Fail);
        assert!(dir.join(".codecraft/reports/latest.md").exists());
        assert!(dir.join(".codecraft/reports/latest.json").exists());
        assert!(dir.join(".codecraft/reports/history.jsonl").exists());

        let md = format_markdown_report(&rep);
        assert!(md.contains("CodeCraft Workspace QA Report"));
        assert!(md.contains("broken.json"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn i18n_locale_packs_have_full_key_parity() {
        let en_v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string("assets/locales/en.json").expect("en.json")).unwrap();
        let de_v: serde_json::Value =
            serde_json::from_str(&fs::read_to_string("assets/locales/de.json").expect("de.json")).unwrap();
        let en_obj = en_v.get("strings").and_then(|v| v.as_object()).or_else(|| en_v.as_object()).unwrap();
        let de_obj = de_v.get("strings").and_then(|v| v.as_object()).or_else(|| de_v.as_object()).unwrap();

        for (k, v) in en_obj {
            assert!(de_obj.contains_key(k), "Key '{k}' fehlt in de.json");
            assert!(!v.as_str().unwrap_or_default().trim().is_empty(), "Leerer EN-Key '{k}'");
        }
        for (k, v) in de_obj {
            assert!(en_obj.contains_key(k), "Key '{k}' fehlt in en.json");
            assert!(!v.as_str().unwrap_or_default().trim().is_empty(), "Leerer DE-Key '{k}'");
        }
    }

    #[test]
    fn cloud_profiles_are_never_overwritten_by_ollama_fallback() {
        let mut prof = crate::llm::preset_profiles()
            .into_iter()
            .find(|p| p.model.contains("gemini"))
            .unwrap_or_else(|| crate::llm::preset_profiles().remove(0));
        prof.kind = crate::llm::LlmProviderKind::OpenAiCompat;
        prof.model = "gemini-2.5-flash".into();

        let (tx, _rx) = channel();
        let local_models = vec!["Qwen14B-16k:latest".to_string(), "qwen2.5-coder:7b".to_string()];
        crate::controller::agent::prompt::chips::apply_model_fallback(&mut prof, &local_models, &tx);
        assert_eq!(prof.model, "gemini-2.5-flash");
    }
}
