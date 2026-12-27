<div align="center">

  ____          _       ____            __ _
 / ___|___   __| | ___ / ___|_ __ __ _ / _| |_
| |   / _ \ / _` |/ _ \ |   | '__/ _` | |_| __|
| |__| (_) | (_| |  __/ |___| | | (_| |  _| |_
 \____\___/ \__,_|\___|\____|_|  \__,_|_|  \__|
  Native Rust IDE · ArtCraft Suite · v0.2.1

CodeCraft

A fast, native, pure-Rust code editor & IDE built with egui — no Electron, local-first, bilingual (English / German), and part of the ArtCraft Suite.

Version: v0.2.1 · Author: René Wallburg (MrSyreal) · GitHub: MrSyreal/CodeCraft

</div>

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
├── main.rs              # Application entry point
├── model.rs             # Shared IDE state & data structures
├── controller.rs        # Actions, commands & backend logic
├── i18n.rs              # Bilingual localization (English / German)
├── view.rs              # Lean UI orchestrator
├── dap/                 # Debug Adapter Protocol client & presets
├── git/                 # Git operations & merge conflict helpers
├── llm/                 # Providers, streaming & capability gates
├── lsp/                 # Local & remote SSH-LSP lifecycle
├── sandbox/             # bwrap isolation & workspace trust store
├── self_test/           # Integrated QA & parity checks
├── sync/                # Manifest sync & signature verification
├── workspace_tools/     # Repo map & ignore-budgeted scanning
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

Verification & Self-Test

cargo clippy --no-default-features --all-targets -- -D warnings
cargo clippy --features maintainer-qa --all-targets -- -D warnings
cargo test --features maintainer-qa --quiet
cargo test --test integration_realism --quiet
cargo run --features maintainer-qa --quiet -- --self-test

Remote-SSH-LSP (Optional)

Configure .codecraft/remote.json in your workspace:

{
  "host": "dev@buildbox",
  "remote_root": "/srv/workspace",
  "port": 22
}

Or via environment variable: CODECRAFT_REMOTE_SSH=user@host:/srv/workspace.

License

Dual-licensed under MIT OR Apache-2.0.

<div align="center">

Created by René Wallburg (MrSyreal) · ArtCraft Suite

</div>
