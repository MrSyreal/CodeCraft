# CodeCraft – Wettbewerbsvergleich und Lückenliste

Stand: 2027-01-02 · Vergleichsbasis: Zed, Lapce, VS Code, Helix, Neovim, RustRover, Cursor/Windsurf

## Kriterien (für alle gleich)
1. Start- und Eingabeverzögerung bei großer Datei
2. LSP-Diagnose und Go-to-Definition
3. Git-Statusanzeige
4. Integriertes Terminal
5. Suche über das Projekt
6. Bedienung per Tastatur

## Prüfstatus
- **belegt**: im Code nachgewiesen (Modul/Datei bekannt)
- **Hinweis**: schwacher Treffer, muss im Code verifiziert werden
- **offen**: im Code nicht gefunden, vermutlich Lücke
- **nicht gemessen**: Performance-Kriterium, noch kein Benchmark

## Bestandsaufnahme (belegt)
| Bereich | Status | Fundstelle |
|---|---|---|
| LSP-Client | belegt | `src/lsp/` |
| DAP (Debugger) | belegt | `src/dap/` |
| Git inkl. 3-Way-Merge | belegt | `src/git/` (merge.rs, diff.rs, history.rs) |
| Echtes PTY-Terminal | belegt | `src/terminal/pty.rs` |
| Snippets | belegt | `src/completions/` |
| Autosave | belegt | mehrere Module |
| Simulator (3-stufig) | belegt | `src/simulator/` |
| Fenster-Einstellungen | belegt | `src/ui/settings/` |

## Lücken (Priorität A = Kern-Parität zu Zed/VS Code)
| # | Lücke | Referenz | Status | Kriterium |
|---|---|---|---|---|
| A1 | Multi-Cursor-Bearbeitung | Zed, VS Code, Lapce | **offen** – nur deaktivierte Menüeinträge in `src/ui/menus/file_edit.rs:213-224`, keine Logik | Tastatur |
| A2 | Projektweite Symbolsuche (Workspace Symbols) | VS Code, Zed | offen (0 Treffer) | Suche |
| A3 | Dokument formatieren (Formatter-Integration) | alle | **belegt** – `textDocument/formatting` in `src/lsp/client/actions.rs:72`, Aufruf in `controller/commands.rs:140` | LSP |
| A4 | Go-to-Definition (inkl. Sprung über Dateien) | alle | **belegt** – `textDocument/definition` in `src/lsp/client/navigation.rs:88`, F12 in `ui/menus/view_go.rs:164` | LSP |
| A5 | Split-Editor (nebeneinander) | alle | **belegt** – `pending_split` in `ui/editor/group_tabs/menus.rs:249` | Bedienung |
| A6 | Performance bei großen Dateien messen | Zed, Helix | nicht gemessen | Start/Eingabe |

## Lücken (Priorität B = Komfort und Erweiterbarkeit)
| # | Lücke | Referenz | Status |
|---|---|---|---|
| B1 | Erweiterungs-Ökosystem (Open VSX ist angebunden, Stabilität offen) | VS Code | Hinweis |
| B2 | Modaler Bearbeitungsmodus (Vim/Helix-Stil) | Helix, Neovim | **offen** – nur Vim-Syntax-Completions, kein Modus |
| B3 | Inline-Git-Blame und Gutter-Änderungsmarker | Zed, VS Code | Gutter-Marker **belegt** (Setting in `dev_tools.rs:221`), Inline-Blame **offen** |
| B4 | Inlay-Hints und Hover-Infos prüfen | VS Code, RustRover | Hinweis |
| B5 | Refactoring (Umbenennen, Code-Actions) ausbauen | RustRover | Hinweis |

## Lücken (Priorität C = langfristig)
| # | Lücke | Referenz |
|---|---|---|
| C1 | Projektanalyse und tiefes Refactoring wie in JetBrains | RustRover |
| C2 | Agenten-Bearbeitung über mehrere Dateien mit Diff-Review | Cursor, Windsurf |

## Vorgehen
1. Verifikation abgeschlossen: A3, A4, A5 belegt; A1, B2 offen; B3 teilweise.
2. A1 (Multi-Cursor), A2 (Workspace-Symbole) als Tickets; A6 messen.
3. Nach jeder abgearbeiteten Lücke Status hier auf "belegt" setzen.
