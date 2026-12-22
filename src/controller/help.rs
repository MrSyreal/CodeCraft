use crate::editor::EditorTab;
use crate::model::CodeCraftModel;
use eframe::egui;


pub fn open_url_in_browser(m: &mut CodeCraftModel, url: &str) {
    #[cfg(target_os = "macos")]
    let launcher = "open";
    #[cfg(target_os = "windows")]
    let launcher = "cmd";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let launcher = "xdg-open";

    let mut cmd = std::process::Command::new(launcher);
    #[cfg(target_os = "windows")]
    cmd.args(["/C", "start", "", url]);
    #[cfg(not(target_os = "windows"))]
    cmd.arg(url);

    match cmd.spawn() {
        Ok(_) => {
            m.status_message = format!("{} {}", m.strings.tr("Opened:", "Geöffnet:"), url);
        }
        Err(e) => {
            m.status_message = format!("{} {}", m.strings.tr("Browser error:", "Browser-Fehler:"), e);
        }
    }
}

fn open_help_tab(m: &mut CodeCraftModel, title: &str, content: String) {
    if let Some(existing_idx) = m.tabs.iter().position(|t| t.path.is_none() && t.title == title) {
        m.tabs[existing_idx].content = content;
        m.tabs[existing_idx].dirty = false;
        m.tabs[existing_idx].sync_rope();
        m.active_tab = existing_idx;
        m.welcome_active = false;
        if let Some(g) = m.groups.get_mut(m.active_group) {
            if let Some(pos) = g.tabs.iter().position(|&i| i == existing_idx) {
                g.active_tab = pos;
            } else {
                g.tabs.push(existing_idx);
                g.active_tab = g.tabs.len() - 1;
            }
        }
        return;
    }

    let mut tab = EditorTab::new_untitled(0);
    tab.title = title.to_string();
    tab.content = content;
    tab.dirty = false;
    tab.sync_rope();
    m.tabs.push(tab);
    let idx = m.tabs.len() - 1;
    m.active_tab = idx;
    m.welcome_active = false;
    if let Some(g) = m.groups.get_mut(m.active_group) {
        g.tabs.push(idx);
        g.active_tab = g.tabs.len() - 1;
    }
}

