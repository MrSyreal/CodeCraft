pub(super) fn setting_help_details(setting_id: &str, is_en: bool) -> (&'static str, &'static str) {
    if is_en {
        super::info_texts_en::setting_help_details_en(setting_id)
    } else {
        setting_help_details_de(setting_id)
    }
}

fn setting_help_details_de(setting_id: &str) -> (&'static str, &'static str) {
    match setting_id {
        "editor.fontFamily" => (
            "Legt die primäre Monospace-Schriftfamilie für Code-Tabs fest. Fallback-Schriften können kommagetrennt angegeben werden.",
            "Wirkt sofort auf geöffnete Editor-Ansichten.",
        ),
        "editor.lineHeight" => (
            "Bestimmt den vertikalen Zeilenabstand als Multiplikator der Schriftgröße. Werte zwischen 1.35 und 1.55 erhöhen die Lesbarkeit.",
            "Wirkt sofort · Standard: 1.40",
        ),
        "editor.lineNumbers" => (
            "Schaltet zwischen absoluten Zeilennummern (An), relativen Abständen zur Cursor-Zeile (Relativ) und ausgeblendeter Leiste (Aus).",
            "Wirkt sofort · Standard: An",
        ),
        "editor.rendering" => (
            "Steuert Schrift-Ligaturen (z. B. !=, =>), sanftes Scrollen sowie die Zielspalte für automatischen Wortumbruch im Editor.",
            "Wirkt sofort · Standard: Ligaturen an, Spalte 100",
        ),
        "editor.cursorStyle" => (
            "Konfiguriert die Cursor-Geometrie (Linie, Block, Unterstrich) sowie das Blinkverhalten im aktiven Code-Editor.",
            "Wirkt sofort · Standard: Linie + Blinken",
        ),
        "editor.editingAssist" => (
            "Bündelt Eingabehilfen: Tab als Leerzeichen, farbige Klammerpaare, automatisches Schließen von HTML-Tags und Commit-Zeichen.",
            "Wirkt sofort bei neuen Eingaben.",
        ),
        "editor.whitespaceAndQuotes" => (
            "Legt fest, wann Leerzeichen/Tabs sichtbar markiert werden (Aus, Rand/Auswahl, Alle) und ob Anführungszeichen automatisch paarweise geschlossen werden.",
            "Wirkt sofort · Standard: Rand/Auswahl, Auto-Quotes an",
        ),
        "editor.minimap.maxColumn" => (
            "Steuert die Breite der Code-Übersicht am rechten Editorrand in Pixeln. Schmalere Werte geben mehr Platz für Code.",
            "Wirkt sofort · Standard: 56 px",
        ),
        "files.autoSave" => (
            "Speichert geänderte Dateien automatisch nach einer Verzögerung oder beim Fokuswechsel, damit keine Änderungen verloren gehen.",
            "Wirkt sofort · Standard: Aus",
        ),
        "files.eol" => (
            "Definiert das Standard-Zeilenende (LF für Linux/macOS, CRLF für Windows) sowie automatisches Entfernen von Leerzeichen am Zeilenende und abschließende Leerzeile.",
            "Gilt beim nächsten Speichern.",
        ),
        "files.hotExitAndEncoding" => (
            "Aktiviert Hot-Exit (ungespeicherte Änderungen beim Schließen merken), wählt die Standard-Zeichenkodierung und begrenzt die maximale Dateigröße für die Workspace-Suche.",
            "Standard: Hot-Exit an, UTF-8, 2048 KB",
        ),
        "files.exclude" => (
            "Kommagetrennte Ordner- und Musterliste, die in der Workspace-Suche und Schnellauswahl übersprungen wird (z. B. target, node_modules, .git).",
            "Wirkt sofort bei der nächsten Suche.",
        ),
        "files.previewAndRepoMap" => (
            "Aktiviert automatisches Neuladen der eingebauten Web-Vorschau (HTML/CSS/JS/PHP/SVG) und steuert .gitignore-Filterung sowie das Token-Budget der Repo-Map.",
            "Standard: Auto-Reload & .gitignore an · 4000 Tokens",
        ),
        "workbench.language" => (
            "Wechselt die komplette Oberfläche (Menüs, Dialoge, Statusleiste, Einstellungen) zwischen allen verfügbaren JSON-Sprachpaketen.",
            "Wirkt sofort ohne Neustart.",
        ),
        "workbench.colorTheme" => (
            "Wählt das globale Farbdesign für Editor, Seitenleisten, Dialoge und Einstellungsfenster (inkl. eigener Farbpalette).",
            "Wirkt sofort · Standard: CodeCraft Dark",
        ),
        "workbench.layoutDensity" => (
            "Reduziert oder normalisiert Innenabstände und Zeilenhöhen der gesamten Oberfläche — praktisch auf kleineren Bildschirmen.",
            "Wirkt sofort · Standard: Standard",
        ),
        "editor.autocompletePopup" => (
            "Aktiviert oder deaktiviert das automatische Vervollständigungs-Popup während der Eingabe im Code-Editor.",
            "Wirkt sofort · Standard: Aktiviert",
        ),
        "editor.tabAndFontSize" => (
            "Steuert die Einrückungsbreite pro Tab (2–8 Leerzeichen) sowie die Haupt-Schriftgröße des Code-Editors in Pixeln.",
            "Wirkt sofort · Standard: 4 Spaces, 13.5 px",
        ),
        "editor.autoPairsAndIndent" => (
            "Schließt Klammern/Paare automatisch beim Tippen und übernimmt beim Zeilenumbruch intelligent die Einrückung der vorherigen Zeile.",
            "Wirkt sofort · Standard: Beides aktiv",
        ),
        "editor.formattingAndView" => (
            "Zentrale Schnellschalter für Zeilenumbruch, sichtbare Leerzeichen, Code-Minimap und automatisches Formatieren beim Speichern.",
            "Wirkt sofort · Gespeichert in settings.json",
        ),
        "workbench.profile" => (
            "Schaltet mit einem Klick zwischen Arbeitsbereich-Profilen (Standard, Fokus ohne Ablenkung, KI-Fokus) um.",
            "Wirkt sofort · Standard: Standard",
        ),
        "workbench.editor.tabGrouping" => (
            "Gruppiert offene Editor-Tabs automatisch nach Ordner oder Dateityp und steuert das Verhalten beim Schließen von Tabs.",
            "Wirkt sofort auf die Tab-Leiste.",
        ),
        "workbench.chrome" => (
            "Blendet Chrome-Elemente wie Breadcrumbs, Statusleiste und Aktivitätsleiste ein oder aus und steuert die Schließen-Bestätigung.",
            "Wirkt sofort auf das Hauptfenster.",
        ),
        "window.panelVisibility" => (
            "Blendet linke Sidebar, rechtes KI-Chat-Panel und unteres Terminal-Panel gezielt ein oder aus.",
            "Wirkt sofort auf das Hauptfenster.",
        ),
        "window.zoomLevel" => (
            "Skaliert die gesamte CodeCraft-Oberfläche in 10-%-Schritten (-40 % bis +100 %).",
            "Wirkt sofort · Standard: 0 (100 %)",
        ),
        "workbench.panelsAndStartup" => (
            "Steuert die Sichtbarkeit der Haupt-Panels sowie ob beim Start die Willkommensseite angezeigt wird.",
            "Wirkt sofort · Gespeichert in settings.json",
        ),
        "terminal.integrated.defaultProfile.linux" => (
            "Wählt die Standard-Shell (z. B. bash, zsh, python), die beim Öffnen eines neuen integrierten Terminals gestartet wird.",
            "Gilt für neu geöffnete Terminal-Tabs.",
        ),
        "terminal.integrated.environment" => (
            "Konfiguriert die Terminal-Schriftgröße unabhängig vom Editor, das Startverzeichnis neuer Terminals und optionales akustisches Signal (Bell).",
            "Standard: 12.5 px, Workspace-Ordner, Bell aus",
        ),
        "terminal.integrated.scrollback" => (
            "Legt fest, wie viele Ausgabezeilen im Terminal-Puffer vorgehalten werden, sowie Cursor-Form, Zeilenumbruch und Schließen-Abfrage.",
            "Wirkt sofort · Standard: 2000 Zeilen",
        ),
        "chat.context.attachActiveTab" => (
            "Hängt die aktuell geöffnete Editor-Datei automatisch als Kontext an neue KI-Chat-Anfragen an und öffnet die LLM-/API-Provider-Konfiguration.",
            "Gilt ab der nächsten Chat-Anfrage.",
        ),
        "chat.agent.safetyAndLimits" => (
            "Blockiert gefährliche Shell-Befehle (rm -rf, sudo, Force-Push), stoppt doppelte Tool-Schleifen (Loop-Guard) und begrenzt die maximalen Agent-Schritte.",
            "Wirkt sofort · Standard: Schutzfilter & Loop-Guard aktiv",
        ),
        "chat.agent.context" => (
            "Steuert, ob Compiler-/LSP-Diagnosen und Terminal-Ausgaben automatisch in den KI-Kontext fließen und wie viele Kontextzeilen maximal mitgesendet werden.",
            "Gilt ab der nächsten Chat-/Agent-Anfrage.",
        ),
        "chat.agent.behavior" => (
            "Steuert die Kreativität (Temperatur) des Modells, die Freigabe-Stufe für Agent-Tools sowie einen eigenen System-Hinweis.",
            "Standard: Temperatur 0.20, Smart (Write/Shell)",
        ),
        "chat.agent.routingAndGates" => (
            "Aktiviert den automatischen Aufgaben-Router, die mehrstufige Planner→Coder→Reviewer-Pipeline, Modell-Capability-Gates (Small/Medium/Large) sowie das maximale Datei-Schreiblimit pro Auftrag.",
            "Standard: Auto-Router & Gates aktiv · Max. 8 Dateien",
        ),
        "chat.learningLayer" => (
            "Aktiviert den optionalen Lern-Modus mit verständlichen Schritt-Erklärungen, Kontext-Budget-Anzeige im Chat und Erklär-Hooks — im Profi-Standard bleibt der Lern-Modus aus.",
            "Standard: Lern-Modus aus · Budget & Hooks aktiv",
        ),
        "features.diagnosticsAndSnippets" => (
            "Aktiviert Inline-Fehlerhinweise direkt am Zeilenende im Editor (Error Lens) und öffnet deine persönliche snippets.json zur Bearbeitung.",
            "Wirkt sofort · Snippets liegen lokal in ~/.config/codecraft/",
        ),
        "features.lspSearchGit" => (
            "Konfiguriert LSP-Hover-Popups, Autocomplete-Verzögerung, Standard-Suchoptionen (Groß-/Kleinschreibung, Regex) sowie automatisches Git-Refresh.",
            "Wirkt sofort auf Editor, Suche und Git-Sidebar.",
        ),
        "features.lspRecoveryAndInstaller" => (
            "Startet abgestürzte Sprachserver (z. B. rust-analyzer) automatisch neu und blendet bei fehlenden Paketen passende Installationsbefehle ein.",
            "Wirkt sofort · Standard: Beides aktiv",
        ),
        "features.remoteSshLsp" => (
            "Ermöglicht das Starten von Sprachservern auf einem entfernten SSH-Host über stdio inkl. konfigurierbarem Standard-Host und Verbindungs-Timeout.",
            "Gilt beim nächsten Remote-LSP-Start · Standard: 5000 ms",
        ),
        "build.tasksAndDiagnostics" => (
            "Erkennt vorhandene .vscode/tasks.json- sowie Cargo-Build-Profile automatisch und springt bei Compiler-Fehlern direkt an die betroffene Datei und Zeile.",
            "Wirkt beim nächsten Build-Lauf · Standard: Aktiv",
        ),
        "testing.discoveryAndDap" => (
            "Aktiviert die automatische Test-Erkennung für Cargo, Python, Go und JavaScript im Test-Explorer sowie die automatische Variablen-Expansion im DAP-Debugger.",
            "Wirkt sofort auf Test-Explorer & Debug-Panel.",
        ),
        "git.hunksAndMerge" => (
            "Zeigt geänderte Zeilenbereiche (Hunks) direkt im Editor-Rand an und öffnet bei Merge-Konflikten standardmäßig die 3-Wege-Merge-Ansicht mit Base-Spalte (diff3).",
            "Wirkt sofort auf Editor und Git-Merge-Workflow.",
        ),
        "application.syncAndUpdates" => (
            "Öffnet den lokalen Settings-Sync-Dialog zum Exportieren/Importieren deiner Konfiguration und prüft auf neue CodeCraft-Releases.",
            "Lokal-first ohne Cloud-Zwang.",
        ),
        "application.hybridSyncHub" => (
            "Konfiguriert den lokalen LAN-Sync-Hub (Port & optionaler X-CodeCraft-Token) sowie eine Remote-Sync-URL für Konfigurations- und Manifest-Abgleich.",
            "Standard: LAN-Hub aus · Port 8765 · Token-Schutz aktiv",
        ),
        "security.privacyInfo" => (
            "Zeigt den Datenschutzhinweis: CodeCraft speichert sämtliche Einstellungen, Snippets und Sync-Pakete lokal ohne Telemetrie.",
            "Zero Telemetry · Lokaler Speicherort ~/.config/codecraft/",
        ),
        "security.workspace.trust" => (
            "Schützt vor ungeprüftem Code in fremden Ordnern und erlaubt es, KI-Funktionen strikt auf lokale Modelle (z. B. Ollama) zu beschränken.",
            "Wirkt sofort · Keine Telemetrie.",
        ),
        "security.sandboxAndSignatures" => (
            "Steuert die bwrap (Linux) / Seatbelt (macOS) / win-safe (Windows)-Prozess-Sandbox (Netzwerk-Isolation via --unshare-net, Read-Only-Mounts) sowie die strikte Ed25519-Manifest-Signaturprüfung.",
            "Empfohlen: Alle Schutzmechanismen aktiv lassen.",
        ),
        "extensions.general" => (
            "Öffnet die Erweiterungen-Sidebar direkt im Katalog-Modus oder lädt lokal abgelegte Themes und Snippets aus ~/.codecraft/extensions/ neu.",
            "Wirkt sofort ohne Neustart.",
        ),
        "extensions.autoUpdate" => (
            "Prüft installierte Erweiterungen im Hintergrund gegen Open VSX auf neue Versionen.",
            "Gilt beim nächsten Katalog-Abgleich.",
        ),
        "extensions.catalog" => (
            "Legt fest, wie viele Erweiterungen pro Seite aus dem Katalog nachgeladen werden (25 / 50 / 100) und welche Registry-URL verwendet wird.",
            "Standard: 50 pro Seite · https://open-vsx.org",
        ),
        "theme.basePreset" => (
            "Wechselt das Basis-Farbschema der gesamten IDE (Dark, Midnight Blue, High Contrast, Hell oder eigene Palette).",
            "Wirkt sofort · Gespeichert in settings.json",
        ),
        "theme.quickAccent" => (
            "Setzt mit einem Klick eine abgestimmte Akzentfarbe für Buttons, aktive Tabs, Fokusrahmen und Auswahlmarkierungen.",
            "Wirkt sofort · Aktiviert automatisch „Eigenes Design“",
        ),
        "theme.customAreas" => (
            "Ermöglicht feine Einzelanpassung aller Farbbereiche (Chrome, Editor, Eingabefelder, Hover, Rahmen, Textfarben) sowie den hellen Basismodus.",
            "Wirkt sofort live auf alle offenen Panels.",
        ),
        "theme.welcomeLogoColor" => (
            "Steuert die Einfärbung des CodeCraft-Logos auf der Willkommensseite (Original-Blau, Theme-Akzentfarbe oder frei gewählte Farben).",
            "Wirkt sofort · Textur wird live neu erzeugt",
        ),
        "theme.appIconColor" => (
            "Passt die Farben des App-Icons in der Titelleiste an dein Farbdesign oder eigene Wunschfarben an.",
            "Wirkt sofort · Icon-Textur wird live aktualisiert",
        ),
        "keybindings.editor" => (
            "Definiert die wichtigsten Tastenkürzel im Code-Editor (Inline AI Edit, Zeile kommentieren, Zeile verschieben, Schnellauswahl).",
            "Gespeichert in settings.json · Standard: Ctrl+K, Ctrl+/, Alt+Up, Ctrl+P",
        ),
        "keybindings.tools" => (
            "Definiert Tastenkürzel für Build-Tasks, Symbol-Sprung, integriertes Terminal und das Einstellungsfenster.",
            "Gespeichert in settings.json · Standard: Ctrl+Shift+B, Ctrl+T, Ctrl+`, Ctrl+,",
        ),
        "guiDesigner.options" => (
            "Steuert die Live-Vorschau, ob generierter egui-Code in pub fn render_generated_ui(...) eingebettet wird und welchen Marker-Tag (// BEGIN <TAG>) CodeCraft nutzt.",
            "Wirkt sofort im GUI-Designer-Tab · Standard-Tag: CODECRAFT-GUI",
        ),
        "databases.options" => (
            "Konfiguriert die automatische Erkennung lokaler SQLite-/DuckDB-Dateien im Workspace sowie die Standard-Engine (SQLite, PostgreSQL, MySQL, Redis, DuckDB, MongoDB) für die linke Datenbank-Seitenleiste.",
            "Aufrufbar über die linke Symbolleiste, Datei → Datenbank öffnen oder den DB-Button im GUI-Designer",
        ),
        "variables.options" => (
            "Steuert das globale Variablen-System (.codecraft/vars.json) für {{key}}-Platzhalter in GUI-Widgets, Farben und DB-Verbindungen sowie den ENV-Export.",
            "Bearbeitbar im Vars-Tab des GUI-Designers · Passwörter/Secrets bleiben lokal im Projekt",
        ),
        "multiAi.options" => (
            "Steuert, ob CodeCraft eine einzelne KI, eine lineare Planner → Coder → Reviewer-Pipeline oder einen Multi-Modell-Diskurs mit einstellbaren Runden, Auto-Verifikation und Schreiblimit ausführt.",
            "Wirkt sofort · Presets setzen auch passende Rollen und den Modus im Agenten-Chat",
        ),
        _ => (
            "Diese Einstellung wird in settings.json gespeichert und steuert das entsprechende Verhalten in CodeCraft.",
            "Änderungen werden live übernommen und über „settings.json speichern“ dauerhaft gesichert.",
        ),
    }
}
