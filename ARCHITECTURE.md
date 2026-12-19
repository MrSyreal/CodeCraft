# CodeCraft – Architektur-Überblick

CodeCraft ist ein nativer Desktop-Code-Editor in Rust (`eframe` / `egui`) mit direkter Anbindung an lokale Ollama-Modelle.

## Projektstruktur (`src/`)
- `main.rs` – Einstiegspunkt & Fenster-Setup
- `app.rs` – `eframe::App`-Loop, Polling von Hintergrund-Threads (z. B. Open VSX), einmaliges Laden lokaler Erweiterungen
- `model.rs` – Zentraler State (`CodeCraftModel`), Sidebar-Modi, Dialog-Flags, `ExtensionEntry`
- `view.rs` – Komplette `egui`-Oberfläche (Activity Bar, Sidebar, Editor, Terminal, Chat/Agenten, Dialoge)
- `controller.rs` – Logik & Side Effects (Dateien, Terminal, Open VSX, `.vsix`-Import, Plugin-Scaffolding, `run_pending_action`)
- `agent.rs` – System-Prompts (Planner / Coder / Reviewer), `tool_schema_prompt()` und `execute_tool()`
- `commands.rs` – Command-Palette-Einträge
- `git.rs` / `lsp.rs` / `debug.rs` / `testing.rs` – Git-, LSP-, Debugger- und Test-Module
- `installer.rs` – Erkennung fehlender System-Pakete aus Tool-Outputs

## Build & Start
- `cargo check`
- `cargo run`
