use crate::agent::{AgentRole, ToolCall};
use crate::editor::EditorTab;
use eframe::egui::TextureHandle;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum SidebarMode {
    Explorer,
    Search,
    Git,
    Debug,
    Extensions,
    Testing,
    #[allow(dead_code)]
    Extension(usize),
}

#[derive(Debug, Clone)]
pub struct ForwardedPort {
    pub port: u16,
    pub label: String,
    pub active: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StatusQuickPickMode {
    RemoteWindow,
    Launchpad,
    GoToLine,
    Indentation,
    Encoding,
    EndOfLine,
    LanguageMode,
    AiQuickMenu,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum BottomTab {
    Problems,
    Output,
    DebugConsole,
    Terminal,
    Ports,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleAgentConfig {
    pub server: String,   // "auto" oder konkrete URL
    pub provider: String, // "auto", "ollama" oder "openai"
    pub model: String,    // "auto" oder konkretes Modell
    pub auto_approve_readonly: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsConfig {
    #[serde(default = "default_discovery_urls")]
    pub discovery_urls: Vec<String>,
    pub planner: SingleAgentConfig,
    pub coder: SingleAgentConfig,
    pub reviewer: SingleAgentConfig,
}

fn default_discovery_urls() -> Vec<String> {
    vec![
        "http://127.0.0.1:11434".into(),
        "http://192.168.178.88:11434".into(),
        "http://192.168.178.90:11434".into(),
        "http://127.0.0.1:8080".into(),
    ]
}

impl Default for AgentsConfig {
    fn default() -> Self {
        let auto_cfg = || SingleAgentConfig {
            server: "auto".into(),
            provider: "auto".into(),
            model: "auto".into(),
            auto_approve_readonly: true,
        };
        Self {
            discovery_urls: default_discovery_urls(),
            planner: auto_cfg(),
            coder: auto_cfg(),
            reviewer: auto_cfg(),
        }
    }
}

impl AgentsConfig {
    pub fn load_or_default() -> Self {
        if let Ok(text) = std::fs::read_to_string("agents.json") {
            if let Ok(cfg) = serde_json::from_str::<AgentsConfig>(&text) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn for_role(&self, role: &AgentRole) -> &SingleAgentConfig {
        match role {
            AgentRole::Planner | AgentRole::Architect => &self.planner,
            AgentRole::Coder | AgentRole::Debugger | AgentRole::Tester => &self.coder,
            AgentRole::Reviewer | AgentRole::Docs => &self.reviewer,
        }
    }
}

pub struct ExtensionEntry {
    pub id: String,
    pub name: String,
    #[allow(dead_code)]
    pub badge: String,
    pub description: String,
    pub downloads: u64,
    pub installed: bool,
}

pub struct ChatMessage {
    pub role: String,
    pub text: String,
}

pub struct PendingAction {
    pub thought: String,
    pub call: ToolCall,
}

#[derive(Clone, Debug)]
pub struct EditorGroup {
    pub tabs: Vec<usize>,      // Indizes in CodeCraftModel::tabs
    pub active_tab: usize,     // Position innerhalb von self.tabs
    pub width_ratio: f32,      // Relativer Breitenanteil (Standard 1.0)
}

pub struct TerminalSession {
    pub id: usize,
    pub title: String,
    pub pty: crate::terminal::PtyTerminal,
}

#[derive(Debug, Clone)]
pub enum AgentEvent {
    StageReply {
        role_label: String,
        model_used: String,
        text: String,
        is_final: bool,
    },
    Status(String),
    Error(String),
}

pub struct CodeCraftModel {
    pub available_models: Vec<String>,
    pub strings: crate::i18n::Strings,
    pub show_settings: bool,
    pub settings_search: String,
    pub settings_category: usize,
    pub tabs: Vec<EditorTab>,
    pub active_tab: usize,
    #[allow(dead_code)]
    pub split_tab: Option<usize>,
    pub live_server: Option<(std::process::Child, u16)>,
    pub command_center_query: String,
    pub command_center_open: bool,
    pub nav_history: Vec<usize>,
    pub nav_pos: usize,
    pub agent_window_open: bool,
    pub agent_window_prompt: String,
    pub groups: Vec<EditorGroup>,
    pub active_group: usize,
    pub show_welcome_tab: bool,
    pub welcome_active: bool,
    pub welcome_page: u8, // 0 = Übersicht, 1 = Erste Schritte, 2 = Grundlagen, 3 = Lokale KI
    pub fs_dialog_mode: u8,
    pub fs_dialog_target: Option<PathBuf>,
    pub fs_dialog_input: String,
    pub untitled_counter: usize,
    pub workspace_root: Option<PathBuf>,
    pub explorer_files: Vec<PathBuf>,

    pub icon_tex: Option<TextureHandle>,
    pub logo_tex: Option<TextureHandle>,
    pub textures_loaded: bool,

    pub show_left_sidebar: bool,
    pub show_right_chat: bool,
    pub show_bottom_panel: bool,
    pub bottom_panel_height: f32,
    pub sidebar_mode: SidebarMode,
    pub bottom_tab: BottomTab,
    pub word_wrap: bool,
    pub disabled_breakpoints: std::collections::HashMap<PathBuf, std::collections::BTreeSet<usize>>,
    pub last_edit_location: Option<(usize, usize)>,
    pub html_preview_mode: u8, // 0=Code, 1=Split, 2=Vorschau
    pub show_find_bar: bool,
    pub show_about: bool,
    pub pending_close_tab: Option<usize>,
    pub find_query: String,
    pub replace_query: String,
    pub show_goto_line: bool,
    pub goto_line_input: String,
    pub ac_selected: usize,
    pub undo_stack: Vec<String>,
    pub redo_stack: Vec<String>,
    pub image_tex_cache: std::collections::HashMap<PathBuf, egui::TextureHandle>,
    pub auto_save: bool,

    pub extensions: Vec<ExtensionEntry>,
    pub ext_search_query: String,
    pub ext_search_rx: Option<Receiver<Result<Vec<ExtensionEntry>, String>>>,
    pub ext_searching: bool,
    pub ext_search_error: Option<String>,
    pub ext_initial_loaded: bool,

    pub show_palette: bool,
    pub palette_query: String,
    #[allow(dead_code)]
    pub sidebar_search: String,
    #[allow(dead_code)]
    pub show_outline: bool,
    #[allow(dead_code)]
    pub show_timeline: bool,

    pub agents_config: AgentsConfig,
    pub active_role: AgentRole,
    pub active_roles: Vec<AgentRole>,
    pub focus_chat_input: bool,
    pub active_endpoint_info: String,
    pub chat_input: String,
    pub chat_history: Vec<ChatMessage>,
    pub pending_action: Option<PendingAction>,
    pub agent_rx: Option<Receiver<AgentEvent>>,
    pub agent_pipeline_mode: bool,
    pub agent_busy: bool,
    pub auto_pilot: bool,
    pub agent_mode: u8,
    pub workflow_stage: u8, // 0=Idle, 1=Planner, 2=Coder, 3=Reviewer, 4=Fertig

    pub terminal_input: String,
    pub terminal_lines: Vec<String>,
    pub terminals: Vec<TerminalSession>,
    pub active_terminal: usize,
    pub split_terminal: Option<usize>,
    pub terminal_counter: usize,
    pub default_shell_profile: String,
    pub last_terminal_command: String,
    pub status_indent_spaces: u8,
    pub status_use_tabs: bool,
    pub status_crlf: bool,
    pub status_encoding: String,
    pub status_language_override: Option<String>,
    pub status_auto_import: bool,
    pub status_type_check: String,
    pub status_autocomplete: bool,
    pub autocomplete_selected: usize,
    pub autocomplete_dismissed_prefix: String,
    pub editor_cursor_line: usize,
    pub editor_cursor_col: usize,
    pub quick_open_visible: bool,
    pub quick_open_query: String,
    pub quick_open_selected: usize,
    pub project_search_visible: bool,
    pub project_search_query: String,
    pub project_search_last_query: String,
    pub project_search_results: Vec<(std::path::PathBuf, usize, String)>,
    pub pending_jump: Option<(std::path::PathBuf, usize, usize)>,
pub ui_zoom_level: i32,
    pub quick_pick_mode: Option<StatusQuickPickMode>,
    pub quick_pick_query: String,
    pub quick_pick_selected: usize,
    pub notifications: Vec<(String, String)>,
    pub notifications_dnd: bool,
    pub notifications_open: bool,
    pub last_logged_status: String,
    pub lsp: crate::lsp::LspClient,
    pub git: crate::git::GitState,
    pub search: crate::search::SearchState,
    pub debug: crate::debug::DebugState,
    pub testing: crate::testing::TestingState,
    pub active_ext_detail: Option<String>,
    pub show_new_ext_dialog: bool,
    pub new_ext_id: String,
    pub new_ext_name: String,
    pub new_ext_kind: String,
    pub new_ext_desc: String,
    pub loaded_snippets: Vec<(String, String, String)>,
    pub custom_bg_editor: Option<(u8, u8, u8)>,
    pub custom_fg_editor: Option<(u8, u8, u8)>,
    pub show_docs_menu: bool,
    pub forwarded_ports: Vec<ForwardedPort>,
    pub show_port_dialog: bool,
    pub new_port_input: String,
    pub new_port_label: String,
    #[allow(dead_code)]
    pub show_sessions_list: bool,
    pub llm_profiles: Vec<crate::llm::LlmProviderProfile>,
    pub active_llm_profile: usize,
    pub attach_active_tab: bool,
    pub show_api_dialog: bool,
    pub api_dialog_tab: u8,
    pub selected_api_idx: usize,
    pub api_test_status: String,
    pub pull_model_input: String,
    pub term_rx: Option<std::sync::mpsc::Receiver<String>>,
    pub install_suggestion: Option<crate::installer::InstallSuggestion>,

    pub status_message: String,
}

impl Default for CodeCraftModel {
    fn default() -> Self {
        let agents_config = AgentsConfig::load_or_default();
        Self {
            available_models: Vec::new(),
            strings: crate::i18n::Strings::load_or_default(),
            show_settings: false,
            settings_search: String::new(),
            settings_category: 0,
            tabs: Vec::new(),
            active_tab: 0,
            split_tab: None,
            live_server: None,
            command_center_query: String::new(),
            command_center_open: false,
            nav_history: Vec::new(),
            nav_pos: 0,
            agent_window_open: false,
            agent_window_prompt: String::new(),
            groups: vec![EditorGroup {
                tabs: vec![],
                active_tab: 0,
                width_ratio: 1.0,
            }],
            active_group: 0,
            show_welcome_tab: true,
            welcome_active: true,
            welcome_page: 0,
            fs_dialog_mode: 0,
            fs_dialog_target: None,
            fs_dialog_input: String::new(),
            untitled_counter: 0,
            workspace_root: None,
            explorer_files: Vec::new(),
            icon_tex: None,
            logo_tex: None,
            textures_loaded: false,
            show_left_sidebar: true,
            show_right_chat: true,
            show_bottom_panel: false,
            bottom_panel_height: 200.0,
            sidebar_mode: SidebarMode::Explorer,
            bottom_tab: BottomTab::Terminal,
            word_wrap: false,
            disabled_breakpoints: std::collections::HashMap::new(),
            last_edit_location: None,
            html_preview_mode: 0,
            show_find_bar: false,
            show_about: false,
            pending_close_tab: None,
            find_query: String::new(),
            replace_query: String::new(),
            show_goto_line: false,
            goto_line_input: String::new(),
            ac_selected: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            image_tex_cache: std::collections::HashMap::new(),
            auto_save: false,
            extensions: vec![
                ExtensionEntry {
                    id: "continue.continue".into(),
                    name: "Continue".into(),
                    badge: "CN".into(),
                    description: "Open-Source KI-Coding-Assistent (lokal & Ollama).".into(),
                    downloads: 0,
                    installed: false,
                },
                ExtensionEntry {
                    id: "eamodio.gitlens".into(),
                    name: "GitLens".into(),
                    badge: "GL".into(),
                    description: "Erweiterte Git-Blame-, History- & Repo-Werkzeuge.".into(),
                    downloads: 0,
                    installed: false,
                },
            ],
            ext_search_query: "@popular".into(),
            ext_search_rx: None,
            ext_searching: false,
            ext_search_error: None,
            ext_initial_loaded: false,
            show_palette: false,
            palette_query: String::new(),
            sidebar_search: String::new(),
            show_outline: false,
            show_timeline: false,
            agents_config,
            active_role: AgentRole::Coder,
            active_roles: vec![AgentRole::Coder],
            focus_chat_input: false,
            active_endpoint_info: "Auto-discovery active".into(),
            chat_input: String::new(),
            chat_history: vec![ChatMessage {
                role: "System".into(),
                text: "Auto-discovery active: CodeCraft automatically finds reachable Ollama/Bonsai servers and models.".into(),
            }],
            pending_action: None,
            agent_rx: None,
            agent_pipeline_mode: false,
            agent_busy: false,
            auto_pilot: true,
            workflow_stage: 0,
            terminal_input: String::new(),
            terminals: vec![TerminalSession {
                id: 1,
                title: "bash 1".to_string(),
                pty: crate::terminal::PtyTerminal::default(),
            }],
            active_terminal: 0,
            split_terminal: None,
            terminal_counter: 1,
            default_shell_profile: "bash".to_string(),
            last_terminal_command: String::new(),
            status_indent_spaces: 4,
            status_use_tabs: false,
            status_crlf: false,
            status_encoding: "UTF-8".to_string(),
            status_language_override: None,
            status_auto_import: false,
            status_type_check: "strict".to_string(),
            status_autocomplete: true,
            autocomplete_selected: 0,
            autocomplete_dismissed_prefix: String::new(),
            editor_cursor_line: 1,
            editor_cursor_col: 1,
            quick_open_visible: false,
            quick_open_query: String::new(),
            quick_open_selected: 0,
            project_search_visible: false,
            project_search_query: String::new(),
            project_search_last_query: String::new(),
            project_search_results: Vec::new(),
            pending_jump: None,
ui_zoom_level: 0,
            quick_pick_mode: None,
            quick_pick_query: String::new(),
            quick_pick_selected: 0,
            notifications: Vec::new(),
            notifications_dnd: false,
            notifications_open: false,
            last_logged_status: String::new(),
            lsp: crate::lsp::LspClient::default(),
            git: crate::git::GitState::default(),
            search: crate::search::SearchState::default(),
            debug: crate::debug::DebugState::default(),
            testing: crate::testing::TestingState::default(),
            active_ext_detail: None,
            show_new_ext_dialog: false,
            new_ext_id: String::new(),
            new_ext_name: String::new(),
            new_ext_kind: "snippet".into(),
            new_ext_desc: String::new(),
            loaded_snippets: Vec::new(),
            custom_bg_editor: None,
            custom_fg_editor: None,
            show_docs_menu: false,
            forwarded_ports: Vec::new(),
            show_port_dialog: false,
            new_port_input: String::new(),
            new_port_label: String::new(),
            show_sessions_list: false,
            llm_profiles: crate::llm::load_profiles(),
            active_llm_profile: 0,
            attach_active_tab: true,
            show_api_dialog: false,
            agent_mode: 1,
            api_dialog_tab: 0,
            selected_api_idx: 0,
            api_test_status: String::new(),
            pull_model_input: String::new(),
            term_rx: None,
            install_suggestion: None,
            terminal_lines: vec![
                "CodeCraft Integrated Terminal (MVC / Auto-Discovery)".into(),
                "Tool-Ausgaben der Agenten erscheinen ebenfalls hier.".into(),
            ],
            status_message: "Launchpad".into(),
        }
    }
}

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

