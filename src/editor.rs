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
            let eol_crlf = crate::ui::settings::live_files_default_eol() == 1;
            let trim_ws = crate::ui::settings::live_files_trim_trailing_ws();
            let final_nl = crate::ui::settings::live_files_insert_final_newline();

            let mut out = self.content.replace("\r\n", "\n");
            if trim_ws {
                out = out
                    .split('\n')
                    .map(|line| line.trim_end_matches([' ', '\t']))
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            if final_nl && !out.is_empty() && !out.ends_with('\n') {
                out.push('\n');
            }
            if eol_crlf {
                out = out.replace('\n', "\r\n");
            }
            if out != self.content {
                self.content = out;
                self.rope = Rope::from_str(&self.content);
            }
            fs::write(path, &self.content)?;
            self.dirty = false;
        }
        Ok(())
    }
}
