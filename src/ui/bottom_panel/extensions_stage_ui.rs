use eframe::egui::{self, Color32, RichText};
use crate::events::EventKind;
use crate::model::CodeCraftModel;
use crate::wizards::{scaffold_wizard, WizardKind};

pub(super) fn render_events_wizards_db_strip(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    m: &mut CodeCraftModel,
) {
    let pal = crate::ui::theme::current(ctx);
    m.panel_dock.ensure_gui_widths();
    let _badges_len = crate::ui::gui_designer::DesignerTargetBadge::ALL.len();
    let dock_entry = m.panel_dock.entry_mut("extensions_strip");
    let _dock_w = dock_entry.width;
    let _float_rect = dock_entry.floating_rect;

    egui::CollapsingHeader::new(
        RichText::new(format!(
            "🧭 {} / {} / {}",
            m.strings.t("events.panel_title"),
            m.strings.tr("Wizards", "Assistenten"),
            m.strings.t("db.panel_title"),
        ))
        .small(),
    )
    .id_salt("cc_events_wizards_db")
    .default_open(false)
    .show(ui, |ui| {
        // --- Wizards ---
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("🧙").small());
            if m.wizard_state.project_name.is_empty() {
                m.wizard_state.project_name = "demo_app".into();
            }
            ui.add(
                egui::TextEdit::singleline(&mut m.wizard_state.project_name)
                    .desired_width(120.0),
            );
            let sel = m.wizard_state.selected.unwrap_or(WizardKind::Html5Game);
            egui::ComboBox::from_id_salt("cc_wizard_kind")
                .selected_text(m.strings.t(sel.i18n_key()))
                .width(150.0)
                .show_ui(ui, |ui| {
                    for kind in WizardKind::ALL {
                        if ui
                            .selectable_value(
                                &mut m.wizard_state.selected,
                                Some(kind),
                                m.strings.t(kind.i18n_key()),
                            )
                            .clicked()
                        {
                            m.wizard_state.step = 1;
                        }
                    }
                });
            if ui.small_button(format!("✨ {}", m.strings.t("wizard.create_btn"))).clicked() {
                let base = m
                    .workspace_root
                    .clone()
                    .unwrap_or_else(std::env::temp_dir);
                match scaffold_wizard(&base, sel, &m.wizard_state.project_name) {
                    Ok(entry) => {
                        m.wizard_state.last_created = Some(entry.clone());
                        m.wizard_state.status = format!("OK: {}", entry.display());
                        m.event_bus.emit(
                            EventKind::WizardCompleted,
                            "wizard",
                            format!("Created {}", entry.display()),
                        );
                        crate::controller::execute_command(
                            m,
                            crate::commands::Command::OpenFile {
                                path: entry.to_string_lossy().to_string(),
                            },
                            ctx,
                        );
                    }
                    Err(e) => {
                        m.wizard_state.status = e.clone();
                        m.event_bus.emit(EventKind::ErrorRaised, "wizard", e);
                    }
                }
            }
            if !m.wizard_state.status.is_empty() {
                ui.label(RichText::new(&m.wizard_state.status).small().color(pal.text_muted));
            }
        });

        ui.separator();

        // --- Datenbanken ---
        ui.horizontal_wrapped(|ui| {
            if let Some(p) = m.tabs.get(m.active_tab).and_then(|t| t.path.as_deref()) {
                if crate::db::is_sql_or_db_path(p) {
                    ui.label(RichText::new(m.strings.t("db.sql_badge")).small().strong().color(pal.accent));
                }
            }
            ui.label(RichText::new("🗄").small());
            if ui.small_button("🔍").on_hover_text(m.strings.t("db.discover_tip")).clicked() {
                let ws = m
                    .workspace_root
                    .clone()
                    .unwrap_or_else(|| crate::db::default_db_path(&std::env::temp_dir()));
                m.db_state.discover_workspace(&ws);
            }
            let conn_label = m
                .db_state
                .connections
                .get(m.db_state.selected)
                .map(|c| format!("{} ({})", c.name, c.engine.cli_bin()))
                .unwrap_or_else(|| "local.db".into());
            egui::ComboBox::from_id_salt("cc_db_conn")
                .selected_text(conn_label)
                .width(150.0)
                .show_ui(ui, |ui| {
                    for (idx, c) in m.db_state.connections.iter().enumerate() {
                        let lbl = format!("{} ({})", c.name, c.engine.cli_bin());
                        ui.selectable_value(&mut m.db_state.selected, idx, lbl);
                    }
                });
            if m.db_state.query_input.is_empty() {
                m.db_state.query_input = m.strings.t("db.query_placeholder").to_string();
            }
            ui.add(
                egui::TextEdit::singleline(&mut m.db_state.query_input)
                    .desired_width(180.0),
            );
            for (tag, eng) in [("PG", crate::db::DbEngine::Postgres), ("MySQL", crate::db::DbEngine::Mysql), ("Redis", crate::db::DbEngine::Redis)] {
                if ui.small_button(tag).clicked() {
                    m.db_state.connections.push(crate::db::DbConnection {
                        name: format!("{tag}-local"),
                        engine: eng,
                        target: "127.0.0.1".into(),
                    });
                    m.db_state.selected = m.db_state.connections.len() - 1;
                }
            }
                        if ui.small_button(m.strings.t("db.run_query")).clicked() {
                let q = m.db_state.query_input.clone();
                match m.db_state.run_query(&q) {
                    Ok(out) => {
                        m.event_bus.emit(EventKind::DbQueryExecuted, "db", q);
                        if !out.is_empty() {
                            m.db_state.last_output = out;
                        }
                    }
                    Err(e) => {
                        m.db_state.last_output = e.clone();
                        m.event_bus.emit(EventKind::ErrorRaised, "db", e);
                    }
                }
            }
        });
        if !m.db_state.last_output.is_empty() {
            ui.label(
                RichText::new(&m.db_state.last_output)
                    .monospace()
                    .size(11.0)
                    .color(Color32::from_rgb(148, 163, 184)),
            );
        }

        ui.separator();

        // --- Docking & Requirements ---
        ui.horizontal_wrapped(|ui| {
            if ui.small_button(m.strings.t("gui.dock_float")).clicked() {
                m.panel_dock.set_zone("extensions_strip", crate::ui::panel_dock::DockZone::Floating);
            }
            if ui.small_button(m.strings.t("gui.dock_bottom")).clicked() {
                m.panel_dock.set_zone("extensions_strip", crate::ui::panel_dock::DockZone::Bottom);
            }
            if ui.small_button("L").on_hover_text("Dock Left").clicked() {
                m.panel_dock.set_zone("extensions_strip", crate::ui::panel_dock::DockZone::Left);
            }
            if ui.small_button("R").on_hover_text("Dock Right").clicked() {
                m.panel_dock.set_zone("extensions_strip", crate::ui::panel_dock::DockZone::Right);
            }
            let mut div_w = m.panel_dock.gui_inspector_width;
            crate::ui::panel_dock::render_resizable_divider(ui, "ext_div", &mut div_w, 200.0, 460.0, 305.0, true);
            m.panel_dock.gui_inspector_width = div_w;
            if m.requirements.draft_title.is_empty() {
                m.requirements.draft_title = "FR".into();
            }
            if m.requirements.draft_criteria.is_empty() {
                m.requirements.draft_criteria = "AC".into();
            }
            if ui.small_button(m.strings.t("req.analyze")).clicked() {
                let rep = m.requirements.analyze();
                m.status_message = format!("Req cov: {}% (gaps: {}, conflicts: {})", rep.coverage_pct, rep.gaps.len(), rep.conflicts.len());
            }
            if ui.small_button(m.strings.t("req.export_md")).clicked() {
                let out_p = m.workspace_root.clone().unwrap_or_else(std::env::temp_dir).join("requirements.md");
                let _ = m.requirements.export_markdown(&out_p);
            }
        });
        ui.separator();
        // --- Ereignisse (EventBus) ---
        let recent: Vec<String> = m
            .event_bus
            .recent(8)
            .into_iter()
            .map(|ev| format!("#{} [{:?}] {}: {}", ev.seq, ev.kind, ev.source, ev.message))
            .collect();
        if recent.is_empty() {
            ui.label(RichText::new(format!("{}: {}", m.strings.t("events.count_fmt"), m.event_bus.len())).small().color(pal.text_muted));
        } else {
            for line in recent {
                ui.label(RichText::new(line).monospace().size(10.5));
            }
        }
    });
}
