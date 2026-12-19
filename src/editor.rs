use ropey::Rope;
use std::fs;
use std::path::PathBuf;

pub struct EditorTab {
    pub title: String,
    pub path: Option<PathBuf>,
    pub content: String,
    pub rope: Rope,
    pub dirty: bool,
}

impl EditorTab {
    pub fn new_untitled(index: usize) -> Self {
        let initial = String::new();
        Self {
            title: format!("Untitled-{}", index),
            path: None,
            rope: Rope::from_str(&initial),
            content: initial,
            dirty: false,
        }
    }

    pub fn from_file(path: PathBuf) -> std::io::Result<Self> {
        let content = fs::read_to_string(&path)?;
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".to_string());
        Ok(Self {
            title,
            rope: Rope::from_str(&content),
            content,
            path: Some(path),
            dirty: false,
        })
    }

    pub fn sync_rope(&mut self) {
        self.rope = Rope::from_str(&self.content);
        self.dirty = true;
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        if let Some(ref path) = self.path {
            fs::write(path, &self.content)?;
            self.dirty = false;
        }
        Ok(())
    }
}
