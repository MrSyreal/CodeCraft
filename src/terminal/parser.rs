use egui::Color32;

use super::*;

impl PtyTerminal {
    fn viewport_top(&self) -> usize {
        if self.alt_screen {
            0
        } else {
            self.lines.len().saturating_sub(self.last_rows.max(1) as usize)
        }
    }

    pub(super) fn ensure_row(&mut self) {
        while self.lines.len() <= self.cur_row {
            self.lines.push(Vec::new());
        }
    }

    pub(super) fn feed_str(&mut self, s: &str) {
        for c in s.chars() {
            match self.esc_state {
                EscState::Normal => match c {
                    '\x1b' => {
                        self.esc_state = EscState::Esc;
                    }
                    '\r' => {
                        self.cur_col = 0;
                    }
                    '\n' => {
                        if let Some(line) = self.lines.get(self.cur_row) {
                            let txt: String = line.iter().map(|c| c.ch).collect();
                            let trimmed = txt.trim_end();
                            if (trimmed.ends_with('$') || trimmed.ends_with('#') || trimmed.ends_with('❯'))
                                && self.prompt_rows.last().copied() != Some(self.cur_row)
                            {
                                self.prompt_rows.push(self.cur_row);
                            }
                        }
                        self.cur_row += 1;
                        self.cur_col = 0;
                        self.ensure_row();
                        let max_sb = crate::ui::settings::live_terminal_scrollback()
                            .clamp(200, MAX_SCROLLBACK.max(50000));
                        if self.lines.len() > max_sb {
                            let drop_n = self.lines.len() - max_sb;
                            self.lines.drain(..drop_n);
                            self.cur_row = self.cur_row.saturating_sub(drop_n);
                            self.clear_selection();
                        }
                    }
                    '\x08' => {
                        self.cur_col = self.cur_col.saturating_sub(1);
                    }
                    '\t' => {
                        let next_tab = ((self.cur_col / 8) + 1) * 8;
                        while self.cur_col < next_tab {
                            self.put_char(' ');
                        }
                    }
                    '\x07' => {}
                    ch if !ch.is_control() => {
                        self.put_char(ch);
                    }
                    _ => {}
                },
                EscState::Esc => match c {
                    '[' => {
                        self.csi_buf.clear();
                        self.esc_state = EscState::Csi;
                    }
                    ']' => {
                        self.esc_state = EscState::Osc;
                    }
                    _ => {
                        self.esc_state = EscState::Normal;
                    }
                },
                EscState::Csi => {
                    if ('@'..='~').contains(&c) {
                        let seq = std::mem::take(&mut self.csi_buf);
                        self.handle_csi(&seq, c);
                        self.esc_state = EscState::Normal;
                    } else {
                        self.csi_buf.push(c);
                    }
                }
                EscState::Osc => {
                    if c == '\x07' {
                        self.esc_state = EscState::Normal;
                    } else if c == '\x1b' {
                        self.esc_state = EscState::OscEsc;
                    }
                }
                EscState::OscEsc => {
                    self.esc_state = EscState::Normal;
                }
            }
        }
    }

    pub(super) fn put_char(&mut self, ch: char) {
        self.ensure_row();
        let (fg, bg) = self.effective_colors();
        let line = &mut self.lines[self.cur_row];
        while line.len() < self.cur_col {
            line.push(TermCell::default());
        }
        let cell = TermCell {
            ch,
            fg,
            bg,
            underline: self.cur_underline,
        };
        if self.cur_col < line.len() {
            line[self.cur_col] = cell;
        } else {
            line.push(cell);
        }
        self.cur_col += 1;
    }

