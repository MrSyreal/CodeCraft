use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke, Vec2};
use crate::commands::Command;
use crate::controller;
use crate::model::{BottomTab, CodeCraftModel, SidebarMode};

const BG_BUTTON_BLUE: Color32 = Color32::from_rgb(0, 120, 212);
const BORDER: Color32 = Color32::from_rgb(43, 43, 43);
const ACCENT_BLUE: Color32 = Color32::from_rgb(55, 148, 255);
const TEXT_MUTED: Color32 = Color32::from_rgb(157, 157, 157);
const TEXT_BRIGHT: Color32 = Color32::from_rgb(204, 204, 204);

pub fn render(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
            egui::ScrollArea::vertical().id_salt("welcome_scroll").show(ui, |ui| {
                match m.welcome_page {
                    1 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Erste Schritte mit CodeCraft").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Set up your workspace cleanly and learn the key workflows right from the start.", "Richte deinen Workspace sauber ein und lerne die wichtigsten Abläufe von Anfang an kennen.")).size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("1. Open Project Folder (Workspace)", "1. Projektordner (Workspace) öffnen"), m.strings.tr("Click 'Open Folder' in the Explorer on the left to mount a local project directory. You will then see the full folder tree and can open files with a single click.", "Klicke links im Explorer auf 'Ordner öffnen', um ein lokales Projektverzeichnis einzubinden. Danach siehst du die komplette Ordnerstruktur und kannst Dateien direkt mit einem Klick öffnen.")),
                                    (m.strings.tr("2. Create & edit files", "2. Dateien anlegen & bearbeiten"), m.strings.tr("Use the '+' in the tab bar or Ctrl+N to create a new tab anytime. Syntax highlighting, line numbers and image preview (.png, .jpg, .webp) work automatically.", "Über das '+' in der Tab-Leiste oder Strg+N legst du jederzeit eine neue Registerkarte an. Syntax-Highlighting, Zeilennummern und die Bild-Vorschau (.png, .jpg, .webp) greifen automatisch.")),
                                    (m.strings.tr("3. Customize your layout", "3. Layout an deine Arbeitsweise anpassen"), m.strings.tr("Sidebar, right agent panel and bottom terminal work independently so you can keep code, AI output and build logs in view.", "Seitenleiste, Agenten-Panel rechts und Terminal unten lassen sich unabhängig nutzen, sodass du beim Programmieren sowohl Code als auch KI-Ausgaben und Build-Logs im Blick behältst.")),
                                    (m.strings.tr("4. Configuration & data privacy", "4. Konfiguration & Datenhoheit"), m.strings.tr("All provider settings are stored locally in ~/.config/codecraft/providers.json. You work directly on your system with no cloud requirement.", "Alle Anbieter-Einstellungen werden lokal in ~/.config/codecraft/providers.json gespeichert. Du arbeitest ohne Zwang zur Cloud direkt auf deinem System.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    2 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Grundlagen erlernen").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Get a detailed overview of navigation, tabs, and daily tools.", "Verschaffe dir einen detaillierten Überblick über Navigation, Registerkarten und tägliche Werkzeuge.")).size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Tabs & context menus", "Registerkarten & Kontextmenüs"), m.strings.tr("Right-click any tab for Close, Close Others, Close Right, Close Saved and Close All. Use the '…' menu on the right to control the editor group.", "Ein Rechtsklick auf jede Registerkarte öffnet das Kontextmenü mit 'Schließen', 'Andere schließen', 'Rechts schließen', 'Gespeicherte schließen' und 'Alle schließen'. Über das '…'-Menü ganz rechts steuerst du die gesamte Editorengruppe.")),
                                    (m.strings.tr("Welcome page & subpages", "Willkommensseite & Unterseiten"), m.strings.tr("The welcome page stays accessible via its tab and moves to the background once you open a file or select another tab. Close it with ×.", "Die Willkommensseite bleibt über ihren Tab erreichbar und schaltet automatisch in den Hintergrund, sobald du eine Datei öffnest oder einen anderen Tab anklickst. Mit dem ×-Symbol kannst du sie schließen.")),
                                    (m.strings.tr("Find, replace & navigation", "Suchen, Ersetzen & Navigation"), m.strings.tr("Use Ctrl+F / Ctrl+H to search in the active file, Ctrl+Shift+F for global workspace search, and Ctrl+G to jump to a line number.", "Nutze Strg+F / Strg+H für die Suche in der aktuellen Datei, Strg+Umschalt+F für die globale Suche über den gesamten Workspace und Strg+G, um direkt zu einer Zeilennummer zu springen.")),
                                    (m.strings.tr("Extensibility & APIs", "Erweiterbarkeit & APIs"), m.strings.tr("Connect CodeCraft to local models or external cloud APIs to explain, refactor or generate code.", "Verbinde CodeCraft mit lokalen Modellen oder externen Cloud-APIs, um Code erklären, refaktorisieren oder generieren zu lassen.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .button(m.strings.tr("Open AI Providers & APIs", "KI-Anbieter & APIs öffnen"))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                }
                            });
                    }
                    3 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.tr("Local AI & APIs (Ollama)", "Lokale KI & APIs (Ollama)")).size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Verwalte lokale Ollama-Instanzen, lade beliebige Modelle nach und binde Cloud-Anbieter zentral ein.").size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Automatic Ollama Detection", "Automatische Ollama-Erkennung"), m.strings.tr("In the 'Local AI' tab, CodeCraft automatically checks whether Ollama is installed and running. If needed, you can start the service or pull models directly from the UI.", "Im Tab 'Lokale KI' prüft CodeCraft automatisch, ob Ollama installiert ist und ob der Server läuft. Bei Bedarf kannst du den Dienst starten oder Modelle direkt aus der Oberfläche heraus anstoßen.")),
                                    (m.strings.tr("Download Custom Models (Pull)", "Eigene Modelle herunterladen (Pull)"), m.strings.tr("Just enter a model name (e.g. qwen2.5-coder:7b or llama3:latest). The download runs asynchronously in the background so the editor stays responsive.", "Gib einfach einen Modellnamen (z. B. qwen2.5-coder:7b oder llama3:latest) ein. Der Download läuft asynchron im Hintergrund, damit der Editor währenddessen voll bedienbar bleibt.")),
                                    (m.strings.tr("Cloud Presets & Custom Providers", "Cloud-Presets & eigene Provider"), m.strings.tr("Use the 'Presets' tab to add providers like OpenRouter, Gemini, OpenAI, or Claude in a few clicks. Your API keys are stored locally in ~/.config/codecraft/providers.json.", "Über den Tab 'Presets' fügst du Anbieter wie OpenRouter, Gemini, OpenAI oder Claude mit wenigen Klicks hinzu. Deine API-Keys werden lokal in ~/.config/codecraft/providers.json gespeichert.")),
                                    (m.strings.tr("Network & Remote Endpoints", "Netzwerk- & Remote-Endpoints"), m.strings.tr("In addition to localhost:11434, you can configure remote Ollama servers on your local network – ideal when a dedicated server handles the workload.", "Du kannst neben localhost:11434 auch eigene Ollama-Server im Heimnetz eintragen – ideal, wenn ein dedizierter Server die Rechenlast übernimmt.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .add(egui::Button::new(RichText::new(m.strings.tr("Open API Manager (Local AI)", "API-Manager (Lokale KI) öffnen")).color(Color32::WHITE)).fill(BG_BUTTON_BLUE))
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    m.show_api_dialog = true;
                                    m.api_dialog_tab = 2;
                                }
                            });
                    }
                    4 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.tr("AI Agents & Autopilot", "KI-Agenten & Autopilot")).size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Control precisely how autonomously AI agents may work in your project.", "Steuere präzise, wie selbstständig die KI-Agenten in deinem Projekt arbeiten dürfen.")).size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Mode: Ask (Safe)", "Modus: Fragen (Sicher)"), m.strings.tr("Ideal for understanding and reviewing: the agent analyzes code, answers questions, and suggests changes without modifying files or running commands on its own.", "Ideal zum Verstehen und Prüfen: Der Agent analysiert Code, beantwortet Fragen und schlägt konkrete Änderungen vor, ohne Dateien oder Befehle selbstständig auszuführen.")),
                                    (m.strings.tr("Mode: Smart (Semi-Automatic)", "Modus: Smart (Halbautomatisch)"), m.strings.tr("Read and search operations run uninterrupted. Before writing files or executing terminal commands, the agent asks for your confirmation.", "Lese- und Suchvorgänge laufen ohne Unterbrechung durch. Vor schreibenden Dateiänderungen oder Terminal-Befehlen holt der Agent deine Bestätigung ein.")),
                                    (m.strings.tr("Mode: Auto (Fully Automatic)", "Modus: Auto (Vollautomatisch)"), m.strings.tr("Planner, Coder, and Reviewer autonomously complete multi-step tasks including tool calls – ideal for larger refactorings.", "Planner, Coder und Reviewer arbeiten zusammenhängende Aufgaben inklusive Tool-Aufrufen selbstständig ab – perfekt für größere Refaktorierungen.")),
                                    (m.strings.tr("Role Breakdown", "Rollenverteilung"), m.strings.tr("The Planner breaks the task into clear steps, the Coder implements the changes, and the Reviewer checks the result for errors or inconsistencies.", "Der Planner zerlegt die Aufgabe in klare Schritte, der Coder setzt die Änderungen um und der Reviewer kontrolliert das Ergebnis auf Fehler oder Unstimmigkeiten.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    5 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new(m.strings.tr("Terminal & Build Workflows", "Terminal & Build-Workflows")).size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Use full shell power directly inside the editor without constantly switching windows.", "Nutze die volle Shell-Power direkt im Editor, ohne ständig das Fenster wechseln zu müssen.")).size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Integrated PTY terminal", "Integriertes PTY-Terminal"), m.strings.tr("A real shell session is available at the bottom to run cargo run, git status, Python scripts or system commands in your project context.", "Im unteren Bereich steht eine echte Shell-Sitzung bereit. Damit führst du cargo run, git status, Python-Skripte oder Systembefehle direkt im aktuellen Projektkontext aus.")),
                                    (m.strings.tr("Async background commands", "Asynchrone Hintergrundbefehle"), m.strings.tr("Long-running tasks like model downloads or builds never block the UI—you can keep navigating your code.", "Zeitintensive Aufgaben wie Modell-Downloads oder lange Kompilierungen blockieren die grafische Oberfläche nicht – du kannst währenddessen weiter im Code navigieren.")),
                                    ("Direkte Fehlerkontrolle", "Compiler-Meldungen und Warnungen erscheinen unmittelbar im Terminal, sodass du Zeilennummern und Dateinamen sofort wiederfindest."),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(Color32::WHITE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    6 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(ACCENT_BLUE))
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                m.welcome_page = 0;
                            }
                        });
                        ui.add_space(20.0);
                        egui::Frame::none()
                            .inner_margin(Margin::symmetric(36.0, 8.0))
                            .show(ui, |ui| {
                                ui.label(RichText::new("Debuggen & Tests").size(26.0).strong().color(Color32::WHITE));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Isolate bugs systematically and trace execution flow line by line.", "Grenze Fehler systematisch ein und verfolge den Programmfluss Zeile für Zeile.")).size(13.5).color(TEXT_MUTED));
                                ui.add_space(18.0);
                                for (keys, desc) in [
                                    (m.strings.tr("F5 – Start / Continue", "F5 – Starten / Fortsetzen"), m.strings.tr("Starts the debugger or continues execution to the next breakpoint.", "Startet den Debugger oder setzt die Ausführung bis zum nächsten Breakpoint fort.")),
                                    (m.strings.tr("F10 – Step Over", "F10 – Step Over"), m.strings.tr("Executes the current line without stepping into called functions.", "Führt die aktuelle Zeile aus, ohne in aufgerufene Funktionen hineinzuspringen.")),
                                    (m.strings.tr("F11 – Step Into", "F11 – Step Into"), m.strings.tr("Steps directly into the called function to inspect its logic.", "Springt direkt in die aufgerufene Funktion hinein, um deren Logik im Detail zu prüfen.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(Color32::from_rgb(34, 36, 42))
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(keys).strong().size(14.0).color(ACCENT_BLUE));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(TEXT_MUTED));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
                    _ => {

                ui.add_space(28.0);
                ui.vertical_centered(|ui| {
                    if let Some(tex) = &m.logo_tex {
                        let size = tex.size_vec2();
                        let max_w = 480.0_f32.min(ui.available_width() * 0.75);
                        let aspect = if size.x > 0.0 { size.y / size.x } else { 1.0 };
                        ui.image((tex.id(), Vec2::new(max_w, max_w * aspect)));
                    }
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new(m.strings.tr("Welcome to CodeCraft", "Willkommen bei CodeCraft"))
                            .size(26.0)
                            .strong()
                            .color(Color32::WHITE),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            m.strings.tr(
                                "Your cross-platform IDE with local AI agents, real PTY terminal, syntax highlighting and built-in debugger.",
                                m.strings.tr("Your cross-platform IDE with local AI agents, real PTY terminal, syntax highlighting, and integrated debugger.", "Deine plattformübergreifende IDE mit lokalen KI-Agenten, echtem PTY-Terminal, Syntax-Highlighting und integriertem Debugger."),
                            ),
                        )
                        .size(13.5)
                        .color(TEXT_MUTED),
                    );
                });

                ui.add_space(28.0);
                ui.columns(2, |cols| {
                    // Linke Spalte: Schnellstart-Aktionen
                    cols[0].label(RichText::new(m.strings.tr("Start", "Start")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[0].add_space(8.0);
                    if cols[0]
                        .add(
                            egui::Button::new(RichText::new(m.strings.tr("📁 Open Folder", "📁 Ordner öffnen")).color(Color32::WHITE))
                                .fill(BG_BUTTON_BLUE),
                        )
                        .clicked()
                    {
                        controller::execute_command(m, Command::OpenFolder, ctx);
                    }
                    cols[0].add_space(6.0);
                    if cols[0].button(m.strings.tr("💻 Open PTY Terminal", "💻 PTY-Terminal öffnen")).clicked() {
                        m.show_bottom_panel = true;
                        m.bottom_tab = BottomTab::Terminal;
                        { let ws = m.workspace_root.clone(); m.active_pty_mut().start(ws.as_deref()); }
                    }
                    if cols[0].button(m.strings.tr("🔍 Search in Workspace (Ctrl+Shift+F)", "🔍 Im Workspace suchen (Strg+Umschalt+F)")).clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Search;
                    }
                    if cols[0].button(m.strings.tr("🐞 Open Debug & Tests", "🐞 Debuggen & Tests öffnen")).clicked() {
                        m.show_left_sidebar = true;
                        m.sidebar_mode = SidebarMode::Debug;
                    }

                    // Rechte Spalte: Kurze Einführung & Shortcuts
                    cols[1].label(RichText::new(m.strings.tr("Get Started", "Erste Schritte")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(8.0);
                    cols[1].label(RichText::new(m.strings.tr("1. Open a project folder in the Explorer on the left.", "1. Öffne links einen Projektordner im Explorer.")).color(TEXT_BRIGHT));
                    cols[1].label(RichText::new(m.strings.tr("2. Select a file – highlighting & suggestions start automatically.", "2. Wähle eine Datei – Highlighting & Vorschläge starten automatisch.")).color(TEXT_BRIGHT));
                    cols[1].label(RichText::new(m.strings.tr("3. Use the AI agents on the right (Planner, Coder, Reviewer).", "3. Nutze die KI-Agenten rechts (Planner, Coder, Reviewer).")).color(TEXT_BRIGHT));
                    cols[1].add_space(16.0);

                    cols[1].label(RichText::new(m.strings.tr("Key Shortcuts", "Wichtige Tastenkürzel")).size(16.0).strong().color(TEXT_BRIGHT));
                    cols[1].add_space(6.0);
                    for (keys, desc) in [
                        (m.strings.tr("Ctrl + F / H", "Strg + F / H"), m.strings.tr("Find & Replace", "Suchen & Ersetzen")),
                        (m.strings.tr("Ctrl + Shift + F", "Strg + Umschalt + F"), m.strings.tr("Global Search", "Globale Suche")),
                        (m.strings.tr("Ctrl + G", "Strg + G"), m.strings.tr("Go to Line", "Gehe zu Zeile")),
                        ("Tab / ↑↓", m.strings.tr("Autocomplete", "Autovervollständigung")),
                        ("F5 / F10 / F11", m.strings.tr("Debug / Over / Into", "Debuggen / Over / Into")),
                    ] {
                        cols[1].horizontal(|ui| {
                            ui.monospace(RichText::new(keys).color(ACCENT_BLUE).size(11.5));
                            ui.label(RichText::new(format!("– {}", desc)).color(TEXT_MUTED).size(11.5));
                        });
                    }
                });
                        ui.add_space(24.0);
                        ui.separator();
                        ui.add_space(16.0);
                        ui.label(RichText::new(m.strings.tr("Walkthroughs", "Exemplarische Vorgehensweisen")).size(18.0).strong().color(Color32::WHITE));
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            for (page_id, icon, title, sub, badge) in [
                                (1u8, "01", m.strings.tr("Getting Started with CodeCraft", "Erste Schritte mit CodeCraft"), m.strings.tr("Open project folders, use the explorer, create files and set up your workflow", "Projektordner öffnen, Explorer nutzen, Dateien anlegen und den Workflow einrichten"), None),
                                (2u8, "02", m.strings.tr("Learn the Fundamentals", "Grundlagen erlernen"), m.strings.tr("Tabs, context menus, global search and key shortcuts", "Registerkarten, Kontextmenüs, globale Suche und die wichtigsten Tastenkürzel"), None),
                                (3u8, "03", m.strings.tr("Local AI & APIs (Ollama)", "Lokale KI & APIs (Ollama)"), m.strings.tr("Auto-detect Ollama, download models and manage cloud providers", "Ollama automatisch erkennen, Modelle herunterladen und Cloud-Anbieter verwalten"), Some(m.strings.tr("New", m.strings.tr("New", "Neu")))),
                                (4u8, "04", m.strings.tr("AI Agents & Autopilot", "KI-Agenten & Autopilot"), m.strings.tr("Ask, Smart and Auto modes as well as Planner, Coder and Reviewer roles", "Arbeitsmodi Fragen, Smart und Auto sowie die Rollen Planner, Coder und Reviewer"), None),
                                (5u8, "05", m.strings.tr("Terminal & Build Workflows", "Terminal & Build-Workflows"), m.strings.tr("Integrated PTY terminal, Cargo builds, Git and background downloads", "Integriertes PTY-Terminal, Cargo-Builds, Git und Hintergrund-Downloads"), None),
                                (6u8, "06", m.strings.tr("Debug & Tests", "Debuggen & Tests"), m.strings.tr("Set breakpoints, step with F5/F10/F11 and locate bugs", "Breakpoints setzen, Schritt-für-Schritt-Steuerung mit F5/F10/F11 und Fehler finden"), None),
                            ] {
                                let resp = egui::Frame::none()
                                    .fill(Color32::from_rgb(34, 36, 42))
                                    .rounding(Rounding::same(6.0))
                                    .stroke(Stroke::new(1.0_f32, BORDER))
                                    .inner_margin(Margin::symmetric(14.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.set_min_width(520.0);
                                        ui.set_max_width(520.0);
                                        ui.horizontal(|ui| {
                                            let (icon_rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                                            let p = ui.painter();
                                            p.rect_filled(icon_rect, Rounding::same(5.0), Color32::from_rgb(24, 48, 72));
                                            let c = icon_rect.center();
                                            let stroke = Stroke::new(1.5_f32, ACCENT_BLUE);
                                            match page_id {
                                                1 => {
                                                    // Stern / Plus-Diamond (Erste Schritte)
                                                    p.line_segment([c + egui::vec2(0.0, -6.5), c + egui::vec2(0.0, 6.5)], stroke);
                                                    p.line_segment([c + egui::vec2(-6.5, 0.0), c + egui::vec2(6.5, 0.0)], stroke);
                                                    p.line_segment([c + egui::vec2(-4.5, -4.5), c + egui::vec2(4.5, 4.5)], Stroke::new(1.2_f32, ACCENT_BLUE));
                                                    p.line_segment([c + egui::vec2(-4.5, 4.5), c + egui::vec2(4.5, -4.5)], Stroke::new(1.2_f32, ACCENT_BLUE));
                                                }
                                                2 => {
                                                    // Buch / Doppelseite (Grundlagen)
                                                    let r = egui::Rect::from_center_size(c, egui::vec2(13.0, 10.0));
                                                    p.rect_stroke(r, Rounding::same(1.5), stroke);
                                                    p.line_segment([c + egui::vec2(0.0, -5.0), c + egui::vec2(0.0, 5.0)], stroke);
                                                }
                                                3 => {
                                                    // KI-Knoten / Ollama (Lokale KI & APIs)
                                                    p.circle_stroke(c, 5.5, stroke);
                                                    p.circle_filled(c, 2.0, ACCENT_BLUE);
                                                    p.circle_filled(c + egui::vec2(0.0, -7.5), 1.3, ACCENT_BLUE);
                                                    p.circle_filled(c + egui::vec2(0.0, 7.5), 1.3, ACCENT_BLUE);
                                                }
                                                4 => {
                                                    // Blitz (KI-Agenten & Autopilot)
                                                    let pts = vec![
                                                        c + egui::vec2(1.5, -7.0),
                                                        c + egui::vec2(-4.0, 0.5),
                                                        c + egui::vec2(0.5, 0.5),
                                                        c + egui::vec2(-1.5, 7.0),
                                                        c + egui::vec2(4.0, -0.5),
                                                        c + egui::vec2(-0.5, -0.5),
                                                    ];
                                                    p.add(egui::Shape::closed_line(pts, stroke));
                                                }
                                                5 => {
                                                    // Terminal >_
                                                    p.line_segment([c + egui::vec2(-6.0, -4.0), c + egui::vec2(-1.5, 0.0)], stroke);
                                                    p.line_segment([c + egui::vec2(-1.5, 0.0), c + egui::vec2(-6.0, 4.0)], stroke);
                                                    p.line_segment([c + egui::vec2(0.5, 4.0), c + egui::vec2(6.0, 4.0)], stroke);
                                                }
                                                _ => {
                                                    // Breakpoint / Ziel (Debuggen & Tests)
                                                    p.circle_stroke(c, 6.0, stroke);
                                                    p.circle_filled(c, 2.8, Color32::from_rgb(244, 135, 113));
                                                }
                                            }
                                            let _ = icon;
                                            ui.add_space(4.0);
                                            ui.vertical(|ui| {
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(title).strong().size(13.5).color(Color32::WHITE));
                                                    if let Some(tag) = badge {
                                                        ui.add_space(6.0);
                                                        egui::Frame::none()
                                                            .fill(ACCENT_BLUE)
                                                            .rounding(Rounding::same(3.0))
                                                            .inner_margin(Margin::symmetric(5.0, 1.0))
                                                            .show(ui, |ui| {
                                                                ui.label(RichText::new(tag).size(10.0).color(Color32::WHITE));
                                                            });
                                                    }
                                                });
                                                ui.label(RichText::new(sub).size(11.5).color(TEXT_MUTED));
                                            });
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                                if resp.clicked() {
                                    m.welcome_page = page_id;
                                }
                                ui.add_space(8.0);
                            }
                        });
                        ui.add_space(24.0);
                    }
                }
            });
}
