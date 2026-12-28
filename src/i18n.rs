use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const EN_LOCALE_JSON: &str = include_str!("../assets/locales/en.json");
const DE_LOCALE_JSON: &str = include_str!("../assets/locales/de.json");

fn parse_locale_json(raw: &str) -> HashMap<String, String> {
    serde_json::from_str::<HashMap<String, String>>(raw).unwrap_or_default()
}

fn builtin_en() -> &'static HashMap<String, String> {
    static EN: OnceLock<HashMap<String, String>> = OnceLock::new();
    EN.get_or_init(|| parse_locale_json(EN_LOCALE_JSON))
}

fn builtin_de() -> &'static HashMap<String, String> {
    static DE: OnceLock<HashMap<String, String>> = OnceLock::new();
    DE.get_or_init(|| parse_locale_json(DE_LOCALE_JSON))
}

fn load_custom_locale_static(code: &str, path: PathBuf) -> Option<&'static HashMap<String, String>> {
    static CACHE: OnceLock<Mutex<HashMap<String, &'static HashMap<String, String>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(existing) = guard.get(code) {
            return Some(*existing);
        }
    }
    let raw = std::fs::read_to_string(path).ok()?;
    let leaked: &'static HashMap<String, String> = Box::leak(Box::new(parse_locale_json(&raw)));
    if let Ok(mut guard) = cache.lock() {
        guard.insert(code.to_string(), leaked);
    }
    Some(leaked)
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    En,
    De,
}

pub struct Strings {
    pub lang: Language,
    pub locale_code: String,
    custom_catalog: Option<&'static HashMap<String, String>>,
}

impl Default for Strings {
    fn default() -> Self {
        Self {
            lang: Language::default(),
            locale_code: "en".to_string(),
            custom_catalog: None,
        }
    }
}

