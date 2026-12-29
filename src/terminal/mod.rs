use egui::Color32;
use portable_pty::MasterPty;
use std::io::Write;
use std::sync::mpsc::Receiver;


mod parser;
mod pty;
mod view;

const DEFAULT_FG: Color32 = Color32::from_rgb(204, 204, 204);
const MAX_SCROLLBACK: usize = 2000;

#[derive(Clone, Copy)]
struct TermCell {
    ch: char,
    fg: Color32,
    bg: Color32,
    underline: bool,
}

impl Default for TermCell {
    fn default() -> Self {
        Self {
            ch: ' ',
            fg: DEFAULT_FG,
            bg: Color32::TRANSPARENT,
            underline: false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EscState {
    Normal,
    Esc,
    Csi,
    Osc,
    OscEsc,
}

fn ansi_standard_color(idx: u8, bright: bool) -> Color32 {
    match (idx, bright) {
        (0, false) => Color32::from_rgb(30, 30, 30),
        (1, false) => Color32::from_rgb(205, 49, 49),
        (2, false) => Color32::from_rgb(13, 188, 121),
        (3, false) => Color32::from_rgb(229, 229, 16),
        (4, false) => Color32::from_rgb(36, 114, 200),
        (5, false) => Color32::from_rgb(188, 63, 188),
        (6, false) => Color32::from_rgb(17, 168, 205),
        (7, false) => Color32::from_rgb(229, 229, 229),
        (0, true) => Color32::from_rgb(102, 102, 102),
        (1, true) => Color32::from_rgb(241, 76, 76),
        (2, true) => Color32::from_rgb(35, 209, 139),
        (3, true) => Color32::from_rgb(245, 245, 67),
        (4, true) => Color32::from_rgb(59, 142, 234),
        (5, true) => Color32::from_rgb(214, 112, 214),
        (6, true) => Color32::from_rgb(41, 184, 219),
        (7, true) => Color32::from_rgb(255, 255, 255),
        _ => DEFAULT_FG,
    }
}

fn ansi_256_color(n: u8) -> Color32 {
    if n < 8 {
        ansi_standard_color(n, false)
    } else if n < 16 {
        ansi_standard_color(n - 8, true)
    } else if n < 232 {
        let v = n - 16;
        let r = (v / 36) * 51;
        let g = ((v % 36) / 6) * 51;
        let b = (v % 6) * 51;
        Color32::from_rgb(r, g, b)
    } else {
        let gray = 8 + (n - 232) * 10;
        Color32::from_rgb(gray, gray, gray)
    }
}

#[derive(Clone, Debug)]
pub enum TerminalLink {
    Url(String),
    FilePath {
        path: String,
        line: Option<usize>,
    },
}

pub struct PtyTerminal {
    master: Option<Box<dyn MasterPty + Send>>,
    writer: Option<Box<dyn Write + Send>>,
    rx: Option<Receiver<String>>,
    pub running: bool,
    pub exited: bool,
    pub pipe_mode: bool,
    pipe_child: Option<std::process::Child>,
    pty_child: Option<Box<dyn portable_pty::Child + Send>>,
    pub(super) pending_responses: Vec<Vec<u8>>,
    pipe_line_buf: String,
    last_rows: u16,
    last_cols: u16,
    lines: Vec<Vec<TermCell>>,
    cur_row: usize,
    cur_col: usize,
    cur_fg: Color32,
    cur_bg: Color32,
    cur_bold: bool,
    cur_underline: bool,
    cur_inverse: bool,
    esc_state: EscState,
    csi_buf: String,
    alt_screen: bool,
    saved_normal: Option<(Vec<Vec<TermCell>>, usize, usize)>,
    pub sel_start: Option<(usize, usize)>,
    pub sel_end: Option<(usize, usize)>,
    pub search_open: bool,
    pub search_query: String,
    pub search_matches: Vec<(usize, usize, usize)>,
    pub search_idx: usize,
    pub pending_scroll_row: Option<usize>,
    pub prompt_rows: Vec<usize>,
    pub prompt_nav_idx: Option<usize>,
    pub tab_color: Option<Color32>,
    pub tab_icon: String,
    pub word_wrap: bool,
}

impl Default for PtyTerminal {
    fn default() -> Self {
        Self {
            master: None,
            writer: None,
            rx: None,
            running: false,
            exited: false,
            pipe_mode: false,
            pipe_child: None,
            pty_child: None,
            pending_responses: Vec::new(),
            pipe_line_buf: String::new(),
            last_rows: 30,
            last_cols: 120,
            lines: vec![Vec::new()],
            cur_row: 0,
            cur_col: 0,
            cur_fg: DEFAULT_FG,
            cur_bg: Color32::TRANSPARENT,
            cur_bold: false,
            cur_underline: false,
            cur_inverse: false,
            esc_state: EscState::Normal,
            csi_buf: String::new(),
            alt_screen: false,
            saved_normal: None,
            sel_start: None,
            sel_end: None,
            search_open: false,
            search_query: String::new(),
            search_matches: Vec::new(),
            search_idx: 0,
            pending_scroll_row: None,
            prompt_rows: Vec::new(),
            prompt_nav_idx: None,
            tab_color: None,
            tab_icon: ">_".to_string(),
            word_wrap: false,
        }
    }
}


impl Drop for PtyTerminal {
    fn drop(&mut self) {
        if let Some(mut child) = self.pipe_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        if let Some(mut child) = self.pty_child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
