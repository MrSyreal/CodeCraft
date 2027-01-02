<div align="center">

# CodeCraft

### Native Rust IDE · egui · Local-First

**A fast, native code editor and IDE — built completely in Rust with `egui`.**

No Electron · Local-first · Bilingual (English / German)

[![Version](https://img.shields.io/badge/version-0.2.7-blue.svg)](https://github.com/MrSyreal/CodeCraft/releases)
[![Rust](https://img.shields.io/badge/Rust-native-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui-478cbf.svg)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green.svg)](#-license)

[What's New](#-whats-new-in-v026) · [Features](#-features) · [Architecture](#-architecture) · [Configuration](#-configuration-paths) · [Installation](#-installation) · [Build](#-building-from-source)

**Version 0.2.7** · Created by [René Wallburg (MrSyreal)](https://github.com/MrSyreal) · [Releases](https://github.com/MrSyreal/CodeCraft/releases)

</div>

> [!NOTE]
> CodeCraft combines a native desktop UI, 91 language completion libraries, a 3-stage universal code simulator, LSP, DAP, Git with 3-way merge, a real PTY terminal (with pipe-shell fallback), compiler diagnostics, and local as well as cloud AI agents in a single open-source Rust application.

## 🆕 What's New in v0.2.7

- **Modular Codebase & Size Limits** — Large modules were split into focused units without changing behavior: `prefs_io` into load/write/workspace-overlay helpers, the settings window grouped into `state/`, `chrome/` and `tabs/`, and the `system` and `editor_files` renderers broken into named functions. Soft limits are now 600 lines per file and 100 lines per function (enforced via `clippy.toml`).
- **GUI Designer Expansion** — Multi-selection, grid snap, theme tokens, copy/paste and arrow-key nudging. Code generators for Java Swing, JavaScript/TypeScript (DOM), PowerShell (WinForms), and Python/Tk; language is auto-detected with a universal fallback. Editor-to-designer sync keeps the marker block in step via a content hash.
- **Completion Libraries Extended** — Vocabulary added for Go/Fyne, Ratatui (Rust) and Python, plus QML, SVG and RTF, with per-language vocabulary tests.
- **Docking, Policy Gate & i18n** — Panel docking, a requirements policy gate, and additional self-tests. Inline UI strings continue to migrate to the JSON locale files.
- **Multi-Cursor Groundwork** — A new `multi_cursor` module with cursor state and edit helpers is in place and unit-tested. It is not yet wired into the editor view, so multi-cursor editing is not available to users in this release.

### Previous Release (v0.2.6)

- **Windows 11 Terminal Fix & Integrity Tests** — Added DSR (`ESC[5n`/`ESC[6n`) and DA1 (`ESC[c`) replies for Windows ConPTY / PowerShell `PSReadLine`, proper pipe-shell input echo, CRLF line endings, backspace handling, checked writer errors, clean child-process teardown, and stable border/column sizing to reduce flicker. Backed by dedicated terminal integrity regression tests.
- **Redesigned Settings Window (15 Categories)** — Added dedicated sections for *Build, Testing & Debug*, *Git & Version Control*, and *Keybindings*, live `@modified` / `@id:` filtering across all tabs, expanded `.codecraft/settings.json` workspace overlays, thread-safe live backend settings (`live.rs` wired to LLM temperature/system hint, `bwrap` sandbox, `tasks.json`, Open VSX registry/page size, and Repo-Map budget), and a bilingual (EN/DE) right-hand info panel with one-click key copying.
- **Universal 3-Stage Code Simulator (`▶ Simulator`)** — Run or validate the active buffer across all 91 languages: (1) isolated temp/`bwrap --unshare-net` sandbox execution with `stdin` and timeout, (2) instant structural validators for JSON/HTML/SVG/XML/CSS/YAML/TOML/Markdown, and (3) direct AI dry-run trace via the active `LlmProviderProfile` (plus one-click handoff to AI Chat and toolchain install hints).

### Earlier Release (v0.2.4)

- **Single-Repo Architecture & Open Transparency** — Consolidated into a single repository by removing the embedded Sync-Hub (`src/sync/`), `ed25519-dalek`, and hardcoded LAN IPs. User-configured endpoints live in local settings, and multi-machine config sync uses external tools (Git, Syncthing, Nextcloud).
- **Read-Only Audit Report & Bug-Report Diagnostics** — Replaced active self-rewriting with a read-only Markdown audit report (for GitHub issues/PRs) and added a one-click anonymized bug-report copy action (OS, arch, version, self-test summary — no usernames, paths, or API keys).
- **Cross-Platform Polish (Linux, macOS & Windows 10/11)** — Cross-platform regression tests (`platform`, `pty`, `lsp`, `llm`), shell candidate resolution (`powershell.exe` / `cmd.exe` on Windows, `SHELL` / `bash` / `sh` on Unix), and a pipe-shell fallback when PTY allocation fails.
- **Hardened Agent Parser & Bilingual Toolchain Feedback** — Handles `<think>` / `<tool_call>` wrappers and stringified arguments (e.g., for local Qwen models), with bilingual (DE/EN) status and error messages across LSP, DAP, and Git.
- **Clippy & Regression Hygiene** — Clean `cargo clippy --all-targets -- -D warnings` across both default (`maintainer-qa`) and `--no-default-features` builds, plus dedicated regression test modules.

### Earlier Highlights (v0.2.3)

- **Minimap & Editor Ergonomics** — Cursor-line highlight in the minimap, improved Find & Replace (with Regex), and centralized settings getters for LSP features.
- **Debug & Test Workflow** — Live Run-menu controls (*Stop*, *Restart*, *Step Over/Into/Out*, *Continue*), live breakpoint synchronization (`setBreakpoints`) during active DAP sessions, and multi-language test discovery (Rust, Python `pytest`/`unittest`, Go `go test -list`, Node/JS-TS `package.json`).
- **Automation & Packaging** — `run_on_save` support and `scripts/release.sh` (`.tar.gz`, `.deb`, `SHA256SUMS.txt`) with read-only `--self-test` in public builds.

## ✨ Features

### 📝 Editor & Workspace

- **Native Rust / `egui` UI** — Multi-tab editor with `syntect` syntax highlighting, `ropey` text buffers (responsive even on 20,000+ line files), Unicode-safe cursor mapping, built-in image preview, live web preview (HTML, CSS, JavaScript, PHP, SVG), and an integrated Live Server.
- **91 Built-In Language Libraries & Smart Editing** — Context-aware autocomplete, commit characters, HTML auto-close tags, automatic bracket pairing, smart indentation, line shortcuts (`Ctrl+/`, `Alt+↑/↓`, `Shift+Alt+↓`), inline Error Lens, and hover popups.
- **Split Editor & Multi-Group Layout** — Multiple editor groups with resizable dividers, unified per-group tab bars, and independent syntax highlighting.
- **Inline AI Edit (`Ctrl+K`)** — Edit selected code or the current line in place with live preview and full undo support (`Ctrl+Z`).
- **Interactive Gutter, 3-Way Merge & Conflict Resolution** — Clickable breakpoints (with conditions and hit counts), current-line highlight, LSP diagnostic markers with tooltips, line-level Git diffs (`git diff -U0`), 3-way `diff3` merge view, and one-click conflict resolution (*Current*, *Incoming*, or *Both*).
- **Explorer, Search & Command Palette** — Workspace file tree (create, rename, open, move, delete), global search across open files or the workspace, `.gitignore`-aware repository mapping with scan/ignore/time budgets, Quick Open, Command Palette (`Ctrl+Shift+P`), Go to Line (`Ctrl+G`), and `.code-workspace` support.
- **Themes, Profiles, Snippets & Settings Export/Import** — Built-in themes (*CodeCraft Dark*, *Midnight Blue*, *High Contrast*, *Light*), layout densities (*Default*, *Compact*), workspace profiles (*Default*, *Focus*, *AI-First*), custom snippets (`~/.config/codecraft/snippets.json`), and JSON settings export/import (`~/.config/codecraft/sync-bundle.json`).
- **Auto-Save & Undo/Redo** — Per-tab undo/redo stacks, toggleable auto-save, file revert, and persistent UI settings.

### 🧩 LSP, DAP, Simulator, Build Diagnostics, Git & Terminal

- **Universal 3-Stage Code Simulator (`▶ Simulator`)** — Sandbox execution (temp/`bwrap --unshare-net`, `stdin`, timeout), structural validators (JSON/HTML/SVG/XML/CSS/YAML/TOML/Markdown), and direct AI dry-run traces for all 91 languages.
- **LSP Power-Ups, Auto-Recovery & Remote SSH** — Live `publishDiagnostics` with clickable Problems panel, format-on-save, rename (`F2`), references (`Shift+F12`), code actions (`Ctrl+.`), automatic server restart/recovery notices, bilingual fallback messages, and Remote SSH LSP over `stdio`.
- **Build Profiles & Compiler Diagnostics** — Auto-discovery of `.vscode/tasks.json` and Cargo toolchains, async build runner, structured parsers for Rust (`cargo`), GCC/Clang, and Python diagnostics, and direct jump-to-error in the editor.
- **Native DAP Client** — Debugger presets for `codelldb`, `debugpy`, `delve`, `gdb`, and `lldb`, including conditional breakpoints, hit conditions, call stack, and expandable variable/watch inspection.
- **Integrated Git Workflows & History** — Branch switching and creation, stash push/pop, staging and unstaging, side-by-side and unified diffs, hunk staging, Git history (including reflog, cherry-pick, and rebase status), commits, sync, and repository cloning from the sidebar.
- **Resilient Terminal & Test Explorer** — Integrated shell (`portable-pty`) with Windows ConPTY DSR/DA1 support and automatic pipe-shell fallback, ANSI parser, and terminal view in the resizable bottom panel alongside *Problems*, *Output*, *Debug Console*, *References*, *Ports*, and *▶ Simulator*, plus a module-grouped Test Explorer tree with Cargo test output parsing.

### 🤖 Local & Multi-Provider AI Agents

- **Agent Chat Panel** — Persistent per-workspace chat sessions, session history selector, `@<path>` file context via right-click, slash commands (`/compact`, `/structure`, `/trust`, `/untrust`), live context chip summary, auto model routing, model tier fallback, and multi-stage pipelines.
- **Atomic Multi-File ChangeSets & Verify-Fix Loop** — Preview diffs before applying, verify changes directly with the build runner, feed build diagnostics back to the agent for minimal fixes, request brief explanations (*Why?*), or roll back atomically while keeping open editor tabs in sync.
- **Optional Learning Mode** — Off by default to keep pro workflows streamlined; when enabled, adds concise root-cause and diff explanations to agent responses and diagnostic fixes.
- **Local AI with Ollama / Bonsai** — Automatic discovery of local servers and models, async model pulls from the UI, and manual configuration for LAN/remote endpoints.
- **Cloud Presets & Custom Providers** — Quick setups for OpenRouter, Gemini, OpenAI, Anthropic, and custom OpenAI-compatible endpoints stored locally in `~/.config/codecraft/providers.json`.

| Mode | Behavior |
|---|---|
| **Ask (Safe)** | Analyzes code and proposes changes without modifying files or running commands. |
| **Smart (Semi-Automatic)** | Runs read and search operations automatically and asks for confirmation before file edits or commands. |
| **Auto (Fully Automatic)** | Autonomous planner, coder, and reviewer workflow with tool calls, capability gates (*Small*, *Medium*, *Large*), context budgets, loop guards, and write limits. |

### 🛡 Security, Diagnostics, Extensions & Localization

- **Sandbox, Trust Gate & Tool Guardrails** — Process isolation via `bwrap` (`--unshare-net` and read-only mounts), persistent workspace trust store (`/trust`, `/untrust`, status bar badge), path-traversal protection, shell command safety filters, and opt-in web docs fetching with URL allowlist and secret guards.
- **Self-Test, Read-Only Audit & Bug-Report Copy** — Built-in `--self-test` / `Ctrl+Alt+T` suite, optional `maintainer-qa` feature for scanner & read-only Markdown audit reports, and anonymized bug-report clipboard export.
- **CodeCraft Doctor & Auto-Installer** — Checks local toolchains, LSP servers (`rust-analyzer`, `pyright`, `clangd`), and configured AI endpoints, plus automatic install suggestions for missing packages.
- **Resilient Configs & In-App Update Checks** — Crash-resilient fallback on malformed JSON configs and non-blocking SemVer checks against GitHub Releases under *Help → Check for Updates...*.
- **Local Extensions** — Search and filter extensions (including OpenVSX) in the sidebar and scaffold local plugins under `~/.codecraft/extensions/<id>/`.
- **Bilingual UI (EN / DE)** — Instant runtime switching between English and German via JSON locale packs (`assets/locales/en.json`, `assets/locales/de.json`) and `src/i18n.rs` without restarting.
- **Welcome Page & Walkthroughs** — Interactive onboarding for workspace setup, local AI configuration, and agent modes.

## 🏗 Architecture

<details>
<summary><strong>Show project structure</strong></summary>

| Path | Description |
|---|---|
| `src/main.rs` | Entry point and CLI flags |
| `src/crash_log.rs` | Local crash/panic logging helper |
| `src/model/` | Shared IDE state, types, defaults, and methods |
| `src/controller/` | Actions, commands, workspace/manage logic, and agent runtime (`agent/prompt/chips.rs`, `dispatch.rs`, `slash.rs`, `runtime/parse.rs`) |
| `src/llm/` | Streaming clients (OpenAI, Anthropic, Ollama), provider profiles, capability tiers, budgets, and fallback (`capabilities.rs`) |
| `src/simulator/` | Universal 3-stage code simulator (`runners.rs`, `structural.rs`, AI trace via `LlmClient`) |
| `src/diff.rs` | Multi-file atomic `ChangeSet` apply, diff stats, and rollback |
| `src/diagnostics/` | Build profiles, `.vscode/tasks.json` discovery, compiler parsers, and async build runner |
| `src/lsp/` | LSP client, protocol, auto-recovery lifecycle, remote SSH LSP (`remote.rs`), and actions (`F2`, `Shift+F12`, `Ctrl+.`) |
| `src/dap/` | Native Debug Adapter Protocol client and language presets (`presets.rs`) |
| `src/git/` | Git status, branches, stash, diff parser, hunk staging, history (`history.rs`), and 3-way merge (`merge.rs`) |
| `src/terminal/` | PTY terminal (`portable-pty`), ConPTY DSR/DA1 support, pipe-shell fallback, ANSI parser, and terminal view |
| `src/testing.rs` | Module-grouped Test Explorer tree and Cargo test output parser |
| `src/sandbox/` | `bwrap` sandbox isolation and persistent workspace trust store |
| `src/self_test/` | Self-test runner, parity audit, scanner, read-only audit report, and bug-report diagnostics |
| `src/workspace_tools/` | Repository map plus budgeted, `.gitignore`-aware workspace scans (`ignore_budget.rs`) |
| `src/chat_sessions.rs` | Persistent per-workspace chat sessions |
| `src/updater.rs` | Non-blocking SemVer update check against GitHub Releases |
| `src/i18n.rs` | Bilingual JSON locale loader (English / German) |
| `src/view.rs` | Top-level UI orchestrator |
| `src/ui/activity_bar/` | Left activity bar and manage menu |
| `src/ui/editor/` | Multi-group editor, tabs, 3-way merge view (`merge_view.rs`), web preview, image viewer, and `Ctrl+K` inline edit |
| `src/ui/chat/` | Agent chat header, composer, ChangeSet/verify banners (`banners.rs`), and message rendering |
| `src/ui/sidebar/` | Explorer, search, Git, Git history (`git_history.rs`), debugging, testing, and extensions |
| `src/ui/settings/` | 15-category settings UI, live backend sync (`live.rs`), and bilingual info panel (`info_panel.rs`) |
| `src/ui/dialogs/` | Modal dialogs, Doctor, provider presets, Settings Sync, docs, and plugin scaffolding |
| `src/ui/menus/` | Main menu bar, command center, quick pick, and help actions |
| `src/ui/bottom_panel/` | Resizable panel for terminal, problems, output, debug console, references, ports, and `▶ Simulator` (`simulator_tab.rs`) |
| `src/ui/status_bar/` | Bottom status bar and quick pickers |
| `src/ui/welcome/` | Welcome page and interactive walkthroughs |

</details>

### ⚙ Configuration Paths

| Path | Purpose |
|---|---|
| `~/.config/codecraft/settings.json` | Persistent editor, workbench, theme, and language settings |
| `~/.config/codecraft/providers.json` | Cloud presets, API keys, and custom LLM endpoints |
| `~/.config/codecraft/snippets.json` | Custom user code snippets |
| `~/.config/codecraft/sync-bundle.json` | Exported/imported Settings Sync bundle (sync across machines via Git, Syncthing, or Nextcloud) |
| `~/.codecraft/extensions/<id>/` | Local plugin layout (`package.json`, `README.md`, `theme.json`, `snippets.json`) |
| `.codecraft/remote.json` | Optional workspace Remote SSH LSP configuration |

## 📦 Installation

Download the Linux package (`.deb`, `.tar.gz`) or Windows package (`.zip`) from [GitHub Releases](https://github.com/MrSyreal/CodeCraft/releases) and verify the checksum before installing.

### Debian / Ubuntu

bash
sha256sum -c SHA256SUMS.txt
sudo dpkg -i codecraft_0.2.7_amd64.deb

## !IMPORTANT
Replace package filenames as needed to match the release artifacts on the GitHub Releases page.

🔨 Building from Source
Prerequisites on Debian / Ubuntu
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev pkg-config
End-User Build (--no-default-features)
cargo run --no-default-features
Optimized Release Build
cargo build --release --no-default-features
./target/release/codecraft

## !NOTE
Both builds include the diagnostic self-test (--self-test / Ctrl+Alt+T) and anonymized bug-report copy. Enabling --features maintainer-qa (the default feature in Cargo.toml) adds the extended QA/parity window, scanner, and read-only Markdown audit report.

### Windows 10/11
Windows (Cross-Build via mingw-w64)
rustup target add x86_64-pc-windows-gnu
sudo apt-get update && sudo apt-get install -y mingw-w64

CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
  cargo build --release --no-default-features --target x86_64-pc-windows-gnu
🌐 Remote SSH LSP

Configure Remote SSH LSP either per workspace in .codecraft/remote.json or via environment variable:

export CODECRAFT_REMOTE_SSH="your-remote-configuration"
🔐 Privacy & Local Data

CodeCraft follows a local-first approach. Provider configs, chat sessions, snippets, and workspace settings are stored locally. When using cloud providers, their respective privacy and terms policies apply.

## !WARNING
Never publish configuration files containing API keys or commit them to your repository.

### 📄 License

This project is dual-licensed under:

MIT License
Apache License 2.0

You can choose either license according to its terms.

Created by René Wallburg (MrSyreal) — CodeCraft: native, fast, and local-first.
