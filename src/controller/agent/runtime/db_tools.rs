use crate::model::CodeCraftModel;
use crate::variables::VarKind;
use std::path::Path;

fn select_connection_if_requested(m: &mut CodeCraftModel, args: &serde_json::Value) {
    if let Some(idx) = args["connection_index"].as_u64() {
        let i = idx as usize;
        if i < m.db_state.connections.len() {
            m.db_state.selected = i;
            return;
        }
    }
    if let Some(name) = args["connection"].as_str() {
        let needle = name.trim();
        if !needle.is_empty() {
            if let Some(pos) = m
                .db_state
                .connections
                .iter()
                .position(|c| c.name.eq_ignore_ascii_case(needle))
            {
                m.db_state.selected = pos;
            }
        }
    }
}

pub(super) fn handle_db_schema_read(
    m: &mut CodeCraftModel,
    ws: &Path,
    args: &serde_json::Value,
) -> String {
    m.vars.ensure_loaded(Some(ws));
    m.db_state.ensure_discovered(Some(ws));
    select_connection_if_requested(m, args);

    let mut out = String::new();
    out.push_str("Datenbank-Verbindungen:\n");
    for (idx, c) in m.db_state.connections.iter().enumerate() {
        let mark = if idx == m.db_state.selected { "*" } else { " " };
        out.push_str(&format!("{mark} [{idx}] {} ({}) -> {}\n", c.name, c.engine.label(), c.target));
    }

    if let Some(table) = args["table"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        let cols = m.db_state.fetch_table_columns(table, &m.vars);
        out.push_str(&format!("\nSpalten von '{}': {}\n", table, cols.join(", ")));
        return out;
    }

    match m.db_state.refresh_tables(&m.vars) {
        Ok(tables) if tables.is_empty() => {
            out.push_str("\nTabellen: (keine Tabellen gefunden)\n");
        }
        Ok(tables) => {
            out.push_str(&format!("\nTabellen ({}):\n", tables.len()));
            for t in tables.iter().take(12) {
                let cols = m.db_state.fetch_table_columns(t, &m.vars);
                if cols.is_empty() {
                    out.push_str(&format!("- {t}\n"));
                } else {
                    out.push_str(&format!("- {t} ({})\n", cols.join(", ")));
                }
            }
        }
        Err(e) => {
            out.push_str(&format!("\nTabellen-Abruf fehlgeschlagen: {e}\n"));
        }
    }
    out
}

pub(super) fn handle_db_query(
    m: &mut CodeCraftModel,
    ws: &Path,
    args: &serde_json::Value,
) -> String {
    m.vars.ensure_loaded(Some(ws));
    m.db_state.ensure_discovered(Some(ws));
    select_connection_if_requested(m, args);

    let sql = args["sql"]
        .as_str()
        .or_else(|| args["query"].as_str())
        .unwrap_or("")
        .trim();
    if sql.is_empty() {
        return "FEHLER: Parameter 'sql' fehlt für db_query.".into();
    }

    m.db_state.query_input = sql.to_string();
    match m.db_state.run_query_resolved(sql, &m.vars) {
        Ok(res) if res.is_empty() => "Query erfolgreich ausgeführt (leeres Ergebnis).".into(),
        Ok(res) => res,
        Err(e) => format!("FEHLER bei db_query: {e}"),
    }
}

pub(super) fn handle_project_vars(
    m: &mut CodeCraftModel,
    ws: &Path,
    args: &serde_json::Value,
) -> String {
    m.vars.ensure_loaded(Some(ws));
    let op = args["op"].as_str().unwrap_or("list");
    match op {
        "set" => {
            let key = args["key"].as_str().unwrap_or("").trim();
            let val = args["value"].as_str().unwrap_or("");
            if key.is_empty() {
                return "FEHLER: Parameter 'key' fehlt für project_vars(set).".into();
            }
            let kind = match args["kind"].as_str().unwrap_or("text").to_ascii_lowercase().as_str() {
                "number" => VarKind::Number,
                "bool" => VarKind::Bool,
                "color" => VarKind::Color,
                "secret" => VarKind::Secret,
                _ => VarKind::Text,
            };
            m.vars.set(key, val, kind);
            m.vars.save(Some(ws));
            format!("Projektvariable '{}' ({}) gespeichert.", key, kind.label())
        }
        _ => {
            let mut out = String::from("Projektvariablen (.codecraft/vars.json):\n");
            for item in &m.vars.items {
                let shown = if item.kind == VarKind::Secret {
                    "***"
                } else {
                    item.value.as_str()
                };
                out.push_str(&format!("- {{{{{}}}}} [{}] = {}\n", item.key, item.kind.label(), shown));
            }
            out
        }
    }
}
