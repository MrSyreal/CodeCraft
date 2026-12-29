use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WizardKind {
    Html5Game,
    PythonApi,
    RustCli,
    DockerStack,
    SqliteApp,
}

impl WizardKind {
    pub const ALL: [WizardKind; 5] = [
        WizardKind::Html5Game,
        WizardKind::PythonApi,
        WizardKind::RustCli,
        WizardKind::DockerStack,
        WizardKind::SqliteApp,
    ];

    pub fn i18n_key(self) -> &'static str {
        match self {
            WizardKind::Html5Game => "wizard.kind.html5_game",
            WizardKind::PythonApi => "wizard.kind.python_api",
            WizardKind::RustCli => "wizard.kind.rust_cli",
            WizardKind::DockerStack => "wizard.kind.docker_stack",
            WizardKind::SqliteApp => "wizard.kind.sqlite_app",
        }
    }
}

#[derive(Default)]
pub struct WizardState {
    pub step: u8,
    pub selected: Option<WizardKind>,
    pub project_name: String,
    pub last_created: Option<PathBuf>,
    pub status: String,
}

pub fn scaffold_wizard(base_dir: &Path, kind: WizardKind, name: &str) -> Result<PathBuf, String> {
    let clean = name.trim();
    let folder_name = if clean.is_empty() { "codecraft_app" } else { clean };
    let root = base_dir.join(folder_name);
    fs::create_dir_all(root.join(".codecraft")).map_err(|e| e.to_string())?;

    let (entry_rel, entry_code, run_cmd, run_args, preview_url, kind_tag) = match kind {
        WizardKind::Html5Game => (
            "index.html",
            crate::live_stage::HTML5_GAME_DEMO,
            "python3",
            vec!["-m", "http.server", "8080", "--bind", "127.0.0.1"],
            Some("http://127.0.0.1:8080/index.html"),
            "web",
        ),
        WizardKind::PythonApi => (
            "app.py",
            "from http.server import BaseHTTPRequestHandler, HTTPServer\n\nclass H(BaseHTTPRequestHandler):\n    def do_GET(self):\n        self.send_response(200)\n        self.end_headers()\n        self.wfile.write(b'{\"status\":\"ok\"}')\n\nHTTPServer(('127.0.0.1', 5000), H).serve_forever()\n",
            "python3",
            vec!["-u", "app.py"],
            Some("http://127.0.0.1:5000/"),
            "web",
        ),
        WizardKind::RustCli => (
            "main.rs",
            "fn main() {\n    println!(\"CodeCraft Live-Stage ready\");\n}\n",
            "sh",
            vec!["-c", "rustc main.rs -o /tmp/cc_wiz_bin && /tmp/cc_wiz_bin"],
            None,
            "cli",
        ),
        WizardKind::DockerStack => (
            "compose.yaml",
            "services:\n  app:\n    image: alpine:3.20\n    command: [\"sh\", \"-c\", \"echo CodeCraft Docker OK && sleep 2\"]\n",
            "docker",
            vec!["compose", "up"],
            None,
            "docker",
        ),
        WizardKind::SqliteApp => (
            "schema.sql",
            "CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, name TEXT NOT NULL);\nINSERT INTO items (name) VALUES ('Demo');\nSELECT * FROM items;\n",
            "sqlite3",
            vec!["app.db", ".read schema.sql"],
            None,
            "cli",
        ),
    };

    let entry_path = root.join(entry_rel);
    fs::write(&entry_path, entry_code).map_err(|e| e.to_string())?;

    let run_cfg = serde_json::json!({
        "name": format!("{folder_name} ({kind_tag})"),
        "command": run_cmd,
        "args": run_args,
        "preview_url": preview_url,
        "kind": kind_tag,
    });
    let pretty = serde_json::to_string_pretty(&run_cfg).map_err(|e| e.to_string())?;
    fs::write(root.join(".codecraft/run.json"), format!("{pretty}\n")).map_err(|e| e.to_string())?;

    Ok(entry_path)
}
