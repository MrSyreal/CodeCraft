 <div align="center">

# CodeCraft

### Native Rust IDE · egui · Local-First

**A fast, native code editor and IDE — built entirely in Rust using `egui`.**

No Electron · Local-first · Bilingual (German/English)

[![Version](https://img.shields.io/badge/version-0.2.1-blue.svg)](https://github.com/MrSyreal/CodeCraft/releases)
[![Rust](https://img.shields.io/badge/Rust-native-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui-478cbf.svg)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green.svg)](#-license)

[Features](#-features) · [Architecture](#-architecture) · [Installation](#-installation) · [Build from Source](#-build-from-source) · [Configuration Paths](#%EF%B8%8F-configuration-paths)

**Version 0.2.1** · Created by [René Wallburg (MrSyreal)](https://github.com/MrSyreal) · [Releases](https://github.com/MrSyreal/CodeCraft/releases)

</div>

> [!NOTE]
> CodeCraft combines a native desktop interface, LSP, DAP, Git, a real PTY terminal, and local as well as cloud-based AI agents in a single Rust application.

## ✨ Features

### 📝 Editor and Workspace

- **Native Rust/egui Interface** - Multi-tab editor with syntax highlighting powered by `syntect`, Rope-based text buffers using `ropey`, integrated image preview, and live web previews for HTML, CSS, JavaScript, PHP, and SVG.
- **Split Editor and Multi-Group Layout** - Multiple editor groups with resizable dividers and independent syntax highlighting.
- **Inline AI Edit (`Ctrl+K`)** - Directly edit selected code or the current line, including preview and undo support with `Ctrl+Z`.
- **Interactive Gutter and Merge Resolution** - Clickable breakpoints with conditions and hit counters, current line highlighting, LSP diagnostic markers with tooltips, line-by-line Git diffs via `git diff -U0`, and integrated merge conflict resolution for *Current*, *Incoming*, or *Both*.
- **Explorer, Search and Command Palette** - Workspace file tree with context actions for creating, renaming, opening, and moving files; global search across open files or the entire workspace; `.gitignore`-aware repository mapping with scan and time budgets; Command Palette and shortcut overview.
- **Themes, Profiles and Snippets** - Built-in themes (*CodeCraft Dark*, *Midnight Blue*, *High Contrast*, *Light*), layout densities (*Default*, *Compact*), workspace profiles (*Default*, *Focus*, *AI-First*), custom snippets stored in `~/.config/codecraft/snippets.json`, and JSON export/import of settings.
- **Auto-Save and Undo/Redo** - Integrated undo/redo stacks, toggleable automatic saving, automatic bracket completion, and persistent UI settings.

### 🧩 LSP, DAP, Git and Integrated Terminal

- **LSP Enhancements and Remote SSH** - Continuous `publishDiagnostics` polling with a clickable Problems panel, format-on-save, rename (`F2`), references (`Shift+F12`), code actions (`Ctrl+.`), and Remote SSH LSP over `stdio`.
- **Native DAP Client** - Debugger presets for `codelldb`, `debugpy`, `delve`, `gdb`, and `lldb`, including conditional breakpoints and hit conditions.
- **Integrated Git Features** - Branch switching and creation, Stash Push/Pop, staging and unstaging, side-by-side and unified diffs, hunk staging, commits, sync, and repository cloning directly from the sidebar.
- **Real PTY Terminal** - Integrated shell in a resizable bottom panel alongside *Problems*, *Output*, *Debug Console*, and *Ports*.

### 🤖 Local and Multi-Provider AI Agents

- **Agent Chat Panel** - Persistent chat sessions per workspace, conversation history selection, `@<path>` file context via right-click, and slash commands.
- **Local AI with Ollama/Bonsai** - Automatic detection of local servers and models, asynchronous model loading, and support for remote endpoints on the LAN.
- **Cloud Presets and Custom Providers** - Quick configurations for OpenRouter, Gemini, OpenAI, and Anthropic; stored locally in `~/.config/codecraft/providers.json`.

| Mode | Behavior |
|---|---|
| **Ask (Safe)** | Analyzes code and suggests changes without modifying files or executing commands. |
| **Smart (Semi-Automatic)** | Automatically performs read and search operations, but asks for confirmation before modifying files or executing commands. |
| **Auto (Fully Automatic)** | Autonomous Planner, Coder, and Reviewer workflow with tool calls, capability gates (*Small*, *Medium*, *Large*), context budgets, and write limits. |

### 🛡️ Security, Diagnostics, Extensions and Localization

- **Sandbox and Trust Gate** - Isolation via `bwrap` with `--unshare-net`, read-only mounts, persistent workspace trust store (`/trust`, `/untrust`, status bar badge), and manifest signature verification via `CODECRAFT_RELEASE_PUBKEY_HEX`.
- **CodeCraft Doctor** - Checks local toolchains, LSP servers such as `rust-analyzer`, `pyright`, and `clangd`, as well as configured AI endpoints.
- **Read-Only Self-Test** - Diagnostics via `--self-test` or `Ctrl+Alt+T`, with results displayed as `PASS`, `WARN`, or `FAIL`, optionally in JSON format. Supports the modular design discipline of a maximum of 400 lines per file.
- **In-App Update Checker** - Non-blocking SemVer version check against GitHub Releases under *Help → Check for Updates...*.
- **Local Extensions** - Browse and filter extensions in the sidebar; prepare local plugins under `~/.codecraft/extensions/<id>/`.
- **Bilingual Interface** - Instantly switch between German and English via `assets/locales/` and `src/i18n.rs`, without restarting the application.
- **Welcome Page and Walkthroughs** - Interactive onboarding for workspace setup, local AI configuration, and agent modes.

## 🏗️ Architecture

<details>
<summary><strong>Show Project Structure</strong></summary>

| Path | Description |
|---|---|
| `src/main.rs` | Entry point and CLI flags (`--self-test`, `--json`) |
| `src/model/` | Shared IDE state, types, defaults, and methods |
| `src/controller/` | Actions, commands, profiles, agent runtime, and backend logic |
| `src/lsp/` | LSP client, protocol, SSH LSP, and actions (`F2`, `Shift+F12`, `Ctrl+.`) |
| `src/dap/` | Native Debug Adapter Protocol client and presets |
| `src/git/` | Git status, branches, stash, diff parser, hunk staging, and merge helpers |
| `src/sandbox/` | Sandbox isolation and persistent workspace trust store |
| `src/sync/` | Manifest synchronization and signature verification |
| `src/workspace_tools/` | Repository map and budgeted, ignore-aware scans |
| `src/chat_sessions.rs` | Persistent chat sessions per workspace |
| `src/updater.rs` | Non-blocking SemVer update checker via GitHub Releases |
| `src/self_test/` | Read-only self-diagnostics and results interface |
| `src/i18n.rs` | Bilingual localization |
| `src/view.rs` | Top-level UI orchestrator |
| `src/ui/activity_bar.rs` | Left activity bar |
| `src/ui/editor/` | Multi-group editor, tabs, web preview, image viewer, and `Ctrl+K` inline editing |
| `src/ui/chat/` | Agent chat header, composer, and message rendering |
| `src/ui/sidebar/` | Explorer, search, Git, debugging, and extensions |
| `src/ui/settings/` | Language, editor, workbench, and accessibility settings |
| `src/ui/dialogs/` | Modal dialogs, Doctor, provider presets, documentation, and plugin scaffolding |
| `src/ui/menus/` | Main menu, Quick Pick, and help actions |
| `src/ui/bottom_panel/` | Resizable panel for Terminal, Problems, Output, and Ports |
| `src/ui/status_bar/` | Bottom status bar |
| `src/ui/welcome.rs` | Welcome page and interactive walkthroughs |

</details>

## ⚙️ Configuration Paths

| Path | Purpose |
|---|---|
| `~/.config/codecraft/providers.json` | Cloud presets, API keys, and custom LLM endpoints |
| `~/.config/codecraft/snippets.json` | Custom code snippets |
| `~/.codecraft/extensions/<id>/` | Local plugin structure with `package.json`, `README.md`, `theme.json`, and `snippets.json` |
| `.codecraft/remote.json` | Optional workspace-level Remote SSH LSP configuration |

## 📦 Installation

Download the latest Linux package (`.deb`, `.tar.gz`) or Windows package (`.zip`) from [GitHub Releases](https://github.com/MrSyreal/CodeCraft/releases) and verify its checksum before installation.

### Debian/Ubuntu

```bash
sha256sum -c SHA256SUMS.txt
sudo dpkg -i codecraft_0.2.1_amd64.deb
```

> [!IMPORTANT]
> Replace links and package names as needed with the actual filenames from the respective release.

## 🔨 Build from Source

### Prerequisites on Debian/Ubuntu

```bash
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev pkg-config
```

### Public Read-Only Build

```bash
cargo run --no-default-features
```

### Optimized Release Build

```bash
cargo build --release --no-default-features
cargo run --release
```

### Read-Only Self-Test

```bash
# Text output
cargo run --no-default-features -- --self-test

# JSON output
cargo run --no-default-features -- --self-test --json
```

## 🌐 Remote SSH LSP

Configure Remote LSP either at the workspace level using:

```text
.codecraft/remote.json
```

or through the environment variable:

```bash
export CODECRAFT_REMOTE_SSH="your-remote-configuration"
```

### Windows (Cross-Build via `mingw-w64`)

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt-get update && sudo apt-get install -y mingw-w64

CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
  cargo build --release --no-default-features --target x86_64-pc-windows-gnu
```

## 🔐 Privacy and Local Data

CodeCraft follows a **local-first approach**. Provider configurations, chat sessions, snippets, and workspace settings are stored locally. When using cloud providers, their respective privacy policies and terms of service also apply.

> [!WARNING]
> Never share configuration files containing API keys publicly or commit them to your repository.

## 📄 License

This project is dual-licensed under:

- [MIT License](https://opensource.org/licenses/MIT)
- [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0)

You may choose either license in accordance with its respective terms.

---

<div align="center">

Developed by [René Wallburg (MrSyreal)](https://github.com/MrSyreal)

**CodeCraft — native, fast, and local-first.**

</div>

**CodeCraft - native, schnell und local-first.**

</div>
