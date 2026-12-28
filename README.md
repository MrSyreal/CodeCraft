<div align="center">

# CodeCraft

### Native Rust IDE · egui · Local-First

**A fast, native code editor and IDE — built completely in Rust with `egui`.**

No Electron · Local-first · Bilingual (English/German)

[![Version](https://img.shields.io/badge/version-0.2.2-blue.svg)](https://github.com/MrSyreal/CodeCraft/releases)
[![Rust](https://img.shields.io/badge/Rust-native-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui-478cbf.svg)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green.svg)](#-license)

[Features](#-features) · [Architecture](#-architecture) · [Installation](#-installation) · [Build](#-building-from-source) · [Configuration](#%EF%B8%8F-configuration-paths)

**Version 0.2.2** · Created by [René Wallburg (MrSyreal)](https://github.com/MrSyreal) · [Releases](https://github.com/MrSyreal/CodeCraft/releases)

</div>

> [!NOTE]
> CodeCraft combines a native desktop UI, LSP, DAP, Git, a real PTY terminal, and local as well as cloud AI agents in a single Rust application.

## ✨ Features

### 📝 Editor & Workspace

- **Native Rust / egui UI** — Multi-tab editor with `syntect` syntax highlighting, `ropey` text buffers, built-in image preview, and live web preview for HTML, CSS, JavaScript, PHP, and SVG.
- **Split Editor & Multi-Group Layout** — Multiple editor groups with resizable dividers and independent syntax highlighting.
- **Inline AI Edit (`Ctrl+K`)** — Edit selected code or the current line in place, including preview and undo support via `Ctrl+Z`.
- **Interactive Gutter, 3-Way Merge & Conflict Resolution** — Clickable breakpoints with conditions and hit counts, current-line highlight, LSP diagnostic markers with tooltips, line-level Git diffs via `git diff -U0`, 3-way merge view, and conflict resolution for *Current*, *Incoming*, or *Both*.
- **Explorer, Search & Command Palette** — Workspace file tree with create, rename, open, and move actions; global search across open files or the workspace; `.gitignore`-aware repository mapping with scan, ignore, and time budgets; command palette and shortcut reference.
- **Themes, Profiles & Snippets** — Built-in themes (*CodeCraft Dark*, *Midnight Blue*, *High Contrast*, *Light*), layout densities (*Default*, *Compact*), workspace profiles (*Default*, *Focus*, *AI-First*), custom snippets under `~/.config/codecraft/snippets.json`, and JSON settings export/import.
- **Auto-Save & Undo/Redo** — Integrated undo/redo stacks, toggleable auto-save, automatic bracket pairing, and persistent UI settings.

### 🧩 LSP, DAP, Git & Integrated Terminal

- **LSP Power-Ups, Auto-Recovery & Remote SSH** — Live `publishDiagnostics` with a clickable Problems panel, format-on-save, rename (`F2`), references (`Shift+F12`), code actions (`Ctrl+.`), restart/recovery logic, and remote SSH LSP over `stdio`.
- **Native DAP Client** — Debugger presets for `codelldb`, `debugpy`, `delve`, `gdb`, and `lldb`, including conditional breakpoints, hit conditions, and variable/watch inspection.
- **Integrated Git Workflows & History** — Branch switching and creation, stash push/pop, staging and unstaging, side-by-side and unified diffs, hunk staging, Git history (including reflog and cherry-pick), commits, sync, and repository cloning from the sidebar.
- **Real PTY Terminal & Test Tree** — Integrated shell in the resizable bottom panel alongside *Problems*, *Output*, *Debug Console*, and *Ports*, plus a modular test explorer tree.

### 🤖 Local & Multi-Provider AI Agents

- **Agent Chat Panel** — Persistent per-workspace chat sessions, history selection, `@<path>` file context via right-click, slash commands, auto model routing, and multi-stage pipelines.
- **Local AI with Ollama / Bonsai** — Automatic discovery of local servers and models, async model loading, and support for remote LAN endpoints.
- **Cloud Presets & Custom Providers** — Quick setups for OpenRouter, Gemini, OpenAI, and Anthropic; local storage in `~/.config/codecraft/providers.json`.

| Mode | Behavior |
|---|---|
| **Ask (Safe)** | Analyzes code and proposes changes without modifying files or running commands. |
| **Smart (Semi-Automatic)** | Runs read and search operations automatically and asks before file edits or commands. |
| **Auto (Fully Automatic)** | Autonomous planner, coder, and reviewer workflow with tool calls, capability gates (*Small*, *Medium*, *Large*), context budgets, and write limits. |

### 🛡️ Security, Diagnostics, Extensions & Localization

- **Sandbox & Trust Gate** — Isolation via `bwrap` with `--unshare-net`, read-only mounts, persistent workspace trust store (`/trust`, `/untrust`, status bar badge), and manifest signature verification via `CODECRAFT_RELEASE_PUBKEY_HEX`.
- **CodeCraft Doctor** — Checks local toolchains, LSP servers such as `rust-analyzer`, `pyright`, and `clangd`, and configured AI endpoints.
- **In-App Update Checks** — Non-blocking SemVer check against GitHub Releases under *Help → Check for Updates...*.
- **Local Extensions** — Search and filter extensions in the sidebar; scaffold local plugins under `~/.codecraft/extensions/<id>/`.
- **Bilingual UI** — Instant switching between English and German via `assets/locales/` and `src/i18n.rs` without restarting.
- **Welcome Page & Walkthroughs** — Interactive onboarding for workspace setup, local AI configuration, and agent modes.

## 🏗️ Architecture

<details>
<summary><strong>Show project structure</strong></summary>

| Path | Description |
|---|---|
| `src/main.rs` | Entry point and CLI flags |
| `src/model/` | Shared IDE state, types, defaults, and methods |
| `src/controller/` | Actions, commands, profiles, agent runtime, and backend logic |
| `src/lsp/` | LSP client, protocol, remote SSH LSP (`remote.rs`), and actions (`F2`, `Shift+F12`, `Ctrl+.`) |
| `src/dap/` | Native Debug Adapter Protocol client and presets (`presets.rs`) |
| `src/git/` | Git status, branches, stash, diff parser, hunk staging, history (`history.rs`), and merge (`merge.rs`) |
| `src/sandbox/` | Sandbox isolation and persistent workspace trust store |
| `src/sync/` | Manifest synchronization and signature verification |
| `src/workspace_tools/` | Repository map plus budgeted, ignore-aware scans (`ignore_budget.rs`) |
| `src/chat_sessions.rs` | Persistent per-workspace chat sessions |
| `src/updater.rs` | Non-blocking SemVer update check against GitHub Releases |
| `src/i18n.rs` | Bilingual localization |
| `src/view.rs` | Top-level UI orchestrator |
| `src/ui/activity_bar.rs` | Left activity bar |
| `src/ui/editor/` | Multi-group editor, tabs, merge view (`merge_view.rs`), web preview, image viewer, and `Ctrl+K` inline edit |
| `src/ui/chat/` | Agent chat header, composer, and message rendering |
| `src/ui/sidebar/` | Explorer, search, Git, Git history (`git_history.rs`), debugging, and extensions |
| `src/ui/settings/` | Settings for language, editor, workbench, and accessibility |
| `src/ui/dialogs/` | Modal dialogs, Doctor, provider presets, docs, and plugin scaffolding |
| `src/ui/menus/` | Main menu, quick pick, and help actions |
| `src/ui/bottom_panel/` | Resizable panel for terminal, problems, output, references (`references_tab.rs`), and ports |
| `src/ui/status_bar/` | Bottom status bar |
| `src/ui/welcome.rs` | Welcome page and interactive walkthroughs |

</details>

## ⚙️ Configuration Paths

| Path | Purpose |
|---|---|
| `~/.config/codecraft/providers.json` | Cloud presets, API keys, and custom LLM endpoints |
| `~/.config/codecraft/snippets.json` | Custom code snippets |
| `~/.codecraft/extensions/<id>/` | Local plugin layout with `package.json`, `README.md`, `theme.json`, and `snippets.json` |
| `.codecraft/remote.json` | Optional remote SSH LSP configuration for the workspace |

## 📦 Installation

Download the Linux package (`.deb`, `.tar.gz`) or Windows package (`.zip`) from [GitHub Releases](https://github.com/MrSyreal/CodeCraft/releases) and verify the checksum before installing.

### Debian / Ubuntu

```bash
sha256sum -c SHA256SUMS.txt
sudo dpkg -i codecraft_0.2.2_amd64.deb

[!IMPORTANT]
Replace links and package filenames as needed to match the actual release artifacts.

🔨 Building from Source
Prerequisites on Debian / Ubuntu
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev pkg-config
Public Build
cargo run --no-default-features
Optimized Release Build
cargo build --release --no-default-features
cargo run --release

[!NOTE]

🌐 Remote SSH LSP

Configure remote LSP either in the workspace via:

.codecraft/remote.json

or via environment variable:

export CODECRAFT_REMOTE_SSH="your-remote-configuration"
Windows (Cross-Build via mingw-w64)
rustup target add x86_64-pc-windows-gnu
sudo apt-get update && sudo apt-get install -y mingw-w64

CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
  cargo build --release --no-default-features --target x86_64-pc-windows-gnu
🔐 Privacy & Local Data

CodeCraft follows a local-first approach. Provider configs, chat sessions, snippets, and workspace settings are stored locally. When using cloud providers, their respective privacy and terms policies apply.

[!WARNING]
Never publish configuration files containing API keys or commit them to your repository.

📄 License

This project is dual-licensed under:

MIT License
Apache License 2.0

You can choose either license according to its terms.

Created by René Wallburg (MrSyreal)

CodeCraft — native, fast, and local-first.
