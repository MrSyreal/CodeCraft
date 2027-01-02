#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AgentPermission {
    ReadOnly,
    WorkspaceWrite,
    ExecWithConfirm,
    DestructiveConfirm,
}

#[derive(Clone, Debug)]
pub struct AgentToolSpec {
    pub name: &'static str,
    pub permission: AgentPermission,
    pub enabled: bool,
}

pub fn default_agent_tool_matrix() -> Vec<AgentToolSpec> {
    vec![
        AgentToolSpec { name: "list_dir", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "read_file", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "db_schema_read", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "events_tail", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "requirements_analyze", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "patch_file", permission: AgentPermission::WorkspaceWrite, enabled: true },
        AgentToolSpec { name: "arch_audit", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "git_inspect", permission: AgentPermission::ReadOnly, enabled: true },
        AgentToolSpec { name: "gui_tree_mutate", permission: AgentPermission::WorkspaceWrite, enabled: true },
        AgentToolSpec { name: "ide_action", permission: AgentPermission::WorkspaceWrite, enabled: true },
        AgentToolSpec { name: "live_stage_run", permission: AgentPermission::ExecWithConfirm, enabled: true },
        AgentToolSpec { name: "cargo_test", permission: AgentPermission::ExecWithConfirm, enabled: true },
        AgentToolSpec { name: "db_query_write", permission: AgentPermission::ExecWithConfirm, enabled: false },
        AgentToolSpec { name: "git_reset_hard", permission: AgentPermission::DestructiveConfirm, enabled: false },
    ]
}

pub fn is_tool_allowed(spec: &AgentToolSpec, max_perm: AgentPermission, confirmed: bool) -> bool {
    if !spec.enabled {
        return false;
    }
    match spec.permission {
        AgentPermission::ReadOnly => true,
        AgentPermission::WorkspaceWrite => max_perm >= AgentPermission::WorkspaceWrite,
        AgentPermission::ExecWithConfirm | AgentPermission::DestructiveConfirm => {
            max_perm >= spec.permission && confirmed
        }
    }
}

pub fn check_tool_call_policy(
    tool_name: &str,
    max_perm: AgentPermission,
    confirmed: bool,
) -> Result<(), String> {
    let matrix = default_agent_tool_matrix();
    let Some(spec) = matrix.iter().find(|t| t.name == tool_name) else {
        return Ok(());
    };
    if is_tool_allowed(spec, max_perm, confirmed) {
        Ok(())
    } else {
        Err(format!(
            "Agent policy blocked tool '{}' (requires {:?}, max {:?}, confirmed={})",
            spec.name, spec.permission, max_perm, confirmed
        ))
    }
}

pub fn format_policy_audit(tool: &str, result: &Result<(), String>) -> String {
    match result {
        Ok(()) => format!("policy ALLOW: {tool}"),
        Err(reason) => format!("policy DENY: {tool} -> {reason}"),
    }
}
