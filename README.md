<div align="center">

# CodeCraft

**A fast, native, pure-Rust code editor & IDE built with `egui`.**  
No Electron · Local-first · Bilingual (English / German)

`v0.1.0 (MVP)` · Created by **René Wallburg (MrSyreal)**

</div>

---

## Features

- **Pure Rust / `egui` UI** — Multi-tab editor with syntax highlighting (`syntect`), rope-based buffers (`ropey`), and built-in image preview.
- **Split Editor & Workspace** — Side-by-side editing of two files with independent syntax highlighting, workspace explorer, search, and extensions support.
- **Interactive Gutter** — Clickable breakpoints, current line indicator, LSP diagnostic markers with hover tooltips, and per-line Git diff indicators (`git diff -U0`).
- **LSP, Git & PTY Terminal** — Live `publishDiagnostics` polling in a clickable Problems panel, built-in Git staging/diff/commit/sync, and an integrated real PTY terminal in the bottom panel.
- **Local & Multi-Provider AI Agents** — Built-in chat panel with Ask, Smart, and Auto modes (Planner / Coder / Reviewer). Automatic local Ollama detection & model pulling, plus support for remote Ollama endpoints, OpenRouter, OpenAI, Anthropic, and Gemini (`~/.config/codecraft/providers.json`).
- **Bilingual UI (i18n)** — Instant runtime switching between English and German via `src/i18n.rs` with no restart required.
- **Auto-Save & Undo/Redo** — Built-in undo/redo stacks, toggleable auto-save, and persistent UI settings.

## Architecture

| Path | Description |
| --- | --- |
| `src/main.rs` | Application entry point |
| `src/model.rs` | Shared IDE state & data structures |
| `src/controller.rs` | Actions, commands & backend logic |
| `src/i18n.rs` | Bilingual localization (English / German) |
| `src/view.rs` | Lean UI orchestrator |
| `src/ui/activity_bar.rs` | Left icon bar |
| `src/ui/bottom_panel.rs` | Terminal, Problems, Output & Ports |
| `src/ui/chat.rs` | AI agent chat panel |
| `src/ui/dialogs.rs` | Modals, presets & plugin scaffolding |
| `src/ui/editor.rs` | Central code editor & image viewer |
| `src/ui/menus.rs` | Top menu bar & layout controls |
| `src/ui/mod.rs` | Module exports |
| `src/ui/settings.rs` | Settings UI |
| `src/ui/sidebar.rs` | Explorer, Search, Git & Extensions |
| `src/ui/status_bar.rs` | Bottom status bar |
| `src/ui/welcome.rs` | Welcome page & interactive walkthroughs |

## Quick Start

```bash
cargo run --release
License
Dual-licensed under MIT OR Apache-2.0.
Created by René Wallburg (MrSyreal)
