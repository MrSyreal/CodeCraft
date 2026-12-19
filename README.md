```text
  ____          _       ____            __ _   
 / ___|___   __| | ___ / ___|_ __ __ _ / _| |_ 
| |   / _ \ / _` |/ _ \ |   | '__/ _` | |_| __|
| |__| (_) | (_| |  __/ |___| | | (_| |  _| |_ 
 \____\___/ \__,_|\___|\____|_|  \__,_|_|  \__|

  Native Rust IDE · ArtCraft Suite
  Version: v0.1.0 (MVP)
  Author:  René Wallburg (MrSyreal)
  GitHub:  [https://github.com/MrSyreal/CodeCraft](https://github.com/MrSyreal/CodeCraft)

Version: v0.1.0 (MVP) · Author: René Wallburg (MrSyreal) · GitHub: github.com/MrSyreal/CodeCraft
# CodeCraft

A fast, native, pure-Rust code editor & IDE built with egui — no Electron, local-first, part of the ArtCraft Suite.

## Features
- Pure Rust / egui UI: Multi-tab editor with syntax highlighting (syntect) and rope-based buffers (ropey).
- Split Editor: Side-by-side editing of two files with independent syntax highlighting.
- Interactive Gutter: Clickable breakpoints, current line indicator, LSP diagnostic markers with hover tooltips, and per-line Git diff indicators (git diff -U0).
- LSP & Git Integration: Live publishDiagnostics polling in a clickable Problems panel, built-in Git staging/diff/commit/sync, and integrated PTY terminal.
- Local & Multi-Provider LLM Support: Connects to Ollama, OpenRouter, OpenAI, or Anthropic endpoints.
- Auto-Save & Undo/Redo: Built-in undo/redo stacks and toggleable auto-save.

## Quick Start

    cargo run --release

## License
Dual-licensed under MIT OR Apache-2.0.

Created by MrSyreal · ArtCraft Suite
