use crate::db::DbEngine;
use crate::gui_designer::GuiWidgetKind;
use crate::model::{BottomTab, CodeCraftModel};
use eframe::egui::{self, RichText};

fn send_table_to_gui_designer(m: &mut CodeCraftModel, table: &str, as_form: bool) {
    let cols = m.db_state.fetch_table_columns(table, &m.vars);
    m.gui_designer.reset();
    let root_id = m.gui_designer.root.id;
    m.gui_designer.selected_id = root_id;
    m.gui_designer.add_widget(GuiWidgetKind::Heading);
    let h_id = m.gui_designer.selected_id;
    if let Some(n) = m.gui_designer.root.find_mut(h_id) {
        n.label = if as_form { format!("Formular: {table}") } else { format!("Tabelle: {table}") };
    }
    m.gui_designer.selected_id = root_id;
    if as_form {
        for col in &cols {
            m.gui_designer.selected_id = root_id;
            m.gui_designer.add_widget(GuiWidgetKind::TextEdit);
            let id = m.gui_designer.selected_id;
            if let Some(n) = m.gui_designer.root.find_mut(id) {
                n.label = col.clone();
                n.var_name = format!("field_{col}");
            }
        }
        m.gui_designer.selected_id = root_id;
        m.gui_designer.add_widget(GuiWidgetKind::Button);
        let b_id = m.gui_designer.selected_id;
        if let Some(n) = m.gui_designer.root.find_mut(b_id) {
            n.label = "Speichern".into();
        }
    } else {
        let sample: Vec<String> = cols.iter().map(|c| format!("{{{{{c}}}}}")).collect();
        m.gui_designer.add_widget(GuiWidgetKind::Table { headers: cols, rows: vec![sample] });
    }
    m.gui_designer.sync_json_draft();
    m.show_bottom_panel = true;
    m.bottom_tab = BottomTab::GuiDesigner;
    m.status_message = format!("DB-Tabelle '{table}' in GUI-Designer übertragen.");
}

pub fn open_db_file_dialog(m: &mut CodeCraftModel) {
    let mut dlg = rfd::FileDialog::new().add_filter("Databases", &["db", "sqlite", "sqlite3", "duckdb"]);
    if let Some(ws) = m.workspace_root.as_deref() {
        dlg = dlg.set_directory(ws);
    }
    if let Some(path) = dlg.pick_file() {
        let is_duck = path.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("duckdb"));
        let eng = if is_duck { DbEngine::DuckDb } else { DbEngine::Sqlite };
        let name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
        m.db_state.add_connection(name, eng, path.to_string_lossy().to_string());
        m.show_left_sidebar = true;
        m.sidebar_mode = crate::model::SidebarMode::Database;
    }
}