impl Strings {
    /// Gibt den lokalisierten Text für einen JSON-Key zurück (Fallback: EN -> Key).
    pub fn get<'a>(&self, key: &'a str) -> &'a str {
        if let Some(custom) = self.custom_catalog {
            if let Some(val) = custom.get(key) {
                return val.as_str();
            }
        }
        let active = match self.lang {
            Language::En => builtin_en(),
            Language::De => builtin_de(),
        };
        if let Some(val) = active.get(key) {
            return val.as_str();
        }
        if let Some(val) = builtin_en().get(key) {
            return val.as_str();
        }
        key
    }

    /// Kurzform für `get(key)`.
    #[allow(dead_code)]
    pub fn t<'a>(&self, key: &'a str) -> &'a str {
        self.get(key)
    }

    /// Formatiert einen JSON-Key mit benannten Platzhaltern wie `{count}` oder `{name}`.
    #[allow(dead_code)]
    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut out = self.get(key).to_string();
        for (k, v) in args {
            out = out.replace(&format!("{{{k}}}"), v);
        }
        out
    }

    /// Ersetzt `{}` oder `{0}`, `{1}` Platzhalter in einem JSON-Key mit beliebigen Display-Werten.
    #[allow(dead_code)]
    pub fn fmt(&self, key: &str, args: &[&dyn std::fmt::Display]) -> String {
        let mut out = self.get(key).to_string();
        for (idx, arg) in args.iter().enumerate() {
            let val = arg.to_string();
            let numbered = format!("{{{idx}}}");
            if out.contains(&numbered) {
                out = out.replace(&numbered, &val);
            } else if let Some(pos) = out.find("{}") {
                out.replace_range(pos..pos + 2, &val);
            }
        }
        out
    }

    /// Übergangs-Helfer für bestehende Inline-EN/DE-Aufrufe (unterstützt auch Custom-JSON-Overrides).
    pub fn tr<'a>(&self, en: &'a str, de: &'a str) -> &'a str {
        if let Some(custom) = self.custom_catalog {
            if let Some(val) = custom.get(en) {
                return val.as_str();
            }
        }
        match self.lang {
            Language::En => en,
            Language::De => de,
        }
    }

    // --- File Tree & Explorer ---
    pub fn new_file_here(&self) -> &'static str { self.get("explorer.new_file_here") }
    pub fn new_folder_here(&self) -> &'static str { self.get("explorer.new_folder_here") }
    pub fn rename(&self) -> &'static str { self.get("explorer.rename") }
    pub fn open(&self) -> &'static str { self.get("explorer.open") }
    pub fn move_to(&self) -> &'static str { self.get("explorer.move_to") }

    // --- Top Menu & General ---
    pub fn cancel(&self) -> &'static str { self.get("common.cancel") }
    pub fn close(&self) -> &'static str { self.get("common.close") }
    pub fn create(&self) -> &'static str { self.get("common.create") }
    pub fn save_and_close(&self) -> &'static str { self.get("common.save_and_close") }
    pub fn discard(&self) -> &'static str { self.get("common.discard") }
    pub fn jump(&self) -> &'static str { self.get("common.go") }

    // --- Agent / Diff / Tests ---
    pub fn reject(&self) -> &'static str { self.get("agent.reject") }
    pub fn skip(&self) -> &'static str { self.get("agent.skip") }
    pub fn mark_passed(&self) -> &'static str { self.get("agent.mark_passed") }
    pub fn mark_failed(&self) -> &'static str { self.get("agent.mark_failed") }
    pub fn reset(&self) -> &'static str { self.get("agent.reset") }

    // --- Tabs & Editors ---
    #[allow(dead_code)]
    pub fn close_tab(&self) -> &'static str { self.get("editor.close_tab") }
    pub fn close_saved(&self) -> &'static str { self.get("editor.close_saved") }
    pub fn close_all(&self) -> &'static str { self.get("editor.close_all") }
    #[allow(dead_code)]
    pub fn close_others(&self) -> &'static str { self.get("editor.close_others") }
    #[allow(dead_code)]
    pub fn close_right(&self) -> &'static str { self.get("editor.close_right") }
    #[allow(dead_code)]
    pub fn show_open_editors(&self) -> &'static str { self.get("editor.show_open_editors") }
    #[allow(dead_code)]
    pub fn enable_preview_editors(&self) -> &'static str { self.get("editor.enable_preview_editors") }
    #[allow(dead_code)]
    pub fn lock_group(&self) -> &'static str { self.get("editor.lock_group") }
    pub fn configure_editors(&self) -> &'static str { self.get("editor.configure_editors") }

    // --- Dialogs & Labels ---
    pub fn relative_path_hint(&self) -> &'static str { self.get("dialog.relative_path_hint") }
    pub fn enter_line_number(&self) -> &'static str { self.get("dialog.enter_line_number") }
    pub fn name_label(&self) -> &'static str { self.get("dialog.name_label") }
    pub fn name_optional_label(&self) -> &'static str { self.get("dialog.name_optional_label") }
    pub fn type_label(&self) -> &'static str { self.get("dialog.type_label") }
    pub fn id_folder_label(&self) -> &'static str { self.get("dialog.id_folder_label") }
    pub fn description_label(&self) -> &'static str { self.get("dialog.description_label") }
    pub fn base_url_label(&self) -> &'static str { self.get("dialog.base_url_label") }
    pub fn model_label(&self) -> &'static str { self.get("dialog.model_label") }
    pub fn env_var_label(&self) -> &'static str { self.get("dialog.env_var_label") }
    pub fn api_key_label(&self) -> &'static str { self.get("dialog.api_key_label") }
    pub fn port_hint(&self) -> &'static str { self.get("dialog.port_hint") }
    pub fn git_url_label(&self) -> &'static str { self.get("dialog.git_url_label") }
    pub fn target_folder_label(&self) -> &'static str { self.get("dialog.target_folder_label") }

    // --- LLM / Ollama ---
    pub fn test_connection(&self) -> &'static str { self.get("llm.test_connection") }
    pub fn set_active_in_chat(&self) -> &'static str { self.get("llm.set_active_in_chat") }
    pub fn add_openai_profile(&self) -> &'static str { self.get("llm.add_openai_profile") }
    pub fn start_server(&self) -> &'static str { self.get("llm.start_server") }
    pub fn custom_model_tag(&self) -> &'static str { self.get("llm.custom_model_tag") }
    pub fn pull(&self) -> &'static str { self.get("llm.pull") }
}

impl Strings {
    fn config_dir() -> Option<PathBuf> {
        let home = std::env::var_os("HOME")?;
        Some(PathBuf::from(home).join(".config").join("codecraft"))
    }

    fn config_path() -> Option<PathBuf> {
        Some(Self::config_dir()?.join("language.txt"))
    }

    /// Ordner für zusätzliche Benutzer-/Community-Sprachpakete (`~/.config/codecraft/locales/*.json`).
    pub fn user_locales_dir() -> Option<PathBuf> {
        Some(Self::config_dir()?.join("locales"))
    }