    pub(super) fn handle_csi(&mut self, params: &str, cmd: char) {
        let clean = params.trim_start_matches('?');
        let nums: Vec<u16> = if clean.is_empty() {
            Vec::new()
        } else {
            clean.split(';').map(|p| p.parse::<u16>().unwrap_or(0)).collect()
        };

        let is_private = params.starts_with('?');
        match cmd {
            'n' if !is_private => match nums.first().copied().unwrap_or(0) {
                5 => self.pending_responses.push(b"\x1b[0n".to_vec()),
                6 => {
                    let vp_row = self.cur_row.saturating_sub(self.viewport_top()) + 1;
                    let reply = format!("\x1b[{};{}R", vp_row, self.cur_col + 1);
                    self.pending_responses.push(reply.into_bytes());
                }
                _ => {}
            },
            'c' if !is_private => {
                if nums.is_empty() || nums.first().copied() == Some(0) {
                    self.pending_responses.push(b"\x1b[?1;2c".to_vec());
                }
            },
            'h' if is_private && nums.contains(&1049) => {
                self.enter_alt_screen();
            }
            'l' if is_private && nums.contains(&1049) => {
                self.leave_alt_screen();
            }
            'm' => self.handle_sgr(&nums),
            'A' => {
                let vp_top = self.viewport_top();
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                self.cur_row = self.cur_row.saturating_sub(n).max(vp_top);
                self.ensure_row();
            }
            'B' => {
                let vp_top = self.viewport_top();
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                let max_r = vp_top + self.last_rows.saturating_sub(1) as usize;
                self.cur_row = (self.cur_row + n).min(max_r);
                self.ensure_row();
            }
            'K' => {
                self.ensure_row();
                let mode = nums.first().copied().unwrap_or(0);
                let line = &mut self.lines[self.cur_row];
                match mode {
                    0 => {
                        if self.cur_col < line.len() {
                            line.truncate(self.cur_col);
                        }
                    }
                    1 => {
                        let end = self.cur_col.min(line.len());
                        for c in &mut line[..end] {
                            *c = TermCell::default();
                        }
                    }
                    2 => {
                        line.clear();
                    }
                    _ => {}
                }
            }
            'J' => {
                let mode = nums.first().copied().unwrap_or(0);
                if mode == 2 || mode == 3 {
                    self.lines.clear();
                    self.lines.push(Vec::new());
                    self.cur_row = 0;
                    self.cur_col = 0;
                } else if mode == 0 {
                    self.ensure_row();
                    if self.cur_col < self.lines[self.cur_row].len() {
                        self.lines[self.cur_row].truncate(self.cur_col);
                    }
                    self.lines.truncate(self.cur_row + 1);
                }
            }
            'H' | 'f' => {
                let vp_top = self.viewport_top();
                let row = nums.first().copied().unwrap_or(1).saturating_sub(1) as usize;
                let col = nums.get(1).copied().unwrap_or(1).saturating_sub(1) as usize;
                let max_r = self.last_rows.saturating_sub(1) as usize;
                let max_c = self.last_cols.saturating_sub(1) as usize;
                self.cur_row = vp_top + row.min(max_r);
                self.cur_col = col.min(max_c);
                self.ensure_row();
            }
            'C' => {
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                self.cur_col += n;
            }
            'D' => {
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                self.cur_col = self.cur_col.saturating_sub(n);
            }
            'G' => {
                let col = nums.first().copied().unwrap_or(1).saturating_sub(1) as usize;
                self.cur_col = col;
            }
            'd' => {
                let vp_top = self.viewport_top();
                let row = nums.first().copied().unwrap_or(1).saturating_sub(1) as usize;
                let max_r = self.last_rows.saturating_sub(1) as usize;
                self.cur_row = vp_top + row.min(max_r);
                self.ensure_row();
            }
            'X' => {
                self.ensure_row();
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                let line = &mut self.lines[self.cur_row];
                let end = (self.cur_col + n).min(line.len());
                for cell in &mut line[self.cur_col.min(end)..end] {
                    *cell = TermCell::default();
                }
            }
            'P' => {
                self.ensure_row();
                let n = nums.first().copied().unwrap_or(1).max(1) as usize;
                let line = &mut self.lines[self.cur_row];
                if self.cur_col < line.len() {
                    let end = (self.cur_col + n).min(line.len());
                    line.drain(self.cur_col..end);
                }
            }
            _ => {}
        }
    }