fn render_database_body(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    let ws = m.workspace_root.clone();
    m.db_state.ensure_discovered(ws.as_deref());
    let is_de = m.strings.t("gui_designer.title") == "GUI-Designer";
    let accent = crate::ui::theme::current(ui.ctx()).accent;

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        ui.label(RichText::new(if is_de { "DATENBANKEN" } else { "DATABASES" }).strong().color(accent));
        if ui.small_button("+").on_hover_text(if is_de { "Neue Verbindung" } else { "New connection" }).clicked() {
            m.db_state.show_new_conn = !m.db_state.show_new_conn;
        }
        if ui.small_button(if is_de { "Öffnen" } else { "Open" }).on_hover_text("SQLite / DuckDB").clicked() {
            open_db_file_dialog(m);
        }
        if ui.small_button("Scan").on_hover_text(if is_de { "Workspace nach DBs durchsuchen" } else { "Discover workspace DBs" }).clicked() {
            if let Some(w) = ws.as_deref() { m.db_state.discover_workspace(w); }
        }
        let detach_lbl = if m.db_state.detached { "Dock" } else { "Win" };
        if ui.small_button(detach_lbl).on_hover_text(if is_de { "Als eigenes Fenster ablösen / andocken" } else { "Detach / dock window" }).clicked() {
            m.db_state.detached = !m.db_state.detached;
        }
    });
    ui.separator();

    if m.db_state.show_new_conn {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Name:");
                ui.add(egui::TextEdit::singleline(&mut m.db_state.draft_name).hint_text("prod_db").desired_width(f32::INFINITY));
            });
            egui::ComboBox::from_id_salt("db_new_engine")
                .selected_text(m.db_state.draft_engine.label())
                .width(150.0)
                .show_ui(ui, |ui| {
                    for eng in DbEngine::ALL {
                        ui.selectable_value(&mut m.db_state.draft_engine, eng, eng.label());
                    }
                });
            ui.add(egui::TextEdit::singleline(&mut m.db_state.draft_target).hint_text("path/to/app.db oder postgres://... ({{var}})").desired_width(f32::INFINITY));
            if ui.small_button(if is_de { "Verbindung hinzufügen" } else { "Add connection" }).clicked() {
                let n = m.db_state.draft_name.clone();
                let e = m.db_state.draft_engine;
                let t = m.db_state.draft_target.clone();
                m.db_state.add_connection(n, e, t);
                m.db_state.draft_name.clear();
                m.db_state.draft_target.clear();
                m.db_state.show_new_conn = false;
            }
        });
        ui.separator();
    }

    let sel_label = m.db_state.connections.get(m.db_state.selected)
        .map(|c| format!("[{}] {}", c.engine.label(), c.name))
        .unwrap_or_else(|| "Keine Verbindung".into());
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("db_conn_select")
            .selected_text(sel_label)
            .width((ui.available_width() - 32.0).max(110.0))
            .show_ui(ui, |ui| {
                for (idx, c) in m.db_state.connections.iter().enumerate() {
                    ui.selectable_value(&mut m.db_state.selected, idx, format!("[{}] {}", c.engine.label(), c.name));
                }
            });
        if m.db_state.connections.len() > 1 && ui.small_button("x").on_hover_text(if is_de { "Verbindung entfernen" } else { "Remove connection" }).clicked() {
            m.db_state.connections.remove(m.db_state.selected);
            m.db_state.selected = m.db_state.selected.min(m.db_state.connections.len().saturating_sub(1));
        }
    });

    ui.horizontal(|ui| {
        if ui.small_button(if is_de { "Tabellen laden" } else { "Load tables" }).clicked() {
            if let Err(e) = m.db_state.refresh_tables(&m.vars) {
                m.db_state.last_output = e;
            }
        }
        ui.label(RichText::new(format!("({})", m.db_state.tables.len())).small().weak());
    });

    let mut gui_req: Option<(String, bool)> = None;
    if !m.db_state.tables.is_empty() {
        let tables_clone = m.db_state.tables.clone();
        egui::ScrollArea::vertical().id_salt("db_tables_scroll").max_height(110.0).show(ui, |ui| {
            for tbl in tables_clone {
                ui.horizontal(|ui| {
                    if ui.selectable_label(false, &tbl).clicked() {
                        m.db_state.query_input = format!("SELECT * FROM {tbl} LIMIT 50;");
                    }
                    if ui.small_button("-> GUI").on_hover_text(if is_de { "Als Tabelle in GUI-Designer" } else { "Send table to GUI Designer" }).clicked() {
                        gui_req = Some((tbl.clone(), false));
                    }
                    if ui.small_button("Form").on_hover_text(if is_de { "Als CRUD-Formular in GUI-Designer" } else { "Send CRUD form to GUI Designer" }).clicked() {
                        gui_req = Some((tbl, true));
                    }
                });
            }
        });
    }
    if let Some((tbl, as_form)) = gui_req {
        send_table_to_gui_designer(m, &tbl, as_form);
    }

    ui.separator();
    ui.label(RichText::new("Query / SQL").small().strong());
    let resp = ui.add(
        egui::TextEdit::multiline(&mut m.db_state.query_input)
            .code_editor()
            .desired_rows(4)
            .desired_width(f32::INFINITY)
            .hint_text("SELECT * FROM users LIMIT 20;"),
    );
    let run_shortcut = resp.has_focus() && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));
    if ui.small_button(if is_de { "Ausführen (Ctrl+Enter)" } else { "Run (Ctrl+Enter)" }).clicked() || run_shortcut {
        let q = m.db_state.query_input.clone();
        if !q.trim().is_empty() {
            match m.db_state.run_query_resolved(&q, &m.vars) {
                Ok(_) => m.status_message = "DB-Query ausgeführt.".into(),
                Err(e) => { m.db_state.last_output = e.clone(); m.status_message = e; }
            }
        }
    }

    ui.separator();
    ui.label(RichText::new(if is_de { "Ausgabe" } else { "Output" }).small().strong());
    egui::ScrollArea::both().id_salt("db_output_scroll").show(ui, |ui| {
        let mut out_preview = m.db_state.last_output.clone();
        ui.add(egui::TextEdit::multiline(&mut out_preview).code_editor().desired_width(f32::INFINITY).interactive(false));
    });
}

pub fn render_database_sidebar(ui: &mut egui::Ui, m: &mut CodeCraftModel) {
    if m.db_state.detached {
        ui.label(RichText::new("Datenbank-Studio ist als eigenes Fenster abgelöst.").weak());
        if ui.button("Wieder andocken").clicked() {
            m.db_state.detached = false;
        }
        return;
    }
    render_database_body(ui, m);
}

pub fn render_database_window(ctx: &egui::Context, m: &mut CodeCraftModel) {
    if !m.db_state.detached {
        return;
    }
    let mut open = m.db_state.detached;
    egui::Window::new("CodeCraft Datenbank-Studio")
        .id(egui::Id::new("codecraft_db_studio_window"))
        .open(&mut open)
        .resizable(true)
        .default_size(egui::vec2(520.0, 440.0))
        .show(ctx, |ui| render_database_body(ui, m));
    m.db_state.detached = open;
}
