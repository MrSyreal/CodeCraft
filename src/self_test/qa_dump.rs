use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct QaSnapshot {
    pub locale: String,
    pub gui_tree_width: f32,
    pub gui_inspector_width: f32,
    pub dock_zones: Vec<(String, String)>,
    pub requirements_total: usize,
    pub requirements_coverage_pct: u8,
    pub requirements_gaps: Vec<String>,
    pub requirements_conflicts: Vec<String>,
    pub agent_read_allowed: bool,
    pub agent_reset_blocked: bool,
    pub recent_events: Vec<String>,
}

pub fn write_qa_snapshot(path: &Path, m: &mut crate::model::CodeCraftModel) -> Result<(), String> {
    m.panel_dock.ensure_gui_widths();
    let analysis = m.requirements.analyze();
    let matrix = crate::events::agent_caps::default_agent_tool_matrix();

    let agent_read_allowed = matrix
        .iter()
        .find(|t| t.name == "read_file")
        .is_some_and(|t| {
            crate::events::agent_caps::is_tool_allowed(
                t,
                crate::events::agent_caps::AgentPermission::ReadOnly,
                false,
            )
        });
    let agent_reset_blocked = matrix
        .iter()
        .find(|t| t.name == "git_reset_hard")
        .is_some_and(|t| {
            !crate::events::agent_caps::is_tool_allowed(
                t,
                crate::events::agent_caps::AgentPermission::WorkspaceWrite,
                false,
            )
        });

    let dock_zones = m
        .panel_dock
        .panels
        .iter()
        .map(|(k, v)| (k.clone(), format!("{:?}", v.zone)))
        .collect();

    let recent_events = m
        .event_bus
        .recent(20)
        .into_iter()
        .map(|ev| format!("{:?} [{}]: {}", ev.kind, ev.source, ev.summary))
        .collect();

    let snap = QaSnapshot {
        locale: m.strings.locale().to_string(),
        gui_tree_width: m.panel_dock.gui_tree_width,
        gui_inspector_width: m.panel_dock.gui_inspector_width,
        dock_zones,
        requirements_total: analysis.total,
        requirements_coverage_pct: analysis.coverage_pct,
        requirements_gaps: analysis.gaps,
        requirements_conflicts: analysis.conflicts,
        agent_read_allowed,
        agent_reset_blocked,
        recent_events,
    };

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(&snap).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| e.to_string())
}
