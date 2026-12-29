use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DbEngine {
    Sqlite,
    Postgres,
    Mysql,
    Redis,
}

impl DbEngine {
    pub fn cli_bin(self) -> &'static str {
        match self {
            DbEngine::Sqlite => "sqlite3",
            DbEngine::Postgres => "psql",
            DbEngine::Mysql => "mysql",
            DbEngine::Redis => "redis-cli",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DbConnection {
    pub name: String,
    pub engine: DbEngine,
    pub target: String,
}

#[derive(Default)]
pub struct DbManagerState {
    pub connections: Vec<DbConnection>,
    pub selected: usize,
    pub query_input: String,
    pub last_output: String,
}

impl DbManagerState {
    pub fn discover_workspace(&mut self, workspace: &Path) {
        self.connections.clear();
        if let Ok(entries) = std::fs::read_dir(workspace) {
            for entry in entries.flatten() {
                let p = entry.path();
                let is_db = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "db" | "sqlite" | "sqlite3"));
                if is_db {
                    self.connections.push(DbConnection {
                        name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                        engine: DbEngine::Sqlite,
                        target: p.to_string_lossy().into_owned(),
                    });
                }
            }
        }
        if self.connections.is_empty() {
            self.connections.push(DbConnection {
                name: "local.db".into(),
                engine: DbEngine::Sqlite,
                target: workspace.join("app.db").to_string_lossy().into_owned(),
            });
        }
    }

    pub fn run_query(&mut self, sql: &str) -> Result<String, String> {
        let Some(conn) = self.connections.get(self.selected).cloned() else {
            return Err("No database connection selected".into());
        };
        let mut cmd = Command::new(conn.engine.cli_bin());
        match conn.engine {
            DbEngine::Sqlite => {
                cmd.args([&conn.target, sql]);
            }
            DbEngine::Postgres => {
                cmd.args([&conn.target, "-c", sql]);
            }
            DbEngine::Mysql => {
                cmd.args(["-e", sql, &conn.target]);
            }
            DbEngine::Redis => {
                cmd.args(["-u", &conn.target, sql]);
            }
        }
        cmd.stdin(Stdio::null());
        let out = cmd.output().map_err(|e| {
            format!(
                "{e} — {}",
                crate::live_stage::missing_tool_hint(conn.engine.cli_bin())
            )
        })?;
        let text = if out.status.success() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            String::from_utf8_lossy(&out.stderr).trim().to_string()
        };
        self.last_output = text.clone();
        Ok(text)
    }
}

pub fn is_sql_or_db_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "sql" | "db" | "sqlite" | "sqlite3"))
}

pub fn default_db_path(workspace: &Path) -> PathBuf {
    workspace.join("app.db")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn db_path_helpers_work() {
        assert!(is_sql_or_db_path(Path::new("app.sqlite")));
        assert!(!is_sql_or_db_path(Path::new("main.rs")));
        assert_eq!(default_db_path(Path::new("/tmp/ws")), PathBuf::from("/tmp/ws/app.db"));
    }
}
