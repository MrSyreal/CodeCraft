```text
  ____          _       ____            __ _   
 / ___|___   __| | ___ / ___|_ __ __ _ / _| |_ 
| |   / _ \ / _` |/ _ \ |   | '__/ _` | |_| __|
| |__| (_) | (_| |  __/ |___| | | (_| |  _| |_ 
 \____\___/ \__,_|\___|\____|_|  \__,_|_|  \__|

  Native Rust IDE
  Version: v0.1.0 (MVP)
  Author:  René Wallburg (MrSyreal)
  GitHub:  [https://github.com/MrSyreal/CodeCraft](https://github.com/MrSyreal/CodeCraft)
CodeCraft
A fast, native, pure-Rust code editor & IDE built with egui — no Electron, local-first, and bilingual (English / German).
Features
Pure Rust / egui UI: Multi-tab editor with syntax highlighting (syntect), rope-based buffers (ropey), and built-in image preview.
Split Editor & Workspace: Side-by-side editing of two files with independent syntax highlighting, workspace folder explorer, search, and extensions support.
Interactive Gutter: Clickable breakpoints, current line indicator, LSP diagnostic markers with hover tooltips, and per-line Git diff indicators (git diff -U0).
LSP, Git & PTY Terminal: Live publishDiagnostics polling in a clickable Problems panel, built-in Git staging/diff/commit/sync, and an integrated real PTY terminal in the bottom panel.
Local & Multi-Provider AI Agents: Built-in chat panel with Ask, Smart, and Auto modes (Planner / Coder / Reviewer). Automatic local Ollama detection & model pulling, plus support for remote Ollama endpoints, OpenRouter, OpenAI, Anthropic, and Gemini (~/.config/codecraft/providers.json).
Bilingual UI (i18n): Instant runtime switching between English and German via src/i18n.rs with no restart required.
Auto-Save & Undo/Redo: Built-in undo/redo stacks, toggleable auto-save, and persistent UI settings.
Architecture
src/
├── main.rs            # Application entry point
├── model.rs           # Shared IDE state & data structures
├── controller.rs      # Actions, commands & backend logic
├── i18n.rs            # Bilingual localization (English / German)
├── view.rs            # Lean UI orchestrator
└── ui/
    ├── activity_bar.rs  # Left icon bar
    ├── bottom_panel.rs  # Terminal, Problems, Output & Ports
    ├── chat.rs          # AI agent chat panel
    ├── dialogs.rs       # Modals, presets & plugin scaffolding
    ├── editor.rs        # Central code editor & image viewer
    ├── menus.rs         # Top menu bar & layout controls
    ├── mod.rs           # Module exports
    ├── settings.rs      # Settings UI
    ├── sidebar.rs       # Explorer, Search, Git & Extensions
    ├── status_bar.rs    # Bottom status bar
    └── welcome.rs       # Welcome page & interactive walkthroughs
Quick Start
cargo run --release
License
Dual-licensed under MIT OR Apache-2.0.
Created by René Wallburg (MrSyreal)
