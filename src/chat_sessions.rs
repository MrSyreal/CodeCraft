use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::{ChatMessage, CodeCraftModel};

const MAX_SESSIONS_PER_WORKSPACE: usize = 25;
const MAX_MESSAGES_PER_SESSION: usize = 200;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSessionRecord {
    pub id: String,
    pub title: String,
    pub updated_at: u64,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WorkspaceChatStore {
    pub active_id: String,
    pub sessions: Vec<ChatSessionRecord>,
}

pub(crate) fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(crate) fn workspace_key(ws: Option<&Path>) -> String {
    let Some(path) = ws else {
        return "global".to_string();
    };
    let canon = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let raw = canon.to_string_lossy();
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in raw.as_bytes() {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("ws_{:016x}", hash)
}

pub(crate) fn sessions_base_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join(".config").join("codecraft").join("chat_sessions")
}

pub(crate) fn store_file_path(base_dir: &Path, ws: Option<&Path>) -> PathBuf {
    base_dir.join(format!("{}.json", workspace_key(ws)))
}

pub(crate) fn derive_session_title(messages: &[ChatMessage]) -> String {
    let first_user = messages
        .iter()
        .find(|msg| msg.role == "Du" || msg.role == "You")
        .or_else(|| messages.first());
    let Some(msg) = first_user else {
        return "Neue Sitzung".to_string();
    };
    let collapsed = msg.text.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        return "Neue Sitzung".to_string();
    }
    let mut chars = collapsed.chars();
    let preview: String = chars.by_ref().take(42).collect();
    if chars.next().is_some() {
        format!("{}…", preview)
    } else {
        preview
    }
}

pub(crate) fn load_store_from_dir(base_dir: &Path, ws: Option<&Path>) -> WorkspaceChatStore {
    let path = store_file_path(base_dir, ws);
    let Ok(raw) = fs::read_to_string(&path) else {
        return WorkspaceChatStore::default();
    };
    serde_json::from_str::<WorkspaceChatStore>(&raw).unwrap_or_default()
}

pub(crate) fn save_store_to_dir(
    base_dir: &Path,
    ws: Option<&Path>,
    store: &WorkspaceChatStore,
) -> Result<(), String> {
    fs::create_dir_all(base_dir)
        .map_err(|e| format!("Session-Ordner konnte nicht erstellt werden: {}", e))?;
    let path = store_file_path(base_dir, ws);
    let json = serde_json::to_string_pretty(store)
        .map_err(|e| format!("Session-Serialisierung fehlgeschlagen: {}", e))?;
    fs::write(&path, json).map_err(|e| format!("Session konnte nicht gespeichert werden: {}", e))
}

fn new_session_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("s_{:x}", nanos)
}

pub fn sync_workspace_sessions(m: &mut CodeCraftModel) {
    let key = workspace_key(m.workspace_root.as_deref());
    if m.chat_sessions_loaded_for.as_deref() == Some(key.as_str()) {
        return;
    }
    m.chat_sessions_loaded_for = Some(key);
    let base = sessions_base_dir();
    let store = load_store_from_dir(&base, m.workspace_root.as_deref());
    m.chat_sessions = store.sessions;
    if !store.active_id.is_empty() {
        m.active_chat_session_id = store.active_id;
    } else if m.active_chat_session_id.is_empty() {
        m.active_chat_session_id = new_session_id();
    }
    if m.chat_history.is_empty() {
        if let Some(rec) = m
            .chat_sessions
            .iter()
            .find(|s| s.id == m.active_chat_session_id)
        {
            m.chat_history = rec.messages.clone();
        }
    }
}

pub fn persist_active_session(m: &mut CodeCraftModel) {
    if m.chat_history.is_empty() {
        return;
    }
    if m.active_chat_session_id.is_empty() {
        m.active_chat_session_id = new_session_id();
    }
    let trimmed_msgs: Vec<ChatMessage> = if m.chat_history.len() > MAX_MESSAGES_PER_SESSION {
        m.chat_history[m.chat_history.len() - MAX_MESSAGES_PER_SESSION..].to_vec()
    } else {
        m.chat_history.clone()
    };
    let rec = ChatSessionRecord {
        id: m.active_chat_session_id.clone(),
        title: derive_session_title(&trimmed_msgs),
        updated_at: now_unix_secs(),
        messages: trimmed_msgs,
    };

    if let Some(existing) = m.chat_sessions.iter_mut().find(|s| s.id == rec.id) {
        *existing = rec;
    } else {
        m.chat_sessions.insert(0, rec);
    }
    m.chat_sessions.sort_by_key(|a| std::cmp::Reverse(a.updated_at));
    m.chat_sessions.truncate(MAX_SESSIONS_PER_WORKSPACE);

    let store = WorkspaceChatStore {
        active_id: m.active_chat_session_id.clone(),
        sessions: m.chat_sessions.clone(),
    };
    let base = sessions_base_dir();
    let _ = save_store_to_dir(&base, m.workspace_root.as_deref(), &store);
}

