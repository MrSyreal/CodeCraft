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

`v0.2.0` · Created by **René Wallburg (MrSyreal)** · [GitHub](https://github.com/MrSyreal/CodeCraft) · [Releases](https://github.com/MrSyreal/CodeCraft/releases)

</div>

---

## Features

### Editor & Workspace

- **Pure Rust / `egui` UI** — Multi-tab editor with syntax highlighting (`syntect`), rope-based text buffers (`ropey`), built-in image preview, and **Live Web Preview** (HTML, CSS, JS, PHP, SVG).
- **Split Editor & Multi-Group Layout** — Multi-group editing with resizable dividers and independent syntax highlighting.
- **Inline AI Edit (`Ctrl+K`)** — Edit selected code or the current line directly in place with preview and `Ctrl+Z` undo support.
- **Interactive Gutter** — Clickable breakpoints, current line indicator, LSP diagnostic markers with hover tooltips, and per-line Git diff indicators (`git diff -U0`).
- **Explorer, Search & Command Palette** — Workspace folder tree with context menu actions (create, rename, open, move), global search across open files or the workspace, command palette, and keyboard shortcuts overview.
- **Themes, Profiles & Snippets** — Built-in themes (*CodeCraft Dark*, *Midnight Blue*, *High Contrast*, *Light*), switchable layout density (*Default* / *Compact*), workspace profiles (*Default*, *Focus*, *AI-First*), custom user snippets (`~/.config/codecraft/snippets.json`), and JSON settings export/import.
- **Auto-Save & Undo/Redo** — Built-in undo/redo stacks, toggleable auto-save, auto-closing brackets, and persistent UI settings.

### LSP, DAP, Git & Integrated Terminal

- **LSP Power-Ups** — Live `publishDiagnostics` polling with a clickable Problems panel, format-on-save, rename (`F2`), references (`Shift+F12`), and code actions (`Ctrl+.`).
- **Native DAP Client** — Debugger integration for `gdb`, `lldb`, and `debugpy`.
- **Built-in Git Integration** — Branch switcher & creation, stash push/pop, staging/unstaging, side-by-side & unified diff viewer, per-hunk staging, commit, sync, and repository cloning directly from the sidebar.
- **Real PTY Terminal** — Integrated shell in the resizable bottom panel alongside Problems, Output, Debug Console, and Ports tabs.

### Local & Multi-Provider AI Agents

- **Agent Chat Panel** — Built-in chat with persistent per-workspace chat sessions, a history switcher, `@<path>` file context via right-click, slash commands, and three operating modes:
  - **Ask (Safe):** Analyzes code and suggests changes without modifying files or running commands.
  - **Smart (Semi-Automatic):** Runs reads/searches automatically and asks before writing files or executing commands.
  - **Auto (Fully Automatic):** Autonomous Planner, Coder, and Reviewer workflow with tool calls.
- **Local AI (Ollama)** — Automatic detection of local Ollama installation/server status, async background model pulling (e.g. `qwen2.5-coder:7b`, `llama3:latest`), and support for remote Ollama endpoints on your LAN.
- **Cloud Presets & Custom Providers** — Quick presets for OpenRouter, Gemini, OpenAI, and Anthropic, stored locally in `~/.config/codecraft/providers.json`.

### Diagnostics, Extensions & Localization

- **System Diagnostics (CodeCraft Doctor)** — Checks local toolchains, LSP servers (`rust-analyzer`, `pyright`, `clangd`), and configured AI endpoints.
- **Read-Only Self-Test (`--self-test` / `Ctrl+Alt+T`)** — Built-in diagnostic check (`PASS` / `WARN` / `FAIL`, optional `--json` output) for end users without automatic code changes, AI self-optimizers, or proposal sharing.
- **In-App Update Check** — Non-blocking SemVer update check against GitHub Releases (`Help -> Check for Updates...`).
- **Local Extensions** — Search/filter extensions in the sidebar and scaffold local plugins under `~/.codecraft/extensions/<id>/` (including `package.json`, `README.md`, `theme.json`, and `snippets.json`).
- **Bilingual UI (i18n)** — Instant runtime switching between **English** and **German** via `src/i18n.rs` with no restart required.
- **Welcome Page & Walkthroughs** — Interactive onboarding covering workspace setup, local AI configuration, and agent modes.

---

## Architecture

| Path | Description |
| :--- | :--- |
| `src/main.rs` | Application entry point & CLI flags (`--self-test`, `--json`) |
| `src/model/` | Shared IDE state, types, defaults & methods |
| `src/controller/` | Actions, commands, profiles, agent runtime & backend logic |
| `src/lsp/` | LSP client, protocol & actions (`F2`, `Shift+F12`, `Ctrl+.`) |
| `src/dap.rs` | Native Debug Adapter Protocol client |
| `src/git.rs` | Git status, branches, stash, diff parser & hunk staging |
| `src/chat_sessions.rs` | Persistent per-workspace chat session storage |
| `src/updater.rs` | Non-blocking GitHub Releases SemVer update checker |
| `src/self_test/` | Read-only diagnostic self-test suite & results UI |
| `src/i18n.rs` | Bilingual localization (English / German) |
| `src/view.rs` | Top-level UI orchestrator |
| `src/ui/editor/` | Multi-group editor, tabs, web preview & `Ctrl+K` inline edit |
| `src/ui/chat/` | Agent chat header, composer & message rendering |
| `src/ui/sidebar/` | Explorer, search, Git, debug & extensions |
| `src/ui/settings/` | Settings UI (language, editor, workbench, accessibility) |
| `src/ui/dialogs/` | Modals, Doctor, provider presets, docs & plugin scaffolding |
| `src/ui/menus/` | Top menu bar, quick pick & help actions |
| `src/ui/bottom_panel/` | Resizable bottom panel (Terminal, Problems, Output, Ports) |
| `src/ui/status_bar/` | Bottom status bar |
| `src/ui/welcome.rs` | Welcome page & interactive walkthroughs |

---

## Local Configuration

| Path | Purpose |
| :--- | :--- |
| `~/.config/codecraft/providers.json` | Saved cloud presets, API keys & custom LLM endpoints |
| `~/.config/codecraft/snippets.json` | Custom user code snippets |
| `~/.codecraft/extensions/<id>/` | Local plugin scaffolds (`package.json`, `README.md`, `theme.json`, `snippets.json`) |

---

## Installation (Pre-built Releases)

Download the latest Linux (`.deb`, `.tar.gz`) or Windows (`.zip`) package from [GitHub Releases](https://github.com/MrSyreal/CodeCraft/releases) and verify the checksum before installing:

```bash
# Verify integrity
sha256sum -c SHA256SUMS.txt

# Debian / Ubuntu (.deb)
sudo dpkg -i codecraft_0.2.0_amd64.deb
```

---

## Build from Source

On Debian/Ubuntu, install the required GUI libraries first:

```bash
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev pkg-config

# Public read-only build & run
cargo run --no-default-features

# Optimized release build
cargo build --release --no-default-features

# Run read-only self-test (CLI / JSON)
cargo run --no-default-features -- --self-test
cargo run --no-default-features -- --self-test --json
```

---

## License

Dual-licensed under **MIT** OR **Apache-2.0**.

Created by **René Wallburg (MrSyreal)**
