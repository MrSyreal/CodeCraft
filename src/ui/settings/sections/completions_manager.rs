use super::super::widgets::matches_setting;
use crate::completions::{
    ALL_LANGUAGES, language_slug, read_user_completion, user_completion_file, write_user_completion,
};
use eframe::egui;
use std::sync::Arc;

const TEMPLATE: &str = "{\n  \"extends\": [],\n  \"keywords\": [],\n  \"types\": [],\n  \"builtins\": [],\n  \"snippets\": []\n}\n";

#[derive(Clone, Default)]
struct CompletionEditorState {
    search: String,
    selected: Vec<String>,
    active: String,
    loaded: String,
    text: String,
    status: String,
}

fn languages() -> Vec<&'static str> {
    ALL_LANGUAGES
        .iter()
        .filter(|(_, code)| *code != "auto")
        .map(|(name, _)| *name)
        .collect()
}

pub(super) fn render(ui: &mut egui::Ui, ctx: &egui::Context, sc: super::SectionCtx<'_>) -> usize {
    let super::SectionCtx { cat, q, only_modified, .. } = sc;
    let searching = !q.is_empty() || only_modified;
    if !((searching || cat == 1)
        && matches_setting(
            q,
            "completions.userFile",
            &["completion", "vervollständigung", "autocomplete", "wörter", "keywords", "sprache", "language"],
        ))
    {
        return 0;
    }

    let id = egui::Id::new("completions_manager_state");
    let mut st: CompletionEditorState = ctx.data_mut(|d| d.get_temp(id)).unwrap_or_default();
    if st.active.is_empty() {
        st.active = "Rust".to_string();
        st.selected = vec!["Rust".to_string()];
    }

    ui.add_space(8.0);
    ui.heading("Vervollständigungs-Dateien");
    ui.label("Sprachen per Drag & Drop in die Auswahl ziehen. Ein Klick auf eine ausgewählte Sprache öffnet ihre Datei.");
    ui.add_space(4.0);

    ui.columns(2, |cols| {
        // Links: Suche und alle Sprachen als Drag-Quellen
        let left = &mut cols[0];
        left.label("Alle Sprachen");
        left.add(
            egui::TextEdit::singleline(&mut st.search)
                .hint_text("Sprache suchen …")
                .desired_width(f32::INFINITY),
        );
        egui::ScrollArea::vertical()
            .id_salt("cm_all_scroll")
            .max_height(300.0)
            .auto_shrink([false, false])
            .show(left, |ui| {
                let needle = st.search.to_lowercase();
                for name in languages() {
                    if !needle.is_empty() && !name.to_lowercase().contains(&needle) {
                        continue;
                    }
                    let already = st.selected.iter().any(|s| s == name);
                    let label = if already { format!("{name}  ✓") } else { name.to_string() };
                    ui.dnd_drag_source(egui::Id::new(("cm_src", name)), name.to_string(), |ui| {
                        ui.add(egui::Label::new(label).sense(egui::Sense::drag()));
                    });
                }
            });

        // Rechts: Ablagezone für die Auswahl
        let right = &mut cols[1];
        right.label(format!("Ausgewählt ({})", st.selected.len()));
        let frame = egui::Frame::group(right.style()).inner_margin(6.0);
        let (_, dropped) = right.dnd_drop_zone::<String, ()>(frame, |ui| {
            ui.set_min_height(300.0);
            if st.selected.is_empty() {
                ui.weak("Sprachen hierher ziehen");
            }
            let mut remove: Option<usize> = None;
            for (i, name) in st.selected.iter().enumerate() {
                ui.horizontal(|ui| {
                    if ui.button("✕").on_hover_text("Entfernen").clicked() {
                        remove = Some(i);
                    }
                    if ui.selectable_label(st.active == *name, name.as_str()).clicked() {
                        st.active = name.clone();
                    }
                });
            }
            if let Some(i) = remove {
                let gone = st.selected.remove(i);
                if st.active == gone {
                    st.active = st.selected.first().cloned().unwrap_or_default();
                }
            }
        });
        if let Some(payload) = dropped {
            let name: &String = Arc::as_ref(&payload);
            if !st.selected.iter().any(|s| s == name) {
                st.selected.push(name.clone());
                st.active = name.clone();
            }
        }
    });

    // Editor für die aktive Sprache
    if !st.active.is_empty() {
        let slug = language_slug(&st.active);
        if st.loaded != st.active {
            let existing = read_user_completion(slug);
            st.text = if existing.trim().is_empty() { TEMPLATE.to_string() } else { existing };
            st.loaded = st.active.clone();
            st.status.clear();
        }

        ui.add_space(6.0);
        match user_completion_file(slug) {
            Some(path) => ui.weak(format!("Datei ({}): {}", st.active, path.display())),
            None => ui.weak("Datei: HOME nicht gesetzt"),
        };
        egui::ScrollArea::vertical()
            .id_salt("cm_text_scroll")
            .max_height(260.0)
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut st.text)
                        .code_editor()
                        .desired_rows(14)
                        .desired_width(f32::INFINITY),
                );
            });
        ui.horizontal(|ui| {
            if ui.button("Speichern").clicked() {
                st.status = match write_user_completion(slug, &st.text) {
                    Ok(path) => format!("Gespeichert: {}", path.display()),
                    Err(e) => format!("Fehler: {e}"),
                };
            }
            if ui.button("Neu laden").clicked() {
                st.loaded.clear();
            }
            if ui.button("Vorlage einfügen").clicked() {
                st.text = TEMPLATE.to_string();
            }
        });
        if !st.status.is_empty() {
            ui.label(st.status.clone());
        }
    }
    ui.add_space(8.0);

    ctx.data_mut(|d| d.insert_temp(id, st));
    1
}
