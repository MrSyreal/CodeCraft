use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DbEngine {
    #[default]
    Sqlite,
    Postgres,
    Mysql,
    Redis,
    DuckDb,
    MongoDb,
}

impl DbEngine {
    pub const ALL: [Self; 6] = [
        Self::Sqlite,
        Self::Postgres,
        Self::Mysql,
        Self::Redis,
        Self::DuckDb,
        Self::MongoDb,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Sqlite => "SQLite",
            Self::Postgres => "PostgreSQL",
            Self::Mysql => "MySQL / MariaDB",
            Self::Redis => "Redis",
            Self::DuckDb => "DuckDB",
            Self::MongoDb => "MongoDB",
        }
    }

    pub fn cli_bin(self) -> &'static str {
        match self {
            Self::Sqlite => "sqlite3",
            Self::Postgres => "psql",
            Self::Mysql => "mysql",
            Self::Redis => "redis-cli",
            Self::DuckDb => "duckdb",
            Self::MongoDb => "mongosh",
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
    pub tables: Vec<String>,
    pub detached: bool,
    pub show_new_conn: bool,
    pub draft_name: String,
    pub draft_engine: DbEngine,
    pub draft_target: String,
    pub discovered_ws: Option<PathBuf>,
}

impl DbManagerState {
    pub fn ensure_discovered(&mut self, workspace: Option<&Path>) {
        if self.discovered_ws.is_none() {
            self.draft_engine = match crate::ui::settings::live::db_default_engine().as_str() {
                "postgres" => DbEngine::Postgres,
                "mysql" => DbEngine::Mysql,
                "redis" => DbEngine::Redis,
                "duckdb" => DbEngine::DuckDb,
                "mongodb" => DbEngine::MongoDb,
                _ => DbEngine::Sqlite,
            };
        }
        if !crate::ui::settings::live::db_auto_discover() { return; }
        let Some(ws) = workspace else { return };
        if self.discovered_ws.as_deref() == Some(ws) && !self.connections.is_empty() {
            return;
        }
        self.discovered_ws = Some(ws.to_path_buf());
        self.discover_workspace(ws);
    }

    pub fn discover_workspace(&mut self, workspace: &Path) {
        self.connections.clear();
        if let Ok(entries) = std::fs::read_dir(workspace) {
            for entry in entries.flatten() {
                let p = entry.path();
                let ext = p.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase());
                let engine = match ext.as_deref() {
                    Some("db" | "sqlite" | "sqlite3") => Some(DbEngine::Sqlite),
                    Some("duckdb") => Some(DbEngine::DuckDb),
                    _ => None,
                };
                if let Some(eng) = engine {
                    self.connections.push(DbConnection {
                        name: p.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                        engine: eng,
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
        if self.selected >= self.connections.len() {
            self.selected = 0;
        }
    }

    pub fn add_connection(&mut self, name: String, engine: DbEngine, target: String) {
        let clean_name = if name.trim().is_empty() {
            format!("{}-{}", engine.label().to_ascii_lowercase(), self.connections.len() + 1)
        } else {
            name.trim().to_string()
        };
        let clean_target = target.trim().to_string();
        if clean_target.is_empty() {
            return;
        }
        self.connections.push(DbConnection { name: clean_name, engine, target: clean_target });
        self.selected = self.connections.len().saturating_sub(1);
    }

    pub fn run_query(&mut self, sql: &str) -> Result<String, String> {
        let empty = crate::variables::ProjectVars::default();
        self.run_query_resolved(sql, &empty)
    }

    pub fn run_query_resolved(&mut self, sql: &str, vars: &crate::variables::ProjectVars) -> Result<String, String> {
        let Some(conn) = self.connections.get(self.selected).cloned() else {
            return Err("No database connection selected".into());
        };
        let target = vars.resolve_template(&conn.target);
        let query = vars.resolve_template(sql);
        let mut cmd = Command::new(conn.engine.cli_bin());
        match conn.engine {
            DbEngine::Sqlite | DbEngine::DuckDb => { cmd.args([&target, &query]); }
            DbEngine::Postgres => { cmd.args([&target, "-c", &query]); }
            DbEngine::Mysql => { cmd.args(["-e", &query, &target]); }
            DbEngine::Redis => { cmd.args(["-u", &target, &query]); }
            DbEngine::MongoDb => { cmd.args([&target, "--quiet", "--eval", &query]); }
        }
        cmd.stdin(Stdio::null());
        let out = cmd.output().map_err(|e| {
            format!("{e} — {}", crate::live_stage::missing_tool_hint(conn.engine.cli_bin()))
        })?;
        let text = if out.status.success() {
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        } else {
            String::from_utf8_lossy(&out.stderr).trim().to_string()
        };
        self.last_output = text.clone();
        Ok(text)
    }

    pub fn refresh_tables(&mut self, vars: &crate::variables::ProjectVars) -> Result<Vec<String>, String> {
        let Some(conn) = self.connections.get(self.selected).cloned() else {
            return Err("No database connection selected".into());
        };
        let sql = match conn.engine {
            DbEngine::Sqlite => "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name;",
            DbEngine::Postgres => "SELECT tablename FROM pg_tables WHERE schemaname='public' ORDER BY tablename;",
            DbEngine::Mysql | DbEngine::DuckDb => "SHOW TABLES;",
            DbEngine::Redis => "KEYS *",
            DbEngine::MongoDb => "db.getCollectionNames().join('\\n')",
        };
        let raw = self.run_query_resolved(sql, vars)?;
        let list: Vec<String> = raw
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('-') && !l.starts_with('(') && *l != "tablename" && *l != "name")
            .map(|l| l.trim_matches('|').trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        self.tables = list.clone();
        Ok(list)
    }

    pub fn fetch_table_columns(&mut self, table: &str, vars: &crate::variables::ProjectVars) -> Vec<String> {
        let safe: String = table.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        let engine = self.connections.get(self.selected).map(|c| c.engine).unwrap_or(DbEngine::Sqlite);
        let cols: Vec<String> = match engine {
            DbEngine::Sqlite if !safe.is_empty() => {
                let q = format!("PRAGMA table_info({safe});");
                self.run_query_resolved(&q, vars)
                    .unwrap_or_default()
                    .lines()
                    .filter_map(|l| l.split('|').nth(1).map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect()
            }
            _ => Vec::new(),
        };
        if cols.is_empty() {
            vec!["id".into(), "name".into(), "status".into()]
        } else {
            cols
        }
    }
}

pub fn is_sql_or_db_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "sql" | "db" | "sqlite" | "sqlite3" | "duckdb"))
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
        assert!(is_sql_or_db_path(Path::new("analytics.duckdb")));
        assert!(!is_sql_or_db_path(Path::new("main.rs")));
        assert_eq!(default_db_path(Path::new("/tmp/ws")), PathBuf::from("/tmp/ws/app.db"));
    }
}
