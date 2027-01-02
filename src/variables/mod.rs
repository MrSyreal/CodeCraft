use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum VarKind {
    #[default]
    Text,
    Number,
    Bool,
    Color,
    Secret,
}

impl VarKind {
    pub const ALL: [Self; 5] = [Self::Text, Self::Number, Self::Bool, Self::Color, Self::Secret];

    pub fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Number => "Number",
            Self::Bool => "Bool",
            Self::Color => "Color",
            Self::Secret => "Secret",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectVar {
    pub key: String,
    pub value: String,
    #[serde(default)]
    pub kind: VarKind,
    #[serde(default)]
    pub export_env: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectVars {
    pub items: Vec<ProjectVar>,
    #[serde(skip)]
    pub loaded_workspace: Option<PathBuf>,
    #[serde(skip)]
    pub draft_key: String,
    #[serde(skip)]
    pub draft_val: String,
    #[serde(skip)]
    pub draft_kind: VarKind,
}

impl Default for ProjectVars {
    fn default() -> Self {
        Self {
            items: vec![
                ProjectVar { key: "app_name".into(), value: "CodeCraft App".into(), kind: VarKind::Text, export_env: true },
                ProjectVar { key: "primary_color".into(), value: "#3b82f6".into(), kind: VarKind::Color, export_env: false },
                ProjectVar { key: "surface_bg".into(), value: "#1e293b".into(), kind: VarKind::Color, export_env: false },
                ProjectVar { key: "api_url".into(), value: "http://127.0.0.1:8080".into(), kind: VarKind::Text, export_env: true },
            ],
            loaded_workspace: None,
            draft_key: String::new(),
            draft_val: String::new(),
            draft_kind: VarKind::Text,
        }
    }
}

impl ProjectVars {
    pub fn store_path(workspace: &Path) -> PathBuf {
        workspace.join(".codecraft").join("vars.json")
    }

    pub fn ensure_loaded(&mut self, workspace: Option<&Path>) {
        let Some(ws) = workspace else { return };
        if self.loaded_workspace.as_deref() == Some(ws) {
            return;
        }
        self.loaded_workspace = Some(ws.to_path_buf());
        let p = Self::store_path(ws);
        if let Ok(raw) = std::fs::read_to_string(p) {
            if let Ok(items) = serde_json::from_str::<Vec<ProjectVar>>(&raw) {
                self.items = items;
            }
        }
    }

    pub fn save(&self, workspace: Option<&Path>) {
        let Some(ws) = workspace else { return };
        let p = Self::store_path(ws);
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.items) {
            let _ = std::fs::write(p, json);
        }
    }

    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>, kind: VarKind) {
        let k = key.into().trim().to_string();
        if k.is_empty() {
            return;
        }
        let v = value.into();
        if let Some(existing) = self.items.iter_mut().find(|x| x.key == k) {
            existing.value = v;
            existing.kind = kind;
        } else {
            self.items.push(ProjectVar {
                key: k,
                value: v,
                kind,
                export_env: !matches!(kind, VarKind::Color),
            });
        }
    }

    /// Ersetzt alle `{{key}}`-Platzhalter durch die aktuellen Projektvariablen.
    pub fn resolve_template(&self, input: &str) -> String {
        if !crate::ui::settings::live::vars_resolve_templates() || !input.contains("{{") {
            return input.to_string();
        }
        let mut out = input.to_string();
        for item in &self.items {
            let needle = format!("{{{{{}}}}}", item.key);
            if out.contains(&needle) {
                out = out.replace(&needle, &item.value);
            }
        }
        out
    }

    /// Liefert alle für Terminal / Live-Stage / Debugger freigegebenen Umgebungsvariablen.
    #[allow(dead_code)]
    pub fn to_env_map(&self) -> HashMap<String, String> {
        if !crate::ui::settings::live::vars_export_env() { return HashMap::new(); }
        self.items
            .iter()
            .filter(|v| v.export_env)
            .map(|v| (v.key.to_ascii_uppercase(), v.value.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_templates_and_exports_env() {
        let mut vars = ProjectVars::default();
        vars.set("accent", "#22c55e", VarKind::Color);
        assert_eq!(vars.resolve_template("Willkommen bei {{app_name}}!"), "Willkommen bei CodeCraft App!");
        assert_eq!(vars.resolve_template("{{accent}}"), "#22c55e");
        let env = vars.to_env_map();
        assert_eq!(env.get("APP_NAME").map(String::as_str), Some("CodeCraft App"));
        assert!(!env.contains_key("ACCENT"));
    }
}
