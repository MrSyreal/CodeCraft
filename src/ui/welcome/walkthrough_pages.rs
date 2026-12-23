use eframe::egui::{self, Color32, Margin, RichText, Rounding, Stroke};
use crate::model::CodeCraftModel;


use super::*;

pub(super) fn render_page(ui: &mut egui::Ui, m: &mut CodeCraftModel, ctx: &egui::Context) {
    let _ = ctx;
    match m.welcome_page {
                    1 => {
                        ui.add_space(16.0);
                        ui.horizontal(|ui| {
                            ui.add_space(24.0);
                            if ui
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new("Erste Schritte mit CodeCraft").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Set up your workspace cleanly and learn the key workflows right from the start.", "Richte deinen Workspace sauber ein und lerne die wichtigsten Abläufe von Anfang an kennen.")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("1. Open Project Folder (Workspace)", "1. Projektordner (Workspace) öffnen"), m.strings.tr("Click 'Open Folder' in the Explorer on the left to mount a local project directory. You will then see the full folder tree and can open files with a single click.", "Klicke links im Explorer auf 'Ordner öffnen', um ein lokales Projektverzeichnis einzubinden. Danach siehst du die komplette Ordnerstruktur und kannst Dateien direkt mit einem Klick öffnen.")),
                                    (m.strings.tr("2. Create & edit files", "2. Dateien anlegen & bearbeiten"), m.strings.tr("Use the '+' in the tab bar or Ctrl+N to create a new tab anytime. Syntax highlighting, line numbers and image preview (.png, .jpg, .webp) work automatically.", "Über das '+' in der Tab-Leiste oder Strg+N legst du jederzeit eine neue Registerkarte an. Syntax-Highlighting, Zeilennummern und die Bild-Vorschau (.png, .jpg, .webp) greifen automatisch.")),
                                    (m.strings.tr("3. Customize your layout", "3. Layout an deine Arbeitsweise anpassen"), m.strings.tr("Sidebar, right agent panel and bottom terminal work independently so you can keep code, AI output and build logs in view.", "Seitenleiste, Agenten-Panel rechts und Terminal unten lassen sich unabhängig nutzen, sodass du beim Programmieren sowohl Code als auch KI-Ausgaben und Build-Logs im Blick behältst.")),
                                    (m.strings.tr("4. Configuration & data privacy", "4. Konfiguration & Datenhoheit"), m.strings.tr("All provider settings are stored locally in ~/.config/codecraft/providers.json. You work directly on your system with no cloud requirement.", "Alle Anbieter-Einstellungen werden lokal in ~/.config/codecraft/providers.json gespeichert. Du arbeitest ohne Zwang zur Cloud direkt auf deinem System.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new("Grundlagen erlernen").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Get a detailed overview of navigation, tabs, and daily tools.", "Verschaffe dir einen detaillierten Überblick über Navigation, Registerkarten und tägliche Werkzeuge.")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Tabs & context menus", "Registerkarten & Kontextmenüs"), m.strings.tr("Right-click any tab for Close, Close Others, Close Right, Close Saved and Close All. Use the '…' menu on the right to control the editor group.", "Ein Rechtsklick auf jede Registerkarte öffnet das Kontextmenü mit 'Schließen', 'Andere schließen', 'Rechts schließen', 'Gespeicherte schließen' und 'Alle schließen'. Über das '…'-Menü ganz rechts steuerst du die gesamte Editorengruppe.")),
                                    (m.strings.tr("Welcome page & subpages", "Willkommensseite & Unterseiten"), m.strings.tr("The welcome page stays accessible via its tab and moves to the background once you open a file or select another tab. Close it with ×.", "Die Willkommensseite bleibt über ihren Tab erreichbar und schaltet automatisch in den Hintergrund, sobald du eine Datei öffnest oder einen anderen Tab anklickst. Mit dem ×-Symbol kannst du sie schließen.")),
                                    (m.strings.tr("Find, replace & navigation", "Suchen, Ersetzen & Navigation"), m.strings.tr("Use Ctrl+F / Ctrl+H to search in the active file, Ctrl+Shift+F for global workspace search, and Ctrl+G to jump to a line number.", "Nutze Strg+F / Strg+H für die Suche in der aktuellen Datei, Strg+Umschalt+F für die globale Suche über den gesamten Workspace und Strg+G, um direkt zu einer Zeilennummer zu springen.")),
                                    (m.strings.tr("Extensibility & APIs", "Erweiterbarkeit & APIs"), m.strings.tr("Connect CodeCraft to local models or external cloud APIs to explain, refactor or generate code.", "Verbinde CodeCraft mit lokalen Modellen oder externen Cloud-APIs, um Code erklären, refaktorisieren oder generieren zu lassen.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new(m.strings.tr("Local AI & APIs (Ollama)", "Lokale KI & APIs (Ollama)")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new("Verwalte lokale Ollama-Instanzen, lade beliebige Modelle nach und binde Cloud-Anbieter zentral ein.").size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Automatic Ollama Detection", "Automatische Ollama-Erkennung"), m.strings.tr("In the 'Local AI' tab, CodeCraft automatically checks whether Ollama is installed and running. If needed, you can start the service or pull models directly from the UI.", "Im Tab 'Lokale KI' prüft CodeCraft automatisch, ob Ollama installiert ist und ob der Server läuft. Bei Bedarf kannst du den Dienst starten oder Modelle direkt aus der Oberfläche heraus anstoßen.")),
                                    (m.strings.tr("Download Custom Models (Pull)", "Eigene Modelle herunterladen (Pull)"), m.strings.tr("Just enter a model name (e.g. qwen2.5-coder:7b or llama3:latest). The download runs asynchronously in the background so the editor stays responsive.", "Gib einfach einen Modellnamen (z. B. qwen2.5-coder:7b oder llama3:latest) ein. Der Download läuft asynchron im Hintergrund, damit der Editor währenddessen voll bedienbar bleibt.")),
                                    (m.strings.tr("Cloud Presets & Custom Providers", "Cloud-Presets & eigene Provider"), m.strings.tr("Use the 'Presets' tab to add providers like OpenRouter, Gemini, OpenAI, or Claude in a few clicks. Your API keys are stored locally in ~/.config/codecraft/providers.json.", "Über den Tab 'Presets' fügst du Anbieter wie OpenRouter, Gemini, OpenAI oder Claude mit wenigen Klicks hinzu. Deine API-Keys werden lokal in ~/.config/codecraft/providers.json gespeichert.")),
                                    (m.strings.tr("Network & Remote Endpoints", "Netzwerk- & Remote-Endpoints"), m.strings.tr("In addition to localhost:11434, you can configure remote Ollama servers on your local network – ideal when a dedicated server handles the workload.", "Du kannst neben localhost:11434 auch eigene Ollama-Server im Heimnetz eintragen – ideal, wenn ein dedizierter Server die Rechenlast übernimmt.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                                ui.add_space(6.0);
                                if ui
                                    .add(egui::Button::new(RichText::new(m.strings.tr("Open API Manager (Local AI)", "API-Manager (Lokale KI) öffnen")).color(Color32::WHITE)).fill(crate::ui::theme::current(ui.ctx()).accent))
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
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new(m.strings.tr("AI Agents & Autopilot", "KI-Agenten & Autopilot")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Control precisely how autonomously AI agents may work in your project.", "Steuere präzise, wie selbstständig die KI-Agenten in deinem Projekt arbeiten dürfen.")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Mode: Ask (Safe)", "Modus: Fragen (Sicher)"), m.strings.tr("Ideal for understanding and reviewing: the agent analyzes code, answers questions, and suggests changes without modifying files or running commands on its own.", "Ideal zum Verstehen und Prüfen: Der Agent analysiert Code, beantwortet Fragen und schlägt konkrete Änderungen vor, ohne Dateien oder Befehle selbstständig auszuführen.")),
                                    (m.strings.tr("Mode: Smart (Semi-Automatic)", "Modus: Smart (Halbautomatisch)"), m.strings.tr("Read and search operations run uninterrupted. Before writing files or executing terminal commands, the agent asks for your confirmation.", "Lese- und Suchvorgänge laufen ohne Unterbrechung durch. Vor schreibenden Dateiänderungen oder Terminal-Befehlen holt der Agent deine Bestätigung ein.")),
                                    (m.strings.tr("Mode: Auto (Fully Automatic)", "Modus: Auto (Vollautomatisch)"), m.strings.tr("Planner, Coder, and Reviewer autonomously complete multi-step tasks including tool calls – ideal for larger refactorings.", "Planner, Coder und Reviewer arbeiten zusammenhängende Aufgaben inklusive Tool-Aufrufen selbstständig ab – perfekt für größere Refaktorierungen.")),
                                    (m.strings.tr("Role Breakdown", "Rollenverteilung"), m.strings.tr("The Planner breaks the task into clear steps, the Coder implements the changes, and the Reviewer checks the result for errors or inconsistencies.", "Der Planner zerlegt die Aufgabe in klare Schritte, der Coder setzt die Änderungen um und der Reviewer kontrolliert das Ergebnis auf Fehler oder Unstimmigkeiten.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new(m.strings.tr("Terminal & Build Workflows", "Terminal & Build-Workflows")).size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Use full shell power directly inside the editor without constantly switching windows.", "Nutze die volle Shell-Power direkt im Editor, ohne ständig das Fenster wechseln zu müssen.")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (title, desc) in [
                                    (m.strings.tr("Integrated PTY terminal", "Integriertes PTY-Terminal"), m.strings.tr("A real shell session is available at the bottom to run cargo run, git status, Python scripts or system commands in your project context.", "Im unteren Bereich steht eine echte Shell-Sitzung bereit. Damit führst du cargo run, git status, Python-Skripte oder Systembefehle direkt im aktuellen Projektkontext aus.")),
                                    (m.strings.tr("Async background commands", "Asynchrone Hintergrundbefehle"), m.strings.tr("Long-running tasks like model downloads or builds never block the UI—you can keep navigating your code.", "Zeitintensive Aufgaben wie Modell-Downloads oder lange Kompilierungen blockieren die grafische Oberfläche nicht – du kannst währenddessen weiter im Code navigieren.")),
                                    ("Direkte Fehlerkontrolle", "Compiler-Meldungen und Warnungen erscheinen unmittelbar im Terminal, sodass du Zeilennummern und Dateinamen sofort wiederfindest."),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(title).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).text_bright));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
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
                                .button(RichText::new(m.strings.tr("← Back to Overview", "← Zurück zur Übersicht")).color(crate::ui::theme::current(ui.ctx()).accent))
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
                                ui.label(RichText::new("Debuggen & Tests").size(26.0).strong().color(crate::ui::theme::current(ui.ctx()).text_bright));
                                ui.add_space(6.0);
                                ui.label(RichText::new(m.strings.tr("Isolate bugs systematically and trace execution flow line by line.", "Grenze Fehler systematisch ein und verfolge den Programmfluss Zeile für Zeile.")).size(13.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                ui.add_space(18.0);
                                for (keys, desc) in [
                                    (m.strings.tr("F5 – Start / Continue", "F5 – Starten / Fortsetzen"), m.strings.tr("Starts the debugger or continues execution to the next breakpoint.", "Startet den Debugger oder setzt die Ausführung bis zum nächsten Breakpoint fort.")),
                                    (m.strings.tr("F10 – Step Over", "F10 – Step Over"), m.strings.tr("Executes the current line without stepping into called functions.", "Führt die aktuelle Zeile aus, ohne in aufgerufene Funktionen hineinzuspringen.")),
                                    (m.strings.tr("F11 – Step Into", "F11 – Step Into"), m.strings.tr("Steps directly into the called function to inspect its logic.", "Springt direkt in die aufgerufene Funktion hinein, um deren Logik im Detail zu prüfen.")),
                                ] {
                                    egui::Frame::none()
                                        .fill(crate::ui::theme::current(ui.ctx()).bg_chrome)
                                        .rounding(Rounding::same(6.0))
                                        .stroke(Stroke::new(1.0_f32, BORDER))
                                        .inner_margin(Margin::same(14.0))
                                        .show(ui, |ui| {
                                            ui.set_max_width(600.0);
                                            ui.label(RichText::new(keys).strong().size(14.0).color(crate::ui::theme::current(ui.ctx()).accent));
                                            ui.add_space(5.0);
                                            ui.label(RichText::new(desc).size(12.5).color(crate::ui::theme::current(ui.ctx()).text_muted));
                                        });
                                    ui.add_space(10.0);
                                }
                            });
                    }
        _ => {}
    }
}
