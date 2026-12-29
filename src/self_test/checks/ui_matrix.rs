use eframe::egui;

use crate::model::{BottomTab, CodeCraftModel, PendingAction, SidebarMode};
use crate::self_test::{TestCaseResult, TestStatus};
use super::record;

fn render_once(ctx: &egui::Context, m: &mut CodeCraftModel) {
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::pos2(0.0, 0.0),
            egui::vec2(1280.0, 720.0),
        )),
        ..Default::default()
    };
    let _ = ctx.run(raw, |c| {
        crate::view::render(m, c);
    });
}

pub(super) fn run_ui_matrix_checks(cases: &mut Vec<TestCaseResult>) {
    // 1. Alle 6 Sidebars + alle 6 Bottom-Tabs headless rendern
    record(
        cases,
        "UI / Matrix",
        "Alle 6 Sidebars & 9 Bottom-Tabs panikfrei rendern",
        || {
            let ctx = egui::Context::default();
            let mut m = CodeCraftModel {
                show_left_sidebar: true,
                show_bottom_panel: true,
                show_right_chat: true,
                ..Default::default()
            };

            let sidebars = [
                SidebarMode::Explorer,
                SidebarMode::Search,
                SidebarMode::Git,
                SidebarMode::Debug,
                SidebarMode::Extensions,
                SidebarMode::Testing,
            ];
            let bottom_tabs = [
                BottomTab::Problems,
                BottomTab::Output,
                BottomTab::DebugConsole,
                BottomTab::Terminal,
                BottomTab::Ports,
                BottomTab::References,
                BottomTab::Simulator,
                BottomTab::GuiDesigner,
                BottomTab::Browser,
            ];

            for sb in sidebars {
                m.sidebar_mode = sb;
                render_once(&ctx, &mut m);
            }
            for bt in bottom_tabs {
                m.bottom_tab = bt;
                render_once(&ctx, &mut m);
            }

            (
                TestStatus::Pass,
                format!(
                    "{} Sidebar-Ansichten & {} Bottom-Tabs panikfrei gerendert",
                    sidebars.len(),
                    bottom_tabs.len()
                ),
            )
        },
    );

    // 2. Alle Dialoge & Agent-/Lern-Overlays headless rendern
    record(
        cases,
        "UI / Matrix",
        "Alle Dialoge, Diff-Card, ChangeSet-Leiste & Lern-Modus rendern",
        || {
            let ctx = egui::Context::default();
            let mut m = CodeCraftModel {
                show_right_chat: true,
                learning_mode: true,
                ..Default::default()
            };

            // Agent PendingAction (Diff-Card) + ChangeSet-Leiste aktivieren
            m.pending_action = Some(PendingAction {
                thought: "Self-Test Vorschau".into(),
                call: crate::agent::ToolCall {
                    tool: "write_file".into(),
                    args: serde_json::json!({
                        "path": "src/main.rs",
                        "content": "// preview\nfn main() {}\n"
                    }),
                },
            });
            let mut cs = crate::diff::ChangeSet::new("Self-Test ChangeSet");
            cs.add_file_change(std::path::PathBuf::from("demo.rs"), "fn demo() {}\n".into(), None);
            m.last_agent_changeset = Some(cs);

            // Alle Dialoge einzeln durchrendern
            let dialog_count = 14usize;
            for step in 0..dialog_count {
                m.show_settings = step == 0;
                m.show_about = step == 1;
                m.show_docs_menu = step == 2;
                m.show_api_dialog = step == 3;
                m.show_palette = step == 4;
                m.show_find_bar = step == 5;
                m.show_goto_line = step == 6;
                m.show_new_ext_dialog = step == 7;
                m.show_port_dialog = step == 8;
                m.show_sessions_list = step == 9;
                m.show_settings_sync = step == 10;
                m.show_welcome_tab = step == 11;
                m.show_doctor = step == 12;
                render_once(&ctx, &mut m);
            }

            (
                TestStatus::Pass,
                format!(
                    "{} Dialoge + Pending-Diff-Card + ChangeSet-Leiste + Lern-Modus panikfrei gerendert",
                    dialog_count
                ),
            )
        },
    );
}
