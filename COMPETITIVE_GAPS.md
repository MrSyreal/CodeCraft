# CodeCraft: Wettbewerbsanalyse und Lücken

Stand: 2027-01-02. Grundlage: README v0.2.5 (Ist-Stand) und Erfahrungswerte zu den Vergleichsprodukten.
Die Vergleichsprodukte wurden **nicht live recherchiert**. Vor einer Veröffentlichung die Einschätzungen gegen aktuelle Release-Notes prüfen.

## Vergleichskriterien (für alle gleich)

1. Start- und Eingabeverzögerung bei einer großen Datei (>20.000 Zeilen)
2. LSP-Diagnose und Go-to-Definition
3. Git-Statusanzeige
4. Integriertes Terminal
5. Projektweite Suche
6. Tastaturbedienung (inkl. modaler Modus)

## Ist-Stand CodeCraft (aus README)

Stark vertreten: Native egui-UI mit `ropey`, LSP mit Diagnose/Rename/References/Code Actions, DAP-Client (codelldb, debugpy, delve, gdb, lldb), Git mit 3-Way-Merge und Hunk-Staging, echtes PTY-Terminal mit Windows-ConPTY-Fix, Multi-Provider-KI mit ChangeSets und Verify-Fix-Loop, Sandbox via bwrap, Simulator für 91 Sprachen, Split-Editor, Remote-SSH-LSP, zweisprachige Oberfläche.

## Lücken nach Vergleichsprodukt

### Zed / Lapce (native Rust-Editoren, direkter Maßstab)
- Multi-Cursor und Multi-Selection: in der README nicht erwähnt, vermutlich fehlend
- Tree-sitter-basierte Syntax und Textobjekte: CodeCraft nutzt `syntect`
- Echtzeit-Kollaboration (Zed): fehlt
- Leistung bei sehr großen Dateien: messen, nicht annehmen

### VS Code (Electron, Maßstab für Erweiterungen)
- Extension-Ökosystem: CodeCraft hat Open-VSX-Suche und lokale Plugins, aber keine vollständige VS-Code-API-Kompatibilität
- Remote-Entwicklung über Container/WSL: nur Remote-SSH-LSP vorhanden
- Test-Explorer: vorhanden, aber ohne Debug-Start aus der Baumansicht (prüfen)
- Inline-Ghost-Text-Vervollständigung: README nennt Autocomplete und Inline AI Edit (`Ctrl+K`), aber keine Ghost-Text-Vorschläge beim Tippen

### Helix / Neovim (modaler Editor, LSP)
- Modaler Bedienmodus (Normal/Insert/Visual): fehlt
- Tastenkombinationen frei konfigurierbar: Keybindings-Kategorie in den Einstellungen vorhanden, Umfang prüfen
- Terminal-Nutzung ohne GUI: nicht Ziel von CodeCraft

### JetBrains / RustRover (Refactoring, Debugging, Analyse)
- Automatisierte Refactorings (Extract Function/Variable, Inline, Move): fehlen, LSP-Rename vorhanden
- Tiefe Projektanalyse (Abhängigkeitsgraph, ungenutzter Code): Repo-Map vorhanden, aber ohne Analyse
- Datenbank-Werkzeuge: fehlen, nicht unbedingt Ziel
- Profiler und Speicheranalyse: fehlen

### Cursor / Windsurf (KI-Agenten)
- Agent über mehrere Dateien mit Diff-Vorschau: vorhanden (ChangeSets)
- Inline-Vervollständigung beim Tippen (Tab-Completion): fehlt
- Kontextsuche über Codebase (Embeddings): Repo-Map vorhanden, Embedding-Suche nicht erwähnt
- Checkpoints / Rückkehr zu früherem Agentenzustand: Rollback vorhanden, Checkpoints nicht explizit

## Priorisierte Vorschläge

| Prio | Lücke | Begründung | Aufwand (grob) |
|---|---|---|---|
| 1 | Multi-Cursor | Meistgenutzte Editor-Funktion, fehlt in den Vergleichsprodukten nicht | mittel |
| 2 | Ghost-Text-Vervollständigung | Erwartung durch Cursor/Copilot, KI-Infrastruktur vorhanden | mittel |
| 3 | Modaler Modus (optional) | Zielgruppe Helix/Neovim | hoch |
| 4 | Automatisierte Refactorings (Extract, Inline) | Lücke zu RustRover | hoch |
| 5 | Tree-sitter für Syntax | Bessere Genauigkeit, Textobjekte | hoch |
| 6 | Performance-Messung gegen Zed/Lapce | Vergleich erst belastbar mit Zahlen | niedrig |

## Nächste Schritte

1. Performance-Benchmark mit den sechs Kriterien durchführen und Ergebnisse hier eintragen.
2. Vergleichsprodukte installieren und Funktionen live prüfen (Zed, Lapce, Helix, Neovim, VS Code, Cursor).
3. Prioritäten 1 und 2 als Issues in GitHub anlegen.

## Messwerte (Release-Build, lokal)

- **20.000-Zeilen-Datei (Cursor & Autocomplete):** 6 ms (5 ms verarbeitet, 10 Treffer)
- **Git-Subsystem (`diff_lines`):** 28 ms
- **Sprach-Libraries laden & validieren:** 20 ms (95 Completion-JSONs vorhanden)
- **Gesamt-Self-Test (`--release`):** 46 PASS, 0 WARN, 0 FAIL in 705 ms