pub fn start_new_session(m: &mut CodeCraftModel) {
    persist_active_session(m);
    m.chat_history.clear();
    m.pending_action = None;
    m.web_tainted_session = false;
    m.workflow_stage = 1;
    m.active_chat_session_id = new_session_id();
    let store = WorkspaceChatStore {
        active_id: m.active_chat_session_id.clone(),
        sessions: m.chat_sessions.clone(),
    };
    let base = sessions_base_dir();
    let _ = save_store_to_dir(&base, m.workspace_root.as_deref(), &store);
}

pub fn switch_session(m: &mut CodeCraftModel, session_id: &str) {
    if m.active_chat_session_id == session_id {
        return;
    }
    persist_active_session(m);
    if let Some(rec) = m.chat_sessions.iter().find(|s| s.id == session_id).cloned() {
        m.active_chat_session_id = rec.id;
        m.chat_history = rec.messages;
        m.pending_action = None;
        m.web_tainted_session = false;
        m.workflow_stage = 1;
        let store = WorkspaceChatStore {
            active_id: m.active_chat_session_id.clone(),
            sessions: m.chat_sessions.clone(),
        };
        let base = sessions_base_dir();
        let _ = save_store_to_dir(&base, m.workspace_root.as_deref(), &store);
    }
}

pub fn delete_session(m: &mut CodeCraftModel, session_id: &str) {
    m.chat_sessions.retain(|s| s.id != session_id);
    if m.active_chat_session_id == session_id {
        m.chat_history.clear();
        m.pending_action = None;
        m.web_tainted_session = false;
        m.active_chat_session_id = new_session_id();
    }
    let store = WorkspaceChatStore {
        active_id: m.active_chat_session_id.clone(),
        sessions: m.chat_sessions.clone(),
    };
    let base = sessions_base_dir();
    let _ = save_store_to_dir(&base, m.workspace_root.as_deref(), &store);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_save_and_load_workspace_sessions() {
        let tmp = std::env::temp_dir().join(format!("cc_sessions_test_{}", std::process::id()));
        let ws = tmp.join("project_a");
        let _ = fs::create_dir_all(&ws);
        let store = WorkspaceChatStore {
            active_id: "s_1".into(),
            sessions: vec![ChatSessionRecord {
                id: "s_1".into(),
                title: "Hallo CodeCraft".into(),
                updated_at: 12345,
                messages: vec![ChatMessage {
                    role: "Du".into(),
                    text: "Hallo CodeCraft".into(),
                }],
            }],
        };
        assert!(save_store_to_dir(&tmp, Some(&ws), &store).is_ok());
        let loaded = load_store_from_dir(&tmp, Some(&ws));
        assert_eq!(loaded.active_id, "s_1");
        assert_eq!(loaded.sessions.len(), 1);
        assert_eq!(loaded.sessions[0].messages[0].text, "Hallo CodeCraft");
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn corrupt_json_falls_back_to_empty_store() {
        let tmp = std::env::temp_dir().join(format!("cc_sessions_bad_{}", std::process::id()));
        let _ = fs::create_dir_all(&tmp);
        let file = store_file_path(&tmp, None);
        let _ = fs::write(&file, "{ kaputtes json !!!");
        let loaded = load_store_from_dir(&tmp, None);
        assert!(loaded.sessions.is_empty());
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn derives_clean_session_title_from_first_user_message() {
        let msgs = vec![
            ChatMessage {
                role: "System".into(),
                text: "Auto-discovery".into(),
            },
            ChatMessage {
                role: "Du".into(),
                text: "   Erkläre   mir   wie   der   LSP-Client   in   CodeCraft   funktioniert   ".into(),
            },
        ];
        let title = derive_session_title(&msgs);
        assert!(title.starts_with("Erkläre mir wie der LSP-Client"));
        assert!(title.ends_with('…'));
    }
}
