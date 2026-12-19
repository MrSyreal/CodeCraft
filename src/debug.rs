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
    pub variables: Vec<(String, String)>,
    pub current_line: Option<(PathBuf, usize)>,
    pub watch_expr: String,
    pub watch_results: Vec<(String, String)>,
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
                    "node" => cmds.push(format!("sb({}, {})", line, format!("\"{}\"", file.display()))),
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

    pub fn run_command_for_file(file: &Path) -> Option<String> {
        let ext = file.extension()?.to_str()?.to_lowercase();
        let py = if cfg!(target_os = "windows") { "py" } else { "python3" };
        match ext.as_str() {
            "rs" => Some("cargo run".into()),
            "py" => Some(format!("{} \"{}\"", py, file.display())),
            "js" => Some(format!("node \"{}\"", file.display())),
            "sh" => Some(format!("bash \"{}\"", file.display())),
            _ => None,
        }
    }
}
