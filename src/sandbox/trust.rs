use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn trust_store_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("codecraft").join("trusted_workspaces.json")
}

fn normalize_ws(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .to_string()
}

fn load_set_from(store: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(store)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(&raw).ok())
        .map(|v| v.into_iter().collect())
        .unwrap_or_default()
}

fn save_set_to(store: &Path, set: &BTreeSet<String>) -> Result<(), String> {
    if let Some(parent) = store.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let list: Vec<&String> = set.iter().collect();
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    std::fs::write(store, json).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(store, std::fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn is_workspace_trusted(workspace: &Path) -> bool {
    is_workspace_trusted_in(&trust_store_path(), workspace)
}

pub fn trust_workspace(workspace: &Path) -> Result<(), String> {
    trust_workspace_in(&trust_store_path(), workspace)
}

pub fn revoke_workspace_trust(workspace: &Path) -> Result<(), String> {
    revoke_workspace_trust_in(&trust_store_path(), workspace)
}

pub fn is_workspace_trusted_in(store: &Path, workspace: &Path) -> bool {
    let key = normalize_ws(workspace);
    load_set_from(store).contains(&key)
}

pub fn trust_workspace_in(store: &Path, workspace: &Path) -> Result<(), String> {
    let mut set = load_set_from(store);
    set.insert(normalize_ws(workspace));
    save_set_to(store, &set)
}

pub fn revoke_workspace_trust_in(store: &Path, workspace: &Path) -> Result<(), String> {
    let mut set = load_set_from(store);
    set.remove(&normalize_ws(workspace));
    save_set_to(store, &set)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trust_and_revoke_roundtrip() {
        let base = std::env::temp_dir().join(format!("codecraft_trust_test_{}", std::process::id()));
        let store = base.join("trusted.json");
        let ws = base.join("proj");
        let _ = std::fs::create_dir_all(&ws);

        assert!(!is_workspace_trusted_in(&store, &ws));
        trust_workspace_in(&store, &ws).expect("trust");
        assert!(is_workspace_trusted_in(&store, &ws));
        revoke_workspace_trust_in(&store, &ws).expect("revoke");
        assert!(!is_workspace_trusted_in(&store, &ws));

        let _ = std::fs::remove_dir_all(&base);
    }
}
