#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    En,
    De,
}

impl Default for Language {
    fn default() -> Self {
        Self::En
    }
}

pub struct Strings {
    pub lang: Language,
}

impl Default for Strings {
    fn default() -> Self {
        Self {
            lang: Language::default(),
        }
    }
}

impl Strings {
    pub fn tr<'a>(&self, en: &'a str, de: &'a str) -> &'a str {
        match self.lang {
            Language::En => en,
            Language::De => de,
        }
    }

    // --- File Tree & Explorer ---
    pub fn new_file_here(&self) -> &'static str { self.tr("New File Here...", "Neue Datei hier...") }
    pub fn new_folder_here(&self) -> &'static str { self.tr("New Folder Here...", "Neuer Ordner hier...") }
    pub fn rename(&self) -> &'static str { self.tr("Rename", "Umbenennen") }
    pub fn open(&self) -> &'static str { self.tr("Open", "Öffnen") }
    pub fn move_to(&self) -> &'static str { self.tr("Move To...", "Verschieben nach...") }

    // --- Top Menu & General ---
    pub fn run_debug(&self) -> &'static str { self.tr("Run / Debug", "Ausführen / Debuggen") }
    pub fn new_terminal(&self) -> &'static str { self.tr("New Terminal", "Neues Terminal") }
    pub fn help_about(&self) -> &'static str { self.tr("Help / About CodeCraft", "Hilfe / Über CodeCraft") }
    pub fn cancel(&self) -> &'static str { self.tr("Cancel", "Abbrechen") }
    pub fn close(&self) -> &'static str { self.tr("Close", "Schließen") }
    pub fn create(&self) -> &'static str { self.tr("Create", "Erstellen") }
    pub fn save_and_close(&self) -> &'static str { self.tr("Save & Close", "Speichern & Schließen") }
    pub fn discard(&self) -> &'static str { self.tr("Discard", "Verwerfen") }
    pub fn jump(&self) -> &'static str { self.tr("Go", "Springen") }

    // --- Agent / Diff / Tests ---
    pub fn reject(&self) -> &'static str { self.tr("Reject", "Ablehnen") }
    pub fn skip(&self) -> &'static str { self.tr("Skip", "Überspringen") }
    pub fn mark_passed(&self) -> &'static str { self.tr("✔ Mark as Passed", "✔ Als bestanden markieren") }
    pub fn mark_failed(&self) -> &'static str { self.tr("✖ Mark as Failed", "✖ Als fehlgeschlagen markieren") }
    pub fn reset(&self) -> &'static str { self.tr("○ Reset", "○ Zurücksetzen") }

    // --- Tabs & Editors ---
    #[allow(dead_code)]
    pub fn close_tab(&self) -> &'static str { self.tr("Close (Ctrl+W)", "Schließen (Strg+W)") }
    pub fn close_saved(&self) -> &'static str { self.tr("Close Saved (Ctrl+K U)", "Gespeicherte schließen (Strg+K U)") }
    pub fn close_all(&self) -> &'static str { self.tr("Close All (Ctrl+K W)", "Alle schließen (Strg+K W)") }
    #[allow(dead_code)]
    pub fn close_others(&self) -> &'static str { self.tr("Close Others", "Andere schließen") }
    #[allow(dead_code)]
    pub fn close_right(&self) -> &'static str { self.tr("Close to the Right", "Rechts schließen") }
    #[allow(dead_code)]
    pub fn show_open_editors(&self) -> &'static str { self.tr("Show Open Editors", "Geöffnete Editoren anzeigen") }
    #[allow(dead_code)]
    pub fn enable_preview_editors(&self) -> &'static str { self.tr("✓ Enable Preview Editors", "✓ Vorschau-Editoren aktivieren") }
    #[allow(dead_code)]
    pub fn lock_group(&self) -> &'static str { self.tr("Lock Group", "Gruppe sperren") }
    pub fn configure_editors(&self) -> &'static str { self.tr("Configure Editors", "Editoren konfigurieren") }

    // --- Dialogs & Labels ---
    pub fn relative_path_hint(&self) -> &'static str {
        self.tr(
            "Relative path in workspace (e.g. src/test.html or assets/img):",
            "Relativer Pfad im Workspace (z. B. src/test.html oder assets/img):",
        )
    }
    pub fn enter_line_number(&self) -> &'static str { self.tr("Enter line number:", "Zeilennummer eingeben:") }
    pub fn name_label(&self) -> &'static str { self.tr("Name:", "Name:") }
    pub fn name_optional_label(&self) -> &'static str { self.tr("Name (optional):", "Name (optional):") }
    pub fn type_label(&self) -> &'static str { self.tr("Type:", "Typ:") }
    pub fn id_folder_label(&self) -> &'static str { self.tr("ID (Folder):", "ID (Ordner):") }
    pub fn description_label(&self) -> &'static str { self.tr("Description:", "Beschreibung:") }
    pub fn base_url_label(&self) -> &'static str { self.tr("Base URL:", "Base URL:") }
    pub fn model_label(&self) -> &'static str { self.tr("Model:", "Modell:") }
    pub fn env_var_label(&self) -> &'static str { self.tr("ENV Var:", "ENV-Var:") }
    pub fn api_key_label(&self) -> &'static str { self.tr("API Key:", "API-Key:") }
    pub fn port_hint(&self) -> &'static str { self.tr("Port (e.g. 11434):", "Port (z. B. 11434):") }
    pub fn git_url_label(&self) -> &'static str { self.tr("GitHub / Git URL:", "GitHub- / Git-URL:") }
    pub fn target_folder_label(&self) -> &'static str { self.tr("Target Folder (optional):", "Zielordner (optional):") }

    // --- LLM / Ollama ---
    pub fn test_connection(&self) -> &'static str { self.tr("🔌 Test Connection", "🔌 Verbindung testen") }
    pub fn set_active_in_chat(&self) -> &'static str { self.tr("Set Active in Chat", "Als aktiv im Chat setzen") }
    pub fn add_openai_profile(&self) -> &'static str {
        self.tr(
            "+ Custom OpenAI-compatible Profile (LM Studio, vLLM, Proxy...)",
            "+ Eigenes OpenAI-kompatibles Profil (LM Studio, vLLM, Proxy...)",
        )
    }
    pub fn start_server(&self) -> &'static str { self.tr("▶ Start Server", "▶ Server starten") }
    pub fn custom_model_tag(&self) -> &'static str { self.tr("Custom Model Tag:", "Eigenes Modell-Tag:") }
    pub fn pull(&self) -> &'static str { self.tr("⬇ Pull", "⬇ Pull") }
}


impl Strings {
    fn config_path() -> Option<std::path::PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(std::path::PathBuf::from(home).join(".config").join("codecraft").join("language.txt"))
    }

    pub fn load_or_default() -> Self {
        let lang = Self::config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| match s.trim() {
                "de" => Language::De,
                _ => Language::En,
            })
            .unwrap_or_default();
        Self { lang }
    }

    pub fn set_lang(&mut self, lang: Language) {
        self.lang = lang;
        if let Some(path) = Self::config_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let code = match lang {
                Language::En => "en",
                Language::De => "de",
            };
            let _ = std::fs::write(path, code);
        }
    }
}