pub fn help_open_playground(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Editor Playground.rs", "Editor-Playground.rs");
    let body = m.strings.tr(
        "// CodeCraft Interactive Editor Playground\n// Try out your shortcuts and menu actions here:\n//  - Alt+Z: Toggle Word Wrap\n//  - F9: Toggle Breakpoint on current line\n//  - Edit -> Toggle Line/Block Comment\n//  - Selection -> Move/Copy Line Up/Down\n//  - Type `div.card` or `ul>li*3` and trigger Emmet: Expand Abbreviation\n\nfn greet(name: &str) -> String {\n    format!(\"Hello, {}! Welcome to CodeCraft.\", name)\n}\n\nfn main() {\n    let msg = greet(\"Developer\");\n    println!(\"{}\", msg);\n}\n",
        "// CodeCraft Interaktiver Editor-Playground\n// Probiere hier direkt Shortcuts und Menü-Aktionen aus:\n//  - Alt+Z: Zeilenumbruch umschalten\n//  - F9: Haltepunkt an aktueller Zeile umschalten\n//  - Bearbeiten -> Zeilen-/Blockkommentar umschalten\n//  - Auswahl -> Zeile nach oben/unten verschieben & kopieren\n//  - Tippe `div.card` oder `ul>li*3` und starte Emmet: Abkürzung erweitern\n\nfn begruessung(name: &str) -> String {\n    format!(\"Hallo, {}! Willkommen in CodeCraft.\", name)\n}\n\nfn main() {\n    let text = begruessung(\"Entwickler\");\n    println!(\"{}\", text);\n}\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_shortcuts_ref(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Keyboard Shortcuts.md", "Tastenkombinationen.md");
    let body = m.strings.tr(
        "# CodeCraft Keyboard Shortcuts\n\n## File\n- Ctrl+N — New Text File\n- Ctrl+O — Open File\n- Ctrl+K Ctrl+O — Open Folder\n- Ctrl+S — Save\n- Ctrl+Shift+S — Save As\n- Ctrl+W — Close Editor\n- Ctrl+Q — Exit\n\n## Edit & Selection\n- Ctrl+Z / Ctrl+Y — Undo / Redo\n- Ctrl+X / Ctrl+C / Ctrl+V — Cut / Copy / Paste\n- Ctrl+F / Ctrl+H — Find / Replace\n- Ctrl+Shift+F — Find in Files\n- Ctrl+A — Select All\n- Ctrl+D — Jump to Next Occurrence\n\n## View & Go\n- Ctrl+Shift+P — Command Palette\n- Ctrl+B — Toggle Primary Side Bar\n- Ctrl+J — Toggle Bottom Panel\n- Ctrl+Alt+I — Toggle Agent Chat\n- Alt+Z — Toggle Word Wrap\n- Ctrl+P — Go to File\n- Ctrl+G — Go to Line/Column\n- F12 — Go to Definition\n- F8 / Shift+F8 — Next / Previous Problem\n- Alt+F3 — Next Git Change\n\n## Run & Terminal\n- F5 — Start Debugging / Run\n- Ctrl+F5 — Run Active File\n- F9 — Toggle Breakpoint\n- Ctrl+Shift+B — Run Build Task\n",
        "# CodeCraft Tastenkombinationen\n\n## Datei\n- STRG+N — Neue Textdatei\n- STRG+O — Datei öffnen\n- STRG+K STRG+O — Ordner öffnen\n- STRG+S — Speichern\n- STRG+UMSCHALT+S — Speichern unter\n- STRG+W — Editor schließen\n- STRG+Q — Beenden\n\n## Bearbeiten & Auswahl\n- STRG+Z / STRG+Y — Rückgängig / Wiederholen\n- STRG+X / STRG+C / STRG+V — Ausschneiden / Kopieren / Einfügen\n- STRG+F / STRG+H — Suchen / Ersetzen\n- STRG+UMSCHALT+F — In Dateien suchen\n- STRG+A — Alles auswählen\n- STRG+D — Nächstes Vorkommen anspringen\n\n## Anzeigen & Gehe zu\n- STRG+UMSCHALT+P — Befehlspalette\n- STRG+B — Primäre Seitenleiste umschalten\n- STRG+J — Unteres Panel umschalten\n- STRG+ALT+I — Agent-Chat umschalten\n- ALT+Z — Zeilenumbruch umschalten\n- STRG+P — Gehe zu Datei\n- STRG+G — Gehe zu Zeile/Spalte\n- F12 — Gehe zu Definition\n- F8 / UMSCHALT+F8 — Nächstes / Vorheriges Problem\n- ALT+F3 — Nächste Git-Änderung\n\n## Ausführen & Terminal\n- F5 — Debugging / Ausführen starten\n- STRG+F5 — Aktive Datei ausführen\n- F9 — Haltepunkt umschalten\n- STRG+UMSCHALT+B — Buildaufgabe ausführen\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_release_notes(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Release Notes.md", "Versionshinweise.md");
    let body = m.strings.tr(
        "# CodeCraft v0.1.0 — Release Notes\n\n- Pure Rust / egui native IDE (no Electron, local-first)\n- Bilingual UI (English / German) with live language switching\n- Full VS Code-style menu bar with cascading submenus & hover switching\n- Split editor groups, syntax highlighting (syntect) & Word Wrap\n- Interactive gutter with breakpoints, Git diff markers & diagnostics\n- Integrated PTY terminal with build task & active file runner\n- Built-in AI Agent window with Ask / Smart / Auto modes & Ollama support\n",
        "# CodeCraft v0.1.0 — Versionshinweise\n\n- Native Rust-/egui-IDE (ohne Electron, Local-First)\n- Zweisprachige Oberfläche (Deutsch / Englisch) ohne Neustart umschaltbar\n- Vollständige Menüleiste im VS-Code-Design mit kaskadierenden Untermenüs & Hover-Wechsel\n- Geteilte Editor-Gruppen, Syntax-Highlighting (syntect) & Zeilenumbruch\n- Interaktiver Gutter mit Haltepunkten, Git-Diff-Markierungen & Diagnosen\n- Integriertes PTY-Terminal mit Build- & Datei-Ausführung\n- Eingebautes KI-Agent-Fenster mit Ask / Smart / Auto Modi & Ollama-Unterstützung\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_tips(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Tips and Tricks.md", "Tipps und Tricks.md");
    let body = m.strings.tr(
        "# CodeCraft Tips & Tricks\n\n1. **Quick File Switch:** Press Ctrl+P or click the top search bar to jump to any workspace file.\n2. **Word Wrap:** Press Alt+Z anytime to wrap long lines.\n3. **Run Active File:** Use Terminal -> Run Active File (or Ctrl+F5) to run Rust, Python, JS, Go, C/C++ or Shell files directly in the integrated PTY.\n4. **Smart Comments:** Edit -> Toggle Line Comment automatically picks `//`, `#`, `--` or `<!-- -->` based on the file extension.\n5. **Local AI Agents:** Switch between Ask, Smart and Auto modes in the right Agent panel.\n",
        "# CodeCraft Tipps & Tricks\n\n1. **Schnell zwischen Dateien wechseln:** Drücke STRG+P oder klicke oben auf die Suchleiste.\n2. **Zeilenumbruch:** Mit ALT+Z schaltest du jederzeit den Zeilenumbruch um.\n3. **Aktive Datei ausführen:** Über Terminal -> Aktive Datei ausführen (oder STRG+F5) laufen Rust-, Python-, JS-, Go-, C/C++- und Shell-Dateien direkt im PTY-Terminal.\n4. **Intelligente Kommentare:** Zeilenkommentar umschalten wählt automatisch `//`, `#`, `--` oder `<!-- -->` passend zur Dateiendung.\n5. **Lokale KI-Agenten:** Im rechten Agent-Panel kannst du jederzeit zwischen Ask, Smart und Auto wechseln.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_accessibility(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Accessibility.md", "Barrierefreiheit.md");
    let body = m.strings.tr(
        "# Accessibility in CodeCraft\n\n- **High-Contrast Dark Theme:** Clear contrast ratios across menus, tabs, gutter and editor.\n- **Keyboard Navigation:** Full shortcut support for File, Edit, View, Go, Run and Terminal.\n- **Scalable UI Font:** Native system NotoSans (13px) & DejaVuSansMono (13.5px) rendering.\n- **Word Wrap (Alt+Z):** Prevents horizontal scrolling for long lines.\n",
        "# Barrierefreiheit in CodeCraft\n\n- **Kontrastreiches Dark-Theme:** Klare Lesbarkeit in Menüs, Tabs, Gutter und Editor.\n- **Tastatursteuerung:** Umfangreiche Shortcuts für Datei, Bearbeiten, Anzeigen, Gehe zu, Ausführen und Terminal.\n- **Klare Systemschriften:** Native Darstellung mit NotoSans (13 px) & DejaVuSansMono (13,5 px).\n- **Zeilenumbruch (ALT+Z):** Vermeidet horizontales Scrollen bei langen Zeilen.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_license(m: &mut CodeCraftModel) {
    let title = m.strings.tr("LICENSE.txt", "LIZENZ.txt");
    let body = "CodeCraft — Dual-Licensed under MIT OR Apache-2.0\nCopyright (c) René Wallburg (MrSyreal)\n\nPermission is hereby granted, free of charge, to any person obtaining a copy\nof this software and associated documentation files (the \"Software\"), to deal\nin the Software without restriction, including without limitation the rights\nto use, copy, modify, merge, publish, distribute, sublicense, and/or sell\ncopies of the Software, subject to the MIT or Apache-2.0 license terms.\n\nTHE SOFTWARE IS PROVIDED \"AS IS\", WITHOUT WARRANTY OF ANY KIND.\n\nRepository: https://github.com/MrSyreal/CodeCraft\n";
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_privacy(m: &mut CodeCraftModel) {
    let title = m.strings.tr("Privacy Statement.md", "Datenschutz.md");
    let body = m.strings.tr(
        "# CodeCraft Privacy Statement\n\n- **Local-First & Zero Telemetry:** CodeCraft does not collect, track or transmit usage telemetry.\n- **Local Config:** Settings and provider presets are stored locally under `~/.config/codecraft/`.\n- **Optional Cloud AI:** Network requests are only made when you explicitly query an external AI provider or search Open VSX.\n",
        "# CodeCraft Datenschutzbestimmungen\n\n- **Local-First & Keine Telemetrie:** CodeCraft erfasst und versendet keinerlei Nutzungs- oder Telemetriedaten.\n- **Lokale Konfiguration:** Einstellungen und Provider-Presets liegen ausschließlich lokal unter `~/.config/codecraft/`.\n- **Optionale Cloud-KI:** Netzwerkverbindungen erfolgen nur dann, wenn du explizit einen externen KI-Anbieter nutzt oder Open VSX durchsuchst.\n",
    );
    open_help_tab(m, title, body.to_string());
}

pub fn help_open_process_explorer(m: &mut CodeCraftModel) {
    let pid = std::process::id();
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    let mut rss = String::from("n/a");
    let mut threads = String::from("n/a");
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(v) = line.strip_prefix("VmRSS:") {
                rss = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("Threads:") {
                threads = v.trim().to_string();
            }
        }
    }
    let ws = m
        .workspace_root
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "-".to_string());
    let bp_count: usize = m.debug.breakpoints.values().map(|s| s.len()).sum();

    let report = format!(
        "=== CodeCraft Process Explorer ===\n\nPID:              {}\nExecutable:       {}\nMemory (VmRSS):   {}\nThreads:          {}\nWorkspace:        {}\nOpen Tabs:        {}\nEditor Groups:    {}\nBreakpoints:      {}\nAuto Save:        {}\nWord Wrap:        {}\n",
        pid, exe, rss, threads, ws, m.tabs.len(), m.groups.len(), bp_count, m.auto_save, m.word_wrap
    );
    open_help_tab(m, m.strings.tr("Process Explorer.txt", "Prozess-Explorer.txt"), report);
}

