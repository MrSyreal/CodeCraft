use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "command", content = "args")]
pub enum Command {
    OpenFolder,
    OpenFile { path: String },
    NewTab,
    SaveActiveTab,
    CloseActiveTab,
    ToggleSidebar,
    ToggleCommandPalette,
    Quit,
}

impl Command {
    pub fn palette_entries() -> Vec<(&'static str, &'static str, Command)> {
        vec![
            ("File: Open Folder...", "Ctrl+K Ctrl+O", Command::OpenFolder),
            ("File: New Untitled File", "Ctrl+N", Command::NewTab),
            ("File: Save", "Ctrl+S", Command::SaveActiveTab),
            ("File: Close Active Editor", "Ctrl+W", Command::CloseActiveTab),
            ("View: Toggle Primary Side Bar", "Ctrl+B", Command::ToggleSidebar),
            ("App: Quit", "Ctrl+Q", Command::Quit),
        ]
    }
}