    /// Listet alle eingebetteten + benutzerdefinierten JSON-Sprachpakete als `(code, Anzeigename)`.
    #[allow(dead_code)]
    pub fn available_locales() -> Vec<(String, String)> {
        let mut out = vec![
            ("en".to_string(), builtin_en().get("meta.native_name").cloned().unwrap_or_else(|| "English".into())),
            ("de".to_string(), builtin_de().get("meta.native_name").cloned().unwrap_or_else(|| "Deutsch".into())),
        ];
        if let Some(dir) = Self::user_locales_dir() {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|e| e.to_str()) != Some("json") {
                        continue;
                    }
                    let Some(code) = path.file_stem().and_then(|s| s.to_str()).map(|s| s.to_lowercase()) else {
                        continue;
                    };
                    if out.iter().any(|(c, _)| c == &code) {
                        continue;
                    }
                    let label = std::fs::read_to_string(&path)
                        .ok()
                        .map(|raw| parse_locale_json(&raw))
                        .and_then(|m| m.get("meta.native_name").or_else(|| m.get("meta.name")).cloned())
                        .unwrap_or_else(|| code.to_uppercase());
                    out.push((code, label));
                }
            }
        }
        out
    }

    pub fn load_or_default() -> Self {
        let code = Self::config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "en".to_string());
        let mut s = Self::default();
        s.apply_locale_code(&code, false);
        s
    }

    #[allow(dead_code)]
    pub fn set_lang(&mut self, lang: Language) {
        let code = match lang {
            Language::En => "en",
            Language::De => "de",
        };
        self.apply_locale_code(code, true);
    }

    #[allow(dead_code)]
    pub fn set_locale_code(&mut self, code: &str) {
        self.apply_locale_code(code, true);
    }

    fn apply_locale_code(&mut self, code: &str, persist: bool) {
        let norm = code.trim().to_lowercase();
        self.custom_catalog = None;
        match norm.as_str() {
            "de" => {
                self.lang = Language::De;
                self.locale_code = "de".to_string();
            }
            "en" => {
                self.lang = Language::En;
                self.locale_code = "en".to_string();
            }
            other => {
                self.lang = Language::En;
                self.locale_code = other.to_string();
                if let Some(path) = Self::user_locales_dir().map(|d| d.join(format!("{other}.json"))) {
                    self.custom_catalog = load_custom_locale_static(other, path);
                }
            }
        }
        if persist {
            if let Some(path) = Self::config_path() {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(path, &self.locale_code);
            }
        }
    }

    /// Validiert die eingebetteten EN/DE-JSON-Sprachpakete (für Unit-Tests & Self-Test).
    #[allow(dead_code)]
    pub fn validate_builtin_locales() -> Result<usize, String> {
        let en: HashMap<String, String> = serde_json::from_str(EN_LOCALE_JSON)
            .map_err(|e| format!("en.json invalid JSON: {e}"))?;
        let de: HashMap<String, String> = serde_json::from_str(DE_LOCALE_JSON)
            .map_err(|e| format!("de.json invalid JSON: {e}"))?;
        if en.is_empty() {
            return Err("en.json is empty".to_string());
        }
        let missing_in_de: Vec<&String> = en.keys().filter(|k| !de.contains_key(*k)).collect();
        let missing_in_en: Vec<&String> = de.keys().filter(|k| !en.contains_key(*k)).collect();
        if !missing_in_de.is_empty() || !missing_in_en.is_empty() {
            return Err(format!(
                "Locale key mismatch: missing_in_de={missing_in_de:?}, missing_in_en={missing_in_en:?}"
            ));
        }
        for (k, v) in en.iter().chain(de.iter()) {
            if v.trim().is_empty() {
                return Err(format!("Empty translation value for key '{k}'"));
            }
        }
        Ok(en.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_json_locales_have_100_percent_parity() {
        let count = Strings::validate_builtin_locales().expect("EN/DE JSON locales must match");
        assert!(count >= 40, "Expected at least 40 locale keys, got {count}");
    }

    #[test]
    fn switching_language_reads_from_json_packs() {
        let mut s = Strings::default();
        assert_eq!(s.cancel(), "Cancel");
        s.apply_locale_code("de", false);
        assert_eq!(s.cancel(), "Abbrechen");
        assert_eq!(s.get("nonexistent.key"), "nonexistent.key");
    }
}
