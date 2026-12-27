<div align="center">

# CodeCraft

### Native Rust IDE · egui · Local-First

**Ein schneller, nativer Code-Editor und eine IDE - vollständig in Rust mit `egui` entwickelt.**

Kein Electron · Local-first · Zweisprachig (Deutsch/Englisch)

[![Version](https://img.shields.io/badge/version-0.2.1-blue.svg)](https://github.com/MrSyreal/CodeCraft/releases)
[![Rust](https://img.shields.io/badge/Rust-native-orange.svg)](https://www.rust-lang.org/)
[![UI](https://img.shields.io/badge/UI-egui-478cbf.svg)](https://github.com/emilk/egui)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-green.svg)](#-lizenz)

[Features](#-features) · [Architektur](#-architektur) · [Installation](#-installation) · [Build](#-aus-dem-quellcode-bauen) · [Konfiguration](#%EF%B8%8F-konfigurationspfade)

**Version 0.2.1** · Erstellt von [René Wallburg (MrSyreal)](https://github.com/MrSyreal) · [Releases](https://github.com/MrSyreal/CodeCraft/releases)

</div>

> [!NOTE]
> CodeCraft verbindet eine native Desktop-Oberfläche, LSP, DAP, Git, ein echtes PTY-Terminal und lokale sowie cloudbasierte KI-Agenten in einer einzigen Rust-Anwendung.

## ✨ Features

### 📝 Editor und Workspace

- **Native Rust-/egui-Oberfläche** - Multi-Tab-Editor mit Syntax-Highlighting über `syntect`, Rope-basierte Textpuffer mit `ropey`, integrierte Bildvorschau sowie Live-Web-Preview für HTML, CSS, JavaScript, PHP und SVG.
- **Split Editor und Multi-Group-Layout** - Mehrere Editorgruppen mit größenveränderbaren Trennlinien und unabhängigem Syntax-Highlighting.
- **Inline AI Edit (`Ctrl+K`)** - Ausgewählten Code oder die aktuelle Zeile direkt bearbeiten, inklusive Vorschau und Undo-Unterstützung mit `Ctrl+Z`.
- **Interaktive Gutter und Merge-Auflösung** - Klickbare Breakpoints mit Bedingungen und Trefferzählern, Anzeige der aktuellen Zeile, LSP-Diagnosemarker mit Tooltips, zeilenweise Git-Diffs über `git diff -U0` und integrierte Merge-Konfliktauflösung für *Current*, *Incoming* oder *Both*.
- **Explorer, Suche und Command Palette** - Workspace-Dateibaum mit Kontextaktionen zum Erstellen, Umbenennen, Öffnen und Verschieben; globale Suche in geöffneten Dateien oder im gesamten Workspace; `.gitignore`-bewusstes Repository-Mapping mit Scan- und Zeitbudgets; Command Palette und Shortcut-Übersicht.
- **Themes, Profile und Snippets** - Integrierte Themes (*CodeCraft Dark*, *Midnight Blue*, *High Contrast*, *Light*), Layout-Dichten (*Default*, *Compact*), Workspace-Profile (*Default*, *Focus*, *AI-First*), eigene Snippets unter `~/.config/codecraft/snippets.json` und JSON-Export/-Import der Einstellungen.
- **Auto-Save und Undo/Redo** - Integrierte Undo-/Redo-Stacks, umschaltbares automatisches Speichern, automatische Klammerergänzung und persistente UI-Einstellungen.

### 🧩 LSP, DAP, Git und integriertes Terminal

- **LSP Power-Ups und Remote SSH** - Laufende `publishDiagnostics`-Abfrage mit anklickbarem Problems-Panel, Format-on-Save, Umbenennen (`F2`), Referenzen (`Shift+F12`), Code Actions (`Ctrl+.`) und Remote-SSH-LSP über `stdio`.
- **Nativer DAP-Client** - Debugger-Voreinstellungen für `codelldb`, `debugpy`, `delve`, `gdb` und `lldb`, inklusive bedingter Breakpoints und Trefferbedingungen.
- **Integrierte Git-Funktionen** - Branch-Wechsel und -Erstellung, Stash Push/Pop, Staging und Unstaging, Side-by-Side- und Unified-Diff, Hunk-Staging, Commits, Sync und Repository-Klonen direkt aus der Seitenleiste.
- **Echtes PTY-Terminal** - Integrierte Shell im größenveränderbaren unteren Panel neben *Problems*, *Output*, *Debug Console* und *Ports*.

### 🤖 Lokale und Multi-Provider-KI-Agenten

- **Agent-Chat-Panel** - Persistente Chat-Sitzungen pro Workspace, Verlaufsauswahl, `@<path>`-Dateikontext per Rechtsklick und Slash Commands.
- **Lokale KI mit Ollama/Bonsai** - Automatische Erkennung lokaler Server und Modelle, asynchrones Laden von Modellen sowie Unterstützung für entfernte Endpunkte im LAN.
- **Cloud-Presets und eigene Provider** - Schnellkonfigurationen für OpenRouter, Gemini, OpenAI und Anthropic; lokale Speicherung in `~/.config/codecraft/providers.json`.

| Modus | Verhalten |
|---|---|
| **Ask (Safe)** | Analysiert Code und schlägt Änderungen vor, ohne Dateien zu verändern oder Befehle auszuführen. |
| **Smart (Semi-Automatic)** | Führt Lese- und Suchoperationen automatisch aus und fragt vor Dateiänderungen oder Befehlen nach. |
| **Auto (Fully Automatic)** | Autonomer Planner-, Coder- und Reviewer-Workflow mit Tool-Aufrufen, Capability Gates (*Small*, *Medium*, *Large*), Kontextbudgets und Schreiblimits. |

### 🛡️ Sicherheit, Diagnose, Erweiterungen und Lokalisierung

- **Sandbox und Trust Gate** - Isolation über `bwrap` mit `--unshare-net`, schreibgeschützten Mounts, persistentem Workspace-Trust-Store (`/trust`, `/untrust`, Statusleisten-Badge) und Manifest-Signaturprüfung über `CODECRAFT_RELEASE_PUBKEY_HEX`.
- **CodeCraft Doctor** - Prüft lokale Toolchains, LSP-Server wie `rust-analyzer`, `pyright` und `clangd` sowie konfigurierte KI-Endpunkte.
- **Read-Only Self-Test** - Diagnose über `--self-test` oder `Ctrl+Alt+T` mit Ergebnissen als `PASS`, `WARN` oder `FAIL`, optional als JSON. Unterstützt die modulare Disziplin mit maximal 400 Zeilen pro Datei.
- **In-App-Updateprüfung** - Nicht blockierende SemVer-Prüfung gegen GitHub Releases unter *Help → Check for Updates...*.
- **Lokale Erweiterungen** - Erweiterungen in der Seitenleiste suchen und filtern; lokale Plugins unter `~/.codecraft/extensions/<id>/` vorbereiten.
- **Zweisprachige Oberfläche** - Sofortiger Wechsel zwischen Deutsch und Englisch über `assets/locales/` und `src/i18n.rs`, ohne Neustart.
- **Welcome Page und Walkthroughs** - Interaktives Onboarding für Workspace-Einrichtung, lokale KI-Konfiguration und Agentenmodi.

## 🏗️ Architektur

<details>
<summary><strong>Projektstruktur anzeigen</strong></summary>

| Pfad | Beschreibung |
|---|---|
| `src/main.rs` | Einstiegspunkt und CLI-Flags (`--self-test`, `--json`) |
| `src/model/` | Gemeinsamer IDE-State, Typen, Standardwerte und Methoden |
| `src/controller/` | Aktionen, Befehle, Profile, Agent Runtime und Backend-Logik |
| `src/lsp/` | LSP-Client, Protokoll, SSH-LSP und Aktionen (`F2`, `Shift+F12`, `Ctrl+.`) |
| `src/dap/` | Nativer Debug Adapter Protocol Client und Presets |
| `src/git/` | Git-Status, Branches, Stash, Diff-Parser, Hunk-Staging und Merge-Helfer |
| `src/sandbox/` | Sandbox-Isolation und persistenter Workspace-Trust-Store |
| `src/sync/` | Manifest-Synchronisierung und Signaturprüfung |
| `src/workspace_tools/` | Repository Map und budgetierte, Ignore-aware Scans |
| `src/chat_sessions.rs` | Persistente Chat-Sitzungen pro Workspace |
| `src/updater.rs` | Nicht blockierende SemVer-Updateprüfung über GitHub Releases |
| `src/self_test/` | Read-only Selbstdiagnose und Ergebnisoberfläche |
| `src/i18n.rs` | Zweisprachige Lokalisierung |
| `src/view.rs` | Oberster UI-Orchestrator |
| `src/ui/activity_bar.rs` | Linke Symbolleiste |
| `src/ui/editor/` | Multi-Group-Editor, Tabs, Web-Preview, Bildanzeige und `Ctrl+K` Inline Edit |
| `src/ui/chat/` | Agent-Chat-Kopfzeile, Composer und Nachrichten-Rendering |
| `src/ui/sidebar/` | Explorer, Suche, Git, Debugging und Erweiterungen |
| `src/ui/settings/` | Einstellungen für Sprache, Editor, Workbench und Barrierefreiheit |
| `src/ui/dialogs/` | Modale Dialoge, Doctor, Provider-Presets, Dokumentation und Plugin-Scaffolding |
| `src/ui/menus/` | Hauptmenü, Quick Pick und Hilfeaktionen |
| `src/ui/bottom_panel/` | Größenveränderbares Panel für Terminal, Problems, Output und Ports |
| `src/ui/status_bar/` | Untere Statusleiste |
| `src/ui/welcome.rs` | Welcome Page und interaktive Walkthroughs |

</details>

## ⚙️ Konfigurationspfade

| Pfad | Zweck |
|---|---|
| `~/.config/codecraft/providers.json` | Cloud-Presets, API-Schlüssel und eigene LLM-Endpunkte |
| `~/.config/codecraft/snippets.json` | Eigene Code-Snippets |
| `~/.codecraft/extensions/<id>/` | Lokale Plugin-Struktur mit `package.json`, `README.md`, `theme.json` und `snippets.json` |
| `.codecraft/remote.json` | Optionale Remote-SSH-LSP-Konfiguration für den Workspace |

## 📦 Installation

Lade das aktuelle Linux-Paket (`.deb`, `.tar.gz`) oder Windows-Paket (`.zip`) aus den [GitHub Releases](https://github.com/MrSyreal/CodeCraft/releases) herunter und prüfe vor der Installation die Prüfsumme.

### Debian/Ubuntu

```bash
sha256sum -c SHA256SUMS.txt
sudo dpkg -i codecraft_0.2.1_amd64.deb
```

> [!IMPORTANT]
> Ersetze Links und Paketnamen bei Bedarf durch die tatsächlichen Dateinamen des jeweiligen Releases.

## 🔨 Aus dem Quellcode bauen

### Voraussetzungen unter Debian/Ubuntu

```bash
sudo apt-get update
sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev pkg-config
```

### Öffentlicher Read-only-Build

```bash
cargo run --no-default-features
```

### Optimierter Release-Build

```bash
cargo build --release --no-default-features
cargo run --release
```

### Read-only Self-Test

```bash
# Textausgabe
cargo run --no-default-features -- --self-test

# JSON-Ausgabe
cargo run --no-default-features -- --self-test --json
```

## 🌐 Remote-SSH-LSP

Konfiguriere Remote-LSP entweder im Workspace über:

```text
.codecraft/remote.json
```

oder über die Umgebungsvariable:

```bash
export CODECRAFT_REMOTE_SSH="your-remote-configuration"
```

### Windows (Cross-Build via `mingw-w64`)

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt-get update && sudo apt-get install -y mingw-w64

CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc \
  cargo build --release --no-default-features --target x86_64-pc-windows-gnu
```
## 🔐 Datenschutz und lokale Daten

CodeCraft verfolgt einen **Local-first-Ansatz**. Provider-Konfigurationen, Chat-Sitzungen, Snippets und Workspace-Einstellungen werden lokal gespeichert. Bei Cloud-Providern gelten zusätzlich deren jeweilige Datenschutz- und Nutzungsbedingungen.

> [!WARNING]
> Teile Konfigurationsdateien mit API-Schlüsseln niemals öffentlich und committe sie nicht in dein Repository.

## 📄 Lizenz

Dieses Projekt ist dual lizenziert unter:

- [MIT License](LICENSE-MIT)
- [Apache License 2.0](LICENSE-APACHE)

Du kannst die Lizenz gemäß den jeweiligen Bedingungen auswählen.

---

<div align="center">

Entwickelt von [René Wallburg (MrSyreal)](https://github.com/MrSyreal)

**CodeCraft - native, schnell und local-first.**

</div>
