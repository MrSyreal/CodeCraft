# CodeCraft – Agenten & Tools

Die lokalen Ollama-Agenten (Planner, Coder, Reviewer) arbeiten im JSON-Loop:
`{"thought":"...","action":{"tool":"...","args":{...}}}`

## Datei- & Shell-Tools (`src/agent.rs` -> `execute_tool`)
- `list_dir` (`{ "path": "relative/or/dot" }`)
- `read_file` (`{ "path": "src/main.rs" }`)
- `write_file` (`{ "path": "src/foo.rs", "content": "..." }`)
- `search_workspace` (`{ "query": "suchbegriff" }`)
- `run_command` (`{ "cmd": "cargo check" }`)

## Erweiterungs-Tools (`src/controller.rs` -> `run_pending_action`)
- `suggest_extension` (`{ "query": "rust-analyzer oder @popular" }`) – Öffnet die Open-VSX-Suche in der Sidebar
- `install_extension` (`{ "id": "rust-lang.rust-analyzer" }`) – Lädt & entpackt eine `.vsix` aus Open VSX nach `~/.codecraft/extensions/`
- `create_extension` (`{ "id": "mein-plugin", "name": "Mein Plugin", "kind": "snippet|theme|mcp", "description": "..." }`) – Erstellt ein lokales Plugin-Grundgerüst inkl. `package.json` und `README.md`

## Neues Tool hinzufügen
1. Schema-Zeile in `tool_schema_prompt()` in `src/agent.rs` ergänzen.
2. Ausführung entweder in `execute_tool()` (`src/agent.rs`, nur Workspace-Zugriff) oder in `run_pending_action()` (`src/controller.rs`, Zugriff auf `CodeCraftModel`) einhängen.
