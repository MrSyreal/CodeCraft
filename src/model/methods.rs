
use super::*;

impl CodeCraftModel {
    /// Stellt sicher, dass immer mindestens 1 Gruppe existiert und Indizes gültig sind.
    pub fn ensure_groups(&mut self) {
        if self.groups.is_empty() {
            let tabs = if self.tabs.is_empty() {
                vec![]
            } else {
                vec![self.active_tab.min(self.tabs.len() - 1)]
            };
            self.groups.push(EditorGroup {
                tabs,
                active_tab: 0,
                width_ratio: 1.0,
            });
            self.active_group = 0;
        }
        if self.active_group >= self.groups.len() {
            self.active_group = self.groups.len() - 1;
        }
        let tab_len = self.tabs.len();
        for g in &mut self.groups {
            g.tabs.retain(|&idx| idx < tab_len);
            if !g.tabs.is_empty() && g.active_tab >= g.tabs.len() {
                g.active_tab = g.tabs.len() - 1;
            }
        }
    }

    /// Teilt eine Gruppe rechts daneben mit demselben aktiven Tab.
    pub fn split_group_right(&mut self, group_idx: usize) {
        self.ensure_groups();
        if group_idx >= self.groups.len() {
            return;
        }
        let tab_idx = self.groups[group_idx]
            .tabs
            .get(self.groups[group_idx].active_tab)
            .copied()
            .unwrap_or(self.active_tab);
        let new_group = EditorGroup {
            tabs: vec![tab_idx],
            active_tab: 0,
            width_ratio: self.groups[group_idx].width_ratio,
        };
        let insert_at = group_idx + 1;
        self.groups.insert(insert_at, new_group);
        self.active_group = insert_at;
        self.active_tab = tab_idx;
    }

    /// Schließt ein Register in einer Gruppe. Ist die Gruppe danach leer (und es gibt >1),
    /// wird die gesamte Gruppe geschlossen.
    pub fn close_tab_in_group(&mut self, group_idx: usize, pos_in_group: usize) {
        if group_idx >= self.groups.len() || pos_in_group >= self.groups[group_idx].tabs.len() {
            return;
        }
        let preview_idx = self.groups[group_idx].tabs[pos_in_group];
        let is_unsaved = self.tabs.get(preview_idx).map(|t| {
            if t.path.is_some() { t.dirty } else { !t.content.is_empty() }
        }).unwrap_or(false);
        if is_unsaved {
            self.pending_close_tab = Some(preview_idx);
            return;
        }
        let tab_idx = self.groups[group_idx].tabs.remove(pos_in_group);
        if self.groups[group_idx].tabs.is_empty() {
            if self.groups.len() > 1 {
                self.groups.remove(group_idx);
                if self.active_group >= self.groups.len() {
                    self.active_group = self.groups.len() - 1;
                }
            }
        } else if self.groups[group_idx].active_tab >= self.groups[group_idx].tabs.len() {
            self.groups[group_idx].active_tab = self.groups[group_idx].tabs.len() - 1;
        }

        // Wenn der Tab in keiner anderen Gruppe mehr offen ist, wirklich aus `self.tabs` entfernen
        let still_open = self.groups.iter().any(|g| g.tabs.contains(&tab_idx));
        if !still_open && tab_idx < self.tabs.len() {
            self.tabs.remove(tab_idx);
            for g in &mut self.groups {
                for idx in &mut g.tabs {
                    if *idx > tab_idx {
                        *idx -= 1;
                    }
                }
            }
            if self.tabs.is_empty() {
                self.active_tab = 0;
            } else if self.active_tab >= self.tabs.len() {
                self.active_tab = self.tabs.len() - 1;
            }
        }
        self.ensure_groups();
    }
}

impl CodeCraftModel {
    pub fn ensure_terminal_session(&mut self) {
        if self.terminals.is_empty() {
            self.terminal_counter += 1;
            let id = self.terminal_counter;
            self.terminals.push(TerminalSession {
                id,
                title: format!("bash {}", id),
                pty: crate::terminal::PtyTerminal::default(),
            });
            self.active_terminal = 0;
            self.split_terminal = None;
        }
        if self.active_terminal >= self.terminals.len() {
            self.active_terminal = self.terminals.len() - 1;
        }
        if let Some(sp) = self.split_terminal {
            if sp >= self.terminals.len() || sp == self.active_terminal {
                self.split_terminal = None;
            }
        }
    }

    pub fn active_terminal_tail(&self, max_lines: usize) -> String {
        self.terminals
            .get(self.active_terminal)
            .map(|s| s.pty.recent_output(max_lines))
            .unwrap_or_default()
    }

    pub fn active_pty_mut(&mut self) -> &mut crate::terminal::PtyTerminal {
        self.ensure_terminal_session();
        let idx = self.active_terminal;
        &mut self.terminals[idx].pty
    }

    pub fn add_terminal_session(&mut self) -> usize {
        self.add_terminal_session_with_shell(None, None)
    }

    pub fn add_terminal_session_with_shell(
        &mut self,
        label: Option<&str>,
        shell_override: Option<&str>,
    ) -> usize {
        self.terminal_counter += 1;
        let id = self.terminal_counter;
        let mut pty = crate::terminal::PtyTerminal::default();
        pty.start_with_shell(self.workspace_root.as_deref(), shell_override);
        let title = label
            .map(|l| format!("{} {}", l, id))
            .unwrap_or_else(|| format!("bash {}", id));
        self.terminals.push(TerminalSession { id, title, pty });
        let idx = self.terminals.len() - 1;
        self.active_terminal = idx;
        idx
    }

    pub fn split_active_terminal(&mut self) {
        self.ensure_terminal_session();
        if self.split_terminal.is_some() {
            self.split_terminal = None;
            return;
        }
        self.terminal_counter += 1;
        let id = self.terminal_counter;
        let mut pty = crate::terminal::PtyTerminal::default();
        pty.start(self.workspace_root.as_deref());
        self.terminals.push(TerminalSession {
            id,
            title: format!("bash {}", id),
            pty,
        });
        self.split_terminal = Some(self.terminals.len() - 1);
    }


    pub fn split_active_terminal_with_shell(&mut self, label: Option<&str>, shell_override: Option<&str>) {
        self.ensure_terminal_session();
        self.terminal_counter += 1;
        let id = self.terminal_counter;
        let mut pty = crate::terminal::PtyTerminal::default();
        pty.start_with_shell(self.workspace_root.as_deref(), shell_override);
        let title = label
            .map(|l| format!("{} {}", l, id))
            .unwrap_or_else(|| format!("bash {}", id));
        self.terminals.push(TerminalSession { id, title, pty });
        self.split_terminal = Some(self.terminals.len() - 1);
    }

    pub fn close_terminal_session(&mut self, idx: usize) {
        if idx >= self.terminals.len() {
            return;
        }
        self.terminals.remove(idx);
        if let Some(sp) = self.split_terminal {
            if sp == idx {
                self.split_terminal = None;
            } else if sp > idx {
                self.split_terminal = Some(sp - 1);
            }
        }
        if self.active_terminal >= self.terminals.len() && !self.terminals.is_empty() {
            self.active_terminal = self.terminals.len() - 1;
        }
        self.ensure_terminal_session();
    }
}

#[cfg(feature = "maintainer-qa")]
pub fn open_self_test(m: &mut CodeCraftModel) {
    m.self_test_visible = true;
    m.self_test_report = Some(crate::self_test::run_full_self_test());
}

#[cfg(not(feature = "maintainer-qa"))]
pub fn open_self_test(_m: &mut CodeCraftModel) {}
