# CodeCraft – Erweiterungen & Plugins

## Speicherort
Alle lokal installierten Erweiterungen und eigenen Plugins liegen unter:
`~/.codecraft/extensions/<id>/`

Beim Start von CodeCraft werden alle Unterordner automatisch über `package.json` eingelesen.

## Quellen in der Sidebar
- **Open VSX:** Durchsucht die Open VSX Registry. Tippe `@` im Suchfeld für Filter wie `@popular`, `@recentlyPublished`, `@recentlyUpdated`, `@featured`, `@mcp`, `@agentPlugins`, `@installed`.
- **.vsix:** Installiert eine lokal gespeicherte `.vsix`-Datei (wird per `unzip` entpackt).
- **Plugins:** Filtert die Ansicht auf lokal installierte Erweiterungen (`@installed`).
- **+ Neu:** Öffnet den Dialog zum Anlegen eines eigenen Plugins (`snippet`, `theme` oder `mcp`) inkl. `package.json` und `README.md`.

## Agenten-Tools (Ollama)
Die lokalen Agenten können über ihr Tool-Schema direkt auf das Erweiterungssystem zugreifen:
- `suggest_extension`: Öffnet die Erweiterungssuche für einen Begriff oder Filter.
- `install_extension`: Lädt und installiert eine Erweiterung per ID aus Open VSX.
- `create_extension`: Erstellt ein neues lokales Plugin-Grundgerüst in `~/.codecraft/extensions/`.
