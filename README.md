<div align="center">

```text
  ____          _       ____            __ _
 / ___|___   __| | ___ / ___|_ __ __ _ / _| |_
| |   / _ \ / _` |/ _ \ |   | '__/ _` | |_| __|
| |__| (_) | (_| |  __/ |___| | | (_| |  _| |_
 \____\___/ \__,_|\___|\____|_|  \__,_|_|  \__|
  Native Rust IDE · ArtCraft Suite · v0.2.1
CodeCraft

A fast, native, pure-Rust code editor & IDE built with egui — no Electron, local-first, bilingual (English / German), and part of the ArtCraft Suite.

Version: v0.2.1 · Author: René Wallburg (MrSyreal) · GitHub: MrSyreal/CodeCraft

Features
Pure Rust / egui UI: Multi-tab editor with syntax highlighting (syntect), rope-based buffers (ropey), auto-save, undo/redo stacks, and built-in image preview.
Split Editor & Workspace: Side-by-side editing of two files with independent syntax highlighting, workspace folder explorer, global search, extensions support, and .gitignore-aware repository mapping with scan/time budgets.
Interactive Gutter & Merge Resolution: Clickable breakpoints (including conditional & hit-condition breakpoints), current line indicator, LSP diagnostic markers with hover tooltips, per-line Git diff indicators (git diff -U0), and inline Git merge conflict resolution (Current / Incoming / Both).
LSP, DAP & PTY Terminal: Live publishDiagnostics polling in a clickable Problems panel, built-in Git staging/diff/commit/sync, integrated real PTY terminal, DAP adapter presets (codelldb, debugpy, delve), and remote SSH-LSP over stdio (.codecraft/remote.json or CODECRAFT_REMOTE_SSH).
Local & Multi-Provider AI Agents: Built-in chat panel with Ask, Smart, and Auto modes (Planner / Coder / Reviewer), automatic local Ollama/Bonsai discovery & model pulling, model capability gates (Small / Medium / Large), context budgeting, write limits, and support for remote Ollama, OpenRouter, OpenAI, Anthropic, and Gemini (~/.config/codecraft/providers.json).
Security, Sandbox & Trust: bwrap isolation (--unshare-net, read-only mounts), persistent workspace trust store (/trust, /untrust, status-bar badge), and strict manifest signature verification (CODECRAFT_RELEASE_PUBKEY_HEX).
Bilingual UI (i18n) & Self-Test: Instant runtime switching between English and German (assets/locales/), built-in --self-test / parity audit, dialogs/modals, plugin scaffolding, settings UI, welcome walkthroughs, and modular ≤ 400-line file discipline.
Architecture
src/
Copy path
main.rs
 Application entry point
Copy path
model.rs
 Shared IDE state & data structures
Copy path
controller.rs
 Actions, commands & backend logic
Copy path
i18n.rs
 Bilingual localization (English / German)
Copy path
view.rs
 Lean UI orchestrator
Copy path
dap/
 Debug Adapter Protocol client & presets
Copy path
git/
 Git operations & merge conflict helpers
Copy path
llm/
 Providers, streaming & capability gates
Copy path
lsp/
 Local & remote SSH-LSP lifecycle
Copy path
sandbox/
 bwrap isolation & workspace trust store
Copy path
self_test/
 Integrated QA & parity checks
Copy path
sync/
 Manifest sync & signature verification
Copy path
workspace_tools/
 Repo map & ignore-budgeted scanning
Copy path
ui/
Copy path
activity_bar.rs
 Left icon bar
Copy path
bottom_panel.rs
 Terminal, Problems, Output & Ports
Copy path
chat.rs
 AI agent chat panel
Copy path
dialogs.rs
 Modals, presets & plugin scaffolding
Copy path
editor.rs
 Central code editor & image viewer
Copy path
menus.rs
 Top menu bar & layout controls
Copy path
mod.rs
 Module exports
Copy path
settings.rs
 Settings UI
Copy path
sidebar.rs
 Explorer, Search, Git & Extensions
Copy path
status_bar.rs
 Bottom status bar
Copy path
welcome.rs
 Welcome page & interactive walkthroughs
Copy path
Quick Start
cargo run --release
Verification & Self-Test
cargo clippy --no-default-features --all-targets -- -D warnings
cargo clippy --features maintainer-qa --all-targets -- -D warnings
cargo test --features maintainer-qa --quiet
cargo test --test integration_realism --quiet
cargo run --features maintainer-qa --quiet -- --self-test
License

Dual-licensed under MIT OR Apache-2.0.

Created by René Wallburg (MrSyreal) ·
