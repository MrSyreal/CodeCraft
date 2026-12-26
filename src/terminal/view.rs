use egui::{Color32, FontId, TextFormat};

use super::*;

impl PtyTerminal {
    pub fn cursor_pos(&self) -> (usize, usize) {
        (self.cur_row + 1, self.cur_col + 1)
    }


    /// Liefert die letzten `max_lines` nicht-leeren Zeilen aus dem Terminal-Buffer (für KI-Kontext-Chips).
    pub fn recent_output(&self, max_lines: usize) -> String {
        let mut out: Vec<String> = Vec::new();
        for row in self.lines.iter().rev() {
            let line: String = row.iter().map(|c| c.ch).collect();
            let trimmed = line.trim_end();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
                if out.len() >= max_lines {
                    break;
                }
            }
        }
        out.reverse();
        out.join("\n")
    }

    pub fn line_count(&self) -> usize {
        self.lines.len().max(1)
    }

    pub fn clear_selection(&mut self) {
        self.sel_start = None;
        self.sel_end = None;
    }

    pub fn normalized_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        let (a, b) = (self.sel_start?, self.sel_end?);
        if a == b {
            return None;
        }
        if a < b { Some((a, b)) } else { Some((b, a)) }
    }

    pub fn has_selection(&self) -> bool {
        self.normalized_selection().is_some()
    }

    pub fn select_all(&mut self) {
        if self.lines.is_empty() {
            return;
        }
        let last_r = self.lines.len() - 1;
        let last_c = self.lines[last_r].len();
        self.sel_start = Some((0, 0));
        self.sel_end = Some((last_r, last_c));
    }

    pub fn select_word_at(&mut self, row: usize, col: usize) {
        let Some(line) = self.lines.get(row) else { return };
        if line.is_empty() {
            return;
        }
        let c = col.min(line.len().saturating_sub(1));
        let is_word = |ch: char| !ch.is_whitespace();
        if !is_word(line[c].ch) {
            return;
        }
        let mut s = c;
        while s > 0 && is_word(line[s - 1].ch) {
            s -= 1;
        }
        let mut e = c + 1;
        while e < line.len() && is_word(line[e].ch) {
            e += 1;
        }
        self.sel_start = Some((row, s));
        self.sel_end = Some((row, e));
    }

    pub fn selected_text(&self) -> Option<String> {
        let ((r0, c0), (r1, c1)) = self.normalized_selection()?;
        let mut out = String::new();
        let max_r = r1.min(self.lines.len().saturating_sub(1));
        for (r, line) in self.lines.iter().enumerate().take(max_r + 1).skip(r0) {
            let start_c = if r == r0 { c0.min(line.len()) } else { 0 };
            let end_c = if r == r1 { c1.min(line.len()) } else { line.len() };
            if start_c < end_c {
                for cell in &line[start_c..end_c] {
                    out.push(cell.ch);
                }
            }
            if r < max_r {
                out.push('\n');
            }
        }
        if out.is_empty() { None } else { Some(out) }
    }

    pub(super) fn is_cell_selected(sel: Option<((usize, usize), (usize, usize))>, r: usize, c: usize) -> bool {
        let Some(((r0, c0), (r1, c1))) = sel else { return false };
        if r < r0 || r > r1 {
            false
        } else if r == r0 && r == r1 {
            c >= c0 && c < c1
        } else if r == r0 {
            c >= c0
        } else if r == r1 {
            c < c1
        } else {
            true
        }
    }


    pub fn scroll_to_prev_prompt(&mut self) {
        if self.prompt_rows.is_empty() {
            self.pending_scroll_row = Some(0);
            return;
        }
        let next_idx = match self.prompt_nav_idx {
            Some(i) => i.saturating_sub(1),
            None => self.prompt_rows.len().saturating_sub(1),
        };
        self.prompt_nav_idx = Some(next_idx);
        self.pending_scroll_row = Some(self.prompt_rows[next_idx]);
    }

    pub fn scroll_to_next_prompt(&mut self) {
        if self.prompt_rows.is_empty() {
            self.pending_scroll_row = Some(self.line_count().saturating_sub(1));
            return;
        }
        let next_idx = match self.prompt_nav_idx {
            Some(i) => (i + 1).min(self.prompt_rows.len() - 1),
            None => self.prompt_rows.len() - 1,
        };
        self.prompt_nav_idx = Some(next_idx);
        self.pending_scroll_row = Some(self.prompt_rows[next_idx]);
    }

    pub fn clear_screen(&mut self) {
        self.clear_selection();
        self.lines.clear();
        self.lines.push(Vec::new());
        self.cur_row = 0;
        self.cur_col = 0;
        self.prompt_rows.clear();
        self.prompt_nav_idx = None;
        self.send_bytes(b"\x0c");
    }

    pub fn update_search(&mut self, jump_to_first: bool) {
        self.search_matches.clear();
        let needle: Vec<char> = self
            .search_query
            .chars()
            .map(|c| c.to_lowercase().next().unwrap_or(c))
            .collect();
        if needle.is_empty() {
            self.search_idx = 0;
            return;
        }
        let nlen = needle.len();
        for (r_idx, line) in self.lines.iter().enumerate() {
            if line.len() < nlen {
                continue;
            }
            let lower_row: Vec<char> = line
                .iter()
                .map(|cell| cell.ch.to_lowercase().next().unwrap_or(cell.ch))
                .collect();
            let mut c = 0usize;
            while c + nlen <= lower_row.len() {
                if lower_row[c..c + nlen] == needle[..] {
                    self.search_matches.push((r_idx, c, c + nlen));
                    c += nlen;
                } else {
                    c += 1;
                }
            }
        }
        if self.search_matches.is_empty() {
            self.search_idx = 0;
        } else if jump_to_first {
            self.search_idx = self.search_matches.len() - 1;
            self.pending_scroll_row = Some(self.search_matches[self.search_idx].0);
        } else if self.search_idx >= self.search_matches.len() {
            self.search_idx = self.search_matches.len() - 1;
        }
    }

    pub fn search_next(&mut self) {
        if self.search_matches.is_empty() {
            return;
        }
        self.search_idx = (self.search_idx + 1) % self.search_matches.len();
        self.pending_scroll_row = Some(self.search_matches[self.search_idx].0);
    }

    pub fn search_prev(&mut self) {
        if self.search_matches.is_empty() {
            return;
        }
        if self.search_idx == 0 {
            self.search_idx = self.search_matches.len() - 1;
        } else {
            self.search_idx -= 1;
        }
        self.pending_scroll_row = Some(self.search_matches[self.search_idx].0);
    }

    pub fn link_at(&self, row: usize, col: usize) -> Option<TerminalLink> {
        let line = self.lines.get(row)?;
        if line.is_empty() || col >= line.len() || line[col].ch.is_whitespace() {
            return None;
        }
        let mut s = col;
        while s > 0 && !line[s - 1].ch.is_whitespace() {
            s -= 1;
        }
        let mut e = col + 1;
        while e < line.len() && !line[e].ch.is_whitespace() {
            e += 1;
        }
        let raw: String = line[s..e].iter().map(|cell| cell.ch).collect();
        let trimmed = raw
            .trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '\'' | '"' | ',' | ';'))
            .trim_end_matches('.');
        if trimmed.is_empty() {
            return None;
        }
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            return Some(TerminalLink::Url(trimmed.to_string()));
        }

        // Compiler-Pfade wie `src/app.rs:104:23`, `src/app.rs:104` oder `./Cargo.toml`
        let clean = trimmed.trim_end_matches(':');
        let parts: Vec<&str> = clean.split(':').collect();
        let (path_part, line_no) = match parts.as_slice() {
            [p, l, c] if l.chars().all(|ch| ch.is_ascii_digit()) && c.chars().all(|ch| ch.is_ascii_digit()) => {
                (*p, l.parse::<usize>().ok())
            }
            [p, l] if l.chars().all(|ch| ch.is_ascii_digit()) => (*p, l.parse::<usize>().ok()),
            _ => (clean, None),
        };
        if path_part.is_empty() || (!path_part.contains('/') && !path_part.contains('.')) {
            return None;
        }
        Some(TerminalLink::FilePath {
            path: path_part.to_string(),
            line: line_no,
        })
    }

    pub(super) fn search_highlight_at(&self, r: usize, c: usize) -> Option<bool> {
        if !self.search_open || self.search_matches.is_empty() {
            return None;
        }
        for (idx, &(mr, mc0, mc1)) in self.search_matches.iter().enumerate() {
            if mr == r && c >= mc0 && c < mc1 {
                return Some(idx == self.search_idx);
            }
        }
        None
    }

    pub fn build_layout_job(&self, font_size: f32, focused: bool, default_fg: Color32, default_bg: Color32) -> egui::text::LayoutJob {
        let mut job = egui::text::LayoutJob::default();
        let font = FontId::monospace(font_size);
        let sel = self.normalized_selection();
        let sel_bg = Color32::from_rgb(38, 79, 120);
        let match_bg = Color32::from_rgb(98, 72, 24);
        let active_match_bg = Color32::from_rgb(180, 105, 25);

        for (r_idx, line) in self.lines.iter().enumerate() {
            let is_cur_row = r_idx == self.cur_row;
            let mut run = String::new();
            let mut run_fg = DEFAULT_FG;
            let mut run_bg = Color32::TRANSPARENT;
            let mut run_ul = false;

            let flush_run = |job: &mut egui::text::LayoutJob, run: &mut String, fg: Color32, bg: Color32, ul: bool| {
                if !run.is_empty() {
                    let underline = if ul {
                        egui::Stroke::new(1.0_f32, fg)
                    } else {
                        egui::Stroke::NONE
                    };
                    job.append(
                        run,
                        0.0,
                        TextFormat {
                            font_id: font.clone(),
                            color: fg,
                            background: bg,
                            underline,
                            ..Default::default()
                        },
                    );
                    run.clear();
                }
            };

            for (c_idx, cell) in line.iter().enumerate() {
                let is_cursor = is_cur_row && focused && c_idx == self.cur_col;
                let (fg, bg, ul) = if is_cursor {
                    (default_bg, default_fg, cell.underline)
                } else if Self::is_cell_selected(sel, r_idx, c_idx) {
                    (if cell.fg == super::DEFAULT_FG { default_fg } else { cell.fg }, sel_bg, cell.underline)
                } else if let Some(is_active_match) = self.search_highlight_at(r_idx, c_idx) {
                    if is_active_match {
                        (Color32::WHITE, active_match_bg, cell.underline)
                    } else {
                        (if cell.fg == super::DEFAULT_FG { default_fg } else { cell.fg }, match_bg, cell.underline)
                    }
                } else {
                    (if cell.fg == super::DEFAULT_FG { default_fg } else { cell.fg }, cell.bg, cell.underline)
                };

                if !run.is_empty() && (fg != run_fg || bg != run_bg || ul != run_ul) {
                    flush_run(&mut job, &mut run, run_fg, run_bg, run_ul);
                }
                run_fg = fg;
                run_bg = bg;
                run_ul = ul;
                run.push(cell.ch);
            }
            flush_run(&mut job, &mut run, run_fg, run_bg, run_ul);

            if is_cur_row && focused && self.cur_col >= line.len() {
                if self.cur_col > line.len() {
                    let pad = " ".repeat(self.cur_col - line.len());
                    job.append(
                        &pad,
                        0.0,
                        TextFormat {
                            font_id: font.clone(),
                            color: DEFAULT_FG,
                            ..Default::default()
                        },
                    );
                }
                job.append(
                    " ",
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: default_bg,
                        background: default_fg,
                        ..Default::default()
                    },
                );
            }

            if r_idx + 1 < self.lines.len() {
                job.append(
                    "\n",
                    0.0,
                    TextFormat {
                        font_id: font.clone(),
                        color: DEFAULT_FG,
                        ..Default::default()
                    },
                );
            }
        }

        job
    }
}
