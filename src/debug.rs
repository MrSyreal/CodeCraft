use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct DebugState {
    pub active: bool,
    pub engine: String, // "gdb", "pdb", "node"
    pub breakpoints: HashMap<PathBuf, BTreeSet<usize>>,
    #[allow(dead_code)]
    pub last_command: String,
    pub call_stack: Vec<String>,
    pub call_stack_locations: Vec<Option<(PathBuf, usize)>>,
    pub variables: Vec<(String, String)>,
    pub current_line: Option<(PathBuf, usize)>,
    pub watch_expr: String,
    pub watch_results: Vec<(String, String)>,
    pub watches_loaded: bool,
    pub var_refs: HashMap<String, i64>,
    pub expanded_vars: HashMap<i64, Vec<(String, String)>>,
}

impl DebugState {
    pub fn toggle_breakpoint(&mut self, file: &Path, line: usize) {
        let entry = self.breakpoints.entry(file.to_path_buf()).or_default();
        if entry.contains(&line) {
            entry.remove(&line);
        } else {
            entry.insert(line);
        }
    }

    pub fn has_breakpoint(&self, file: &Path, line: usize) -> bool {
        self.breakpoints
            .get(file)
            .map(|s| s.contains(&line))
            .unwrap_or(false)
    }

    pub fn detect_engine(file: &Path) -> Option<&'static str> {
        let ext = file.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "rs" | "c" | "cpp" => Some("gdb"),
            "py" => Some("pdb"),
            "js" | "ts" => Some("node"),
            _ => None,
        }
    }

    pub fn start_commands_for_file(&self, file: &Path) -> Option<(String, Vec<String>)> {
        let engine = Self::detect_engine(file)?;
        let mut cmds = Vec::new();
        let py = if cfg!(target_os = "windows") { "py" } else { "python3" };

        let launch = match engine {
            "gdb" => format!("gdb -q \"{}\"", file.display()),
            "pdb" => format!("{} -m pdb \"{}\"", py, file.display()),
            "node" => format!("node inspect \"{}\"", file.display()),
            _ => return None,
        };
        cmds.push(launch);

        // Gesetzte Breakpoints direkt beim Start an den Debugger übergeben
        if let Some(lines) = self.breakpoints.get(file) {
            for line in lines {
                match engine {
                    "gdb" | "pdb" => cmds.push(format!("break {}:{}", file.display(), line)),
                    "node" => cmds.push(format!("sb({}, \"{}\")", line, file.display())),
                    _ => {}
                }
            }
        }
        Some((engine.into(), cmds))
    }

    pub fn cmd_continue(&self) -> &'static str {
        match self.engine.as_str() {
            "node" => "cont",
            _ => "c",
        }
    }

    pub fn cmd_step_over(&self) -> &'static str {
        match self.engine.as_str() {
            "node" => "next",
            _ => "n",
        }
    }

    pub fn cmd_step_into(&self) -> &'static str {
        match self.engine.as_str() {
            "node" => "step",
            _ => "s",
        }
    }

    pub fn cmd_step_out(&self) -> &'static str {
        match self.engine.as_str() {
            "gdb" => "finish",
            "pdb" => "r",
            "node" => "out",
            _ => "finish",
        }
    }

    pub fn cmd_stop(&self) -> &'static str {
        match self.engine.as_str() {
            "node" => ".exit",
            _ => "quit",
        }
    }

    pub fn cmd_inspect_locals(&self) -> &'static str {
        match self.engine.as_str() {
            "gdb" => "info locals",
            "pdb" => "locals()",
            "node" => "watchers",
            _ => "info locals",
        }
    }

    pub fn cmd_backtrace(&self) -> &'static str {
        match self.engine.as_str() {
            "gdb" | "node" => "bt",
            "pdb" => "w",
            _ => "bt",
        }
    }


    pub fn watches_file_path() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(|h| PathBuf::from(h).join(".config").join("codecraft").join("watches.json"))
    }

    pub fn load_persisted_watches(&mut self) {
        self.watches_loaded = true;
        let Some(path) = Self::watches_file_path() else { return };
        let Ok(raw) = std::fs::read_to_string(path) else { return };
        let Ok(exprs) = serde_json::from_str::<Vec<String>>(&raw) else { return };
        for expr in exprs {
            let trimmed = expr.trim();
            if !trimmed.is_empty() && !self.watch_results.iter().any(|(e, _)| e == trimmed) {
                self.watch_results.push((trimmed.to_string(), "—".into()));
            }
        }
    }

    pub fn save_persisted_watches(&self) {
        let Some(path) = Self::watches_file_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let exprs: Vec<&str> = self.watch_results.iter().map(|(e, _)| e.as_str()).collect();
        if let Ok(json) = serde_json::to_string_pretty(&exprs) {
            let _ = std::fs::write(path, json);
        }
    }
}
