use eframe::egui::{self, Color32, RichText};
use crate::git::merge::{find_conflicts, resolve_all_conflicts, resolve_conflict, ConflictChoice};
use crate::model::CodeCraftModel;

pub(super) fn render_merge_view(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.git.show_merge_view {
        return;
    }
    let active_idx = m
        .groups
        .get(m.active_group)
        .and_then(|g| g.tabs.get(g.active_tab).copied())
        .unwrap_or(m.active_tab);
    let Some(tab_content) = m.tabs.get(active_idx).map(|t| t.content.clone()) else {
        m.git.show_merge_view = false;
        return;
    };
    let conflicts = find_conflicts(&tab_content);
    let mut open = true;
    let mut resolve_one: Option<(usize, ConflictChoice)> = None;
    let mut resolve_all: Option<ConflictChoice> = None;

    egui::Window::new(format!(
        "{} ({})",
        m.strings.tr("3-Way Merge View", "3-Wege-Merge-Ansicht"),
        conflicts.len()
    ))
    .collapsible(false)
    .default_size([840.0, 440.0])
    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
    .open(&mut open)
    .show(ctx, |ui| {
        if conflicts.is_empty() {
            ui.label(m.strings.tr(
                "No merge conflicts in active file.",
                "Keine Merge-Konflikte in der aktiven Datei.",
            ));
            return;
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(m.strings.tr("Resolve all:", "Alle auflösen:")).strong().size(11.5));
            if ui.small_button(m.strings.tr("All Current", "Alle Current")).clicked() {
                resolve_all = Some(ConflictChoice::Current);
            }
            if ui.small_button(m.strings.tr("All Incoming", "Alle Incoming")).clicked() {
                resolve_all = Some(ConflictChoice::Incoming);
            }
            if ui.small_button(m.strings.tr("All Both", "Alle Beide")).clicked() {
                resolve_all = Some(ConflictChoice::Both);
            }
        });
        ui.separator();

        egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
            for (idx, c) in conflicts.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("#{} ({}–{})", idx + 1, c.start_line + 1, c.end_line + 1))
                            .strong()
                            .size(11.5),
                    );
                    if ui.small_button("Current").clicked() {
                        resolve_one = Some((idx, ConflictChoice::Current));
                    }
                    if ui.small_button("Incoming").clicked() {
                        resolve_one = Some((idx, ConflictChoice::Incoming));
                    }
                    if ui.small_button(m.strings.tr("Both", "Beide")).clicked() {
                        resolve_one = Some((idx, ConflictChoice::Both));
                    }
                });
                ui.columns(3, |cols| {
                    cols[0].label(RichText::new("Current (HEAD)").strong().color(Color32::from_rgb(137, 209, 133)));
                    cols[0].monospace(c.current.join("\n"));
                    cols[1].label(RichText::new("Base").strong().color(Color32::from_rgb(200, 180, 120)));
                    let base_txt = if c.base.is_empty() { "(—)".to_string() } else { c.base.join("\n") };
                    cols[1].monospace(base_txt);
                    cols[2].label(RichText::new("Incoming").strong().color(Color32::from_rgb(120, 185, 255)));
                    cols[2].monospace(c.incoming.join("\n"));
                });
                ui.separator();
            }
        });
    });

    if let Some(choice) = resolve_all {
        if let Some(tab) = m.tabs.get_mut(active_idx) {
            let (next, count) = resolve_all_conflicts(&tab.content, choice);
            tab.content = next;
            tab.sync_rope();
            tab.dirty = true;
            m.status_message = format!("{} Konflikt(e) aufgelöst.", count);
            m.git.show_merge_view = false;
        }
    } else if let Some((idx, choice)) = resolve_one {
        if let Some(tab) = m.tabs.get_mut(active_idx) {
            if let Some(next) = resolve_conflict(&tab.content, idx, choice) {
                tab.content = next;
                tab.sync_rope();
                tab.dirty = true;
                m.status_message = format!("Konflikt #{} aufgelöst.", idx + 1);
            }
        }
    } else if !open {
        m.git.show_merge_view = false;
    }
}