    pub(super) fn effective_colors(&self) -> (Color32, Color32) {
        if self.cur_inverse {
            let bg = if self.cur_fg == DEFAULT_FG {
                Color32::from_rgb(204, 204, 204)
            } else {
                self.cur_fg
            };
            let fg = if self.cur_bg == Color32::TRANSPARENT {
                Color32::from_rgb(24, 24, 24)
            } else {
                self.cur_bg
            };
            (fg, bg)
        } else {
            (self.cur_fg, self.cur_bg)
        }
    }

    pub(super) fn enter_alt_screen(&mut self) {
        if self.alt_screen {
            return;
        }
        let prev_lines = std::mem::take(&mut self.lines);
        self.saved_normal = Some((prev_lines, self.cur_row, self.cur_col));
        let rows = self.last_rows.max(4) as usize;
        self.lines = (0..rows).map(|_| Vec::new()).collect();
        self.cur_row = 0;
        self.cur_col = 0;
        self.alt_screen = true;
    }

    pub(super) fn leave_alt_screen(&mut self) {
        if !self.alt_screen {
            return;
        }
        if let Some((lines, row, col)) = self.saved_normal.take() {
            self.lines = if lines.is_empty() { vec![Vec::new()] } else { lines };
            self.cur_row = row.min(self.lines.len().saturating_sub(1));
            self.cur_col = col;
        } else {
            self.lines = vec![Vec::new()];
            self.cur_row = 0;
            self.cur_col = 0;
        }
        self.alt_screen = false;
    }

    pub(super) fn handle_sgr(&mut self, nums: &[u16]) {
        if nums.is_empty() {
            self.cur_fg = DEFAULT_FG;
            self.cur_bg = Color32::TRANSPARENT;
            self.cur_bold = false;
            self.cur_underline = false;
            self.cur_inverse = false;
            return;
        }
        let mut i = 0;
        while i < nums.len() {
            match nums[i] {
                0 => {
                    self.cur_fg = DEFAULT_FG;
                    self.cur_bg = Color32::TRANSPARENT;
                    self.cur_bold = false;
                    self.cur_underline = false;
                    self.cur_inverse = false;
                }
                1 => self.cur_bold = true,
                4 => self.cur_underline = true,
                7 => self.cur_inverse = true,
                22 => self.cur_bold = false,
                24 => self.cur_underline = false,
                27 => self.cur_inverse = false,
                30..=37 => {
                    self.cur_fg = ansi_standard_color((nums[i] - 30) as u8, self.cur_bold);
                }
                39 => self.cur_fg = DEFAULT_FG,
                40..=47 => {
                    self.cur_bg = ansi_standard_color((nums[i] - 40) as u8, false);
                }
                49 => self.cur_bg = Color32::TRANSPARENT,
                90..=97 => {
                    self.cur_fg = ansi_standard_color((nums[i] - 90) as u8, true);
                }
                100..=107 => {
                    self.cur_bg = ansi_standard_color((nums[i] - 100) as u8, true);
                }
                38 => {
                    if i + 2 < nums.len() && nums[i + 1] == 5 {
                        self.cur_fg = ansi_256_color(nums[i + 2] as u8);
                        i += 2;
                    } else if i + 4 < nums.len() && nums[i + 1] == 2 {
                        self.cur_fg = Color32::from_rgb(
                            nums[i + 2] as u8,
                            nums[i + 3] as u8,
                            nums[i + 4] as u8,
                        );
                        i += 4;
                    }
                }
                48 => {
                    if i + 2 < nums.len() && nums[i + 1] == 5 {
                        self.cur_bg = ansi_256_color(nums[i + 2] as u8);
                        i += 2;
                    } else if i + 4 < nums.len() && nums[i + 1] == 2 {
                        self.cur_bg = Color32::from_rgb(
                            nums[i + 2] as u8,
                            nums[i + 3] as u8,
                            nums[i + 4] as u8,
                        );
                        i += 4;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

}