#[allow(unused_variables)]
pub fn is_devtools_enabled(ctx: &egui::Context) -> bool {
    #[cfg(debug_assertions)]
    {
        ctx.style().debug.debug_on_hover
    }
    #[cfg(not(debug_assertions))]
    {
        false
    }
}

#[allow(unused_variables)]
pub fn help_toggle_devtools(m: &mut CodeCraftModel, ctx: &egui::Context) {
    #[cfg(debug_assertions)]
    {
        let next = !ctx.style().debug.debug_on_hover;
        ctx.style_mut(|s| s.debug.debug_on_hover = next);
        m.status_message = if next {
            m.strings.tr("Developer Tools (egui inspector) enabled.", "Entwicklungstools (egui-Inspektor) aktiviert.").to_string()
        } else {
            m.strings.tr("Developer Tools disabled.", "Entwicklungstools deaktiviert.").to_string()
        };
    }
    #[cfg(not(debug_assertions))]
    {
        help_open_process_explorer(m);
        m.status_message = m.strings.tr(
            "egui Inspector is only available in debug builds (cargo run); opened Process Explorer instead.",
            "Der egui-Inspektor ist nur im Debug-Build (cargo run) aktiv; Prozess-Explorer wurde geöffnet.",
        ).to_string();
    }
}

