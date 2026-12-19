<div align="center">

```text
╭─────────────────────────────────────────────────────────╮
│  ____          _       ____            __ _             │
│ / ___|___   __| | ___ / ___|_ __ __ _ / _| |_           │
│| |   / _ \ / _` |/ _ \ |   | '__/ _` | |_| __|          │
│| |__| (_) | (_| |  __/ |___| | | (_| |  _| |_           │
│ \____\___/ \__,_|\___|\____|_|  \__,_|_|  \__|          │
│                                                         │
│         [ Native Rust IDE · egui · Local-First ]        │
╰─────────────────────────────────────────────────────────╯
```

**A fast, native, pure-Rust code editor & IDE built with `egui`.**  
No Electron · Local-first · Bilingual (English / German)

`v0.1.0 (MVP)` · Created by **René Wallburg (MrSyreal)** · [GitHub](https://github.com/MrSyreal/CodeCraft)

</div>

---

## Features

### Editor & Workspace

- **Pure Rust / `egui` UI** — Multi-tab editor with syntax highlighting (`syntect`), rope-based text buffers (`ropey`), and built-in image preview.
- **Split Editor** — Side-by-side editing of two files with independent syntax highlighting.
- **Interactive Gutter** — Clickable breakpoints, current line indicator, LSP diagnostic markers with hover tooltips, and per-line Git diff indicators (`git diff -U0`).
- **Explorer & Search** — Workspace folder tree with context menu actions (create file/folder, rename, open, move), plus global search across open files or the entire workspace.
- **Auto-Save & Undo/Redo** — Built-in undo/redo stacks, toggleable auto-save, auto-closing brackets, and persistent UI settings.

### LSP, Git & Integrated Terminal

- **LSP Diagnostics** — Live `publishDiagnostics` polling with a clickable Problems panel.
- **Built-in Git Integration** — Staging, diff view, commit, sync, and repository cloning directly from the sidebar.
- **Real PTY Terminal** — Integrated shell in the resizable bottom panel alongside Problems, Output, and Ports tabs.

### Local & Multi-Provider AI Agents

- **Agent Chat Panel** — Built-in chat with three operating modes:
  - **Ask (Safe):** Analyzes code and suggests changes without modifying files or running commands.
  - **Smart (Semi-Automatic):** Runs reads/searches automatically and asks before writing files or executing commands.
  - **Auto (Fully Automatic):** Autonomous Planner, Coder, and Reviewer workflow with tool calls.
- **Local AI (Ollama)** — Automatic detection of local Ollama installation/server status, async background model pulling (e.g. `qwen2.5-coder:7b`, `llama3:latest`), and support for remote Ollama endpoints on your LAN.
- **Cloud Presets & Custom Providers** — Quick presets for OpenRouter, Gemini, OpenAI, and Anthropic, stored locally in `~/.config/codecraft/providers.json`.

### Extensions, Localization & Onboarding

- **Local Extensions** — Search/filter extensions in the sidebar and scaffold local plugins under `~/.codecraft/extensions/<id>/` (including `package.json` and `README.md`).
- **Bilingual UI (i18n)** — Instant runtime switching between **English** and **German** via `src/i18n.rs` with no restart required.
- **Welcome Page & Walkthroughs** — Interactive onboarding covering workspace setup, local AI configuration, and agent modes.

---

## Architecture

| Path | Description |
| :--- | :--- |
| `src/main.rs` | Application entry point |
| `src/model.rs` | Shared IDE state & data structures |
| `src/controller.rs` | Actions, commands & backend logic |
| `src/i18n.rs` | Bilingual localization (English / German) |
| `src/view.rs` | Lean UI orchestrator |
| `src/ui/activity_bar.rs` | Left icon bar |
| `src/ui/bottom_panel.rs` | Resizable bottom panel (Terminal, Problems, Output, Ports) |
| `src/ui/chat.rs` | AI agent chat panel |
| `src/ui/dialogs.rs` | Modals, provider presets & plugin scaffolding |
| `src/ui/editor.rs` | Central code editor, split view & image preview |
| `src/ui/menus.rs` | Top menu bar & layout controls |
| `src/ui/mod.rs` | Module exports |
| `src/ui/settings.rs` | Settings UI (language, editor, accessibility) |
| `src/ui/sidebar.rs` | Explorer, file tree, Search, Git & Extensions |
| `src/ui/status_bar.rs` | Bottom status bar |
| `src/ui/welcome.rs` | Welcome page & interactive walkthroughs |

---

## Local Configuration

| Path | Purpose |
| :--- | :--- |
| `~/.config/codecraft/providers.json` | Saved cloud presets, API keys & custom LLM endpoints |
| `~/.codecraft/extensions/<id>/` | Local plugin scaffolds (`package.json`, `README.md`) |

---

## Quick Start

```bash
# Development build & run
cargo run

# Optimized release build & run
cargo run --release
```

---

## License

Dual-licensed under **MIT** OR **Apache-2.0**.

Created by **René Wallburg (MrSyreal)**
