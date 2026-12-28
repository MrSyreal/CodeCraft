use crate::agent::{AgentRole, ToolCall};
use serde::{Deserialize, Serialize};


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
    References,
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
        #[cfg(feature = "maintainer-qa")]
        "http://192.168.178.88:11434".into(),
        #[cfg(feature = "maintainer-qa")]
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

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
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
    TokenDelta {
        role_label: String,
        model_used: String,
        chunk: String,
    },
    StageReply {
        role_label: String,
        model_used: String,
        text: String,
        is_final: bool,
    },
    Status(String),
    Error(String),
}


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogoColorMode {
    Original,
    Accent,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemePreset {
    Dark,
    Midnight,
    HighContrast,
    Light,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayoutDensity {
    Default,
    Compact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProfilePreset {
    Default,
    Focus,
    AiFirst,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomThemeColors {
    pub bg_chrome: [u8; 3],
    pub bg_editor: [u8; 3],
    pub bg_input: [u8; 3],
    pub border: [u8; 3],
    pub hover_bg: [u8; 3],
    pub text_bright: [u8; 3],
    pub text_muted: [u8; 3],
    pub accent: [u8; 3],
    pub is_light: bool,
}

impl Default for CustomThemeColors {
    fn default() -> Self {
        Self {
            bg_chrome: [24, 24, 24],
            bg_editor: [31, 31, 31],
            bg_input: [42, 42, 42],
            border: [43, 43, 43],
            hover_bg: [42, 42, 45],
            text_bright: [204, 204, 204],
            text_muted: [157, 157, 157],
            accent: [0, 120, 212],
            is_light: false,
        }
    }
}
