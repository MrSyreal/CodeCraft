# Multi-Cursor (A1) – Umsetzungsplan

Stand: 2027-01-02 · Status: Planung, kein Code geändert

## Ist-Zustand (aus dem Code belegt)
- Der Editor nutzt `egui::TextEdit::multiline` (`src/ui/editor/groups/pane.rs:126`).
- `egui` kennt nur **einen** Auswahlbereich mit `primary` und `secondary` (`CCursorRange`). Mehrere Cursor sind nativ nicht vorgesehen.
- Cursor werden an mehreren Stellen direkt gesetzt (`editor_actions/actions.rs`, `controller/editor_ops/helpers.rs`, `clipboard_menu.rs`). Ein Multi-Cursor-Modell muss diese Stellen berücksichtigen.
- Undo/Redo arbeitet über Snapshots des gesamten Inhalts (`undo_stack.push(tab.content.clone())`). Multi-Edits müssen also als **ein** Undo-Schritt landen.
- Bereits vorhanden: „Nächstes Vorkommen“ (Strg+D, `selection_jump_occurrence`). Das springt, erzeugt aber keinen zweiten Cursor.
- Menüeinträge „Cursor darüber/darunter“ (Alt+Shift+Pfeil) und „Cursor an Zeilenenden“ sind deaktiviert (`ui/menus/file_edit.rs:213-215`).

## Grundentscheidung (zu treffen vor Umsetzung)
**Option 1 – Eigene Cursor-Schicht über egui TextEdit (empfohlen, geringes Risiko):**
- `EditorTab` bekommt `extra_cursors: Vec<CCursor>`.
- Primärcursor bleibt bei egui. Zusätzliche Cursor werden als Overlay gezeichnet (`overlays.rs` hat bereits ein Muster dafür).
- Tippen, Löschen und Einfügen an allen Cursorn: Vor jedem Tastendruck wird die Änderung an jedem Cursor berechnet, von hinten nach vorne angewendet, danach werden Positionen verschoben.
- Nachteil: IME und Maus-Auswahl an Zusatzcursorn sind eingeschränkt.

**Option 2 – Eigener Textpuffer/Renderer (hoher Aufwand):**
- Ersetzt TextEdit, bietet volle Kontrolle, ist aber ein großer Umbau von `pane.rs` und der Eingabe.
- Nur sinnvoll, wenn Option 1 an Grenzen stößt.

## Phasen (Option 1)
1. **Modell:** `extra_cursors` in `EditorTab`, Hilfsfunktionen für Sortierung und Verschiebung nach Edits. Unit-Tests ohne UI.
2. **Hinzufügen:** Alt+Shift+Pfeil oben/unten, Strg+Alt+Klick. Menüeinträge aktivieren.
3. **Eingabe:** Zeichen, Backspace, Delete, Enter, Einfügen an allen Cursorn. Ein Undo-Schritt pro Aktion.
4. **Bewegung:** Pfeiltasten und Home/End bewegen alle Cursor. Escape entfernt Zusatzcursor.
5. **Strg+D erweitern:** Jeder Treffer wird zu einem Cursor statt nur zum Sprung. Bestehendes Verhalten bleibt als Alternative erhalten.
6. **Alle Vorkommen (Strg+Shift+L):** Menüeintrag aktivieren.
7. **Abnahme:** Siehe Kriterien unten.

## Abnahmekriterien
- [ ] Unit-Tests für Edit-Verschiebung bei 2, 5 und 50 Cursorn, auch bei überlappenden Zeilen.
- [ ] Ein Strg+Z macht eine Multi-Cursor-Eingabe vollständig rückgängig.
- [ ] Kein Crash bei leerem Puffer und bei Cursor am Dateiende.
- [ ] Bestehende Funktionen (Strg+D-Sprung, Formatierung, Completion-Popup) ohne Regression. Dazu vorhandene Tests in `self_test` ausführen.
- [ ] Performance: Eingabe bei 5.000 Zeilen mit 20 Cursorn bleibt flüssig (zu messen, siehe A6).

## Risiken
- Completion-Popup und Hover arbeiten nur mit dem Primärcursor. Das ist für Phase 1 akzeptabel und muss dokumentiert werden.
- Der Undo-Snapshot-Ansatz macht jede Änderung teuer. Bei großen Dateien ist das der eigentliche Engpass, nicht die Cursorlogik.

## Offene Fragen an Rene
1. Option 1 oder Option 2?
2. Soll Phase 1 nur Tippen und Hinzufügen umfassen, oder direkt Strg+D-Erweiterung?
