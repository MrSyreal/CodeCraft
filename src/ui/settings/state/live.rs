use super::prefs::IdePrefs;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{OnceLock, RwLock};

static LIVE_AI_TEMP_BITS: AtomicU32 = AtomicU32::new(0x3e4c_cccd); // 0.2f32
static LIVE_SANDBOX_BWRAP: AtomicBool = AtomicBool::new(true);
static LIVE_SANDBOX_UNSHARE_NET: AtomicBool = AtomicBool::new(true);
static LIVE_SANDBOX_RO_MOUNTS: AtomicBool = AtomicBool::new(true);
static LIVE_BUILD_TASKS_AUTO: AtomicBool = AtomicBool::new(true);
static LIVE_EXT_PAGE_SIZE: AtomicUsize = AtomicUsize::new(50);
static LIVE_REPO_MAP_BUDGET: AtomicUsize = AtomicUsize::new(4000);
static LIVE_AI_MAX_WRITES: AtomicUsize = AtomicUsize::new(8);
static LIVE_AI_CAPABILITY_GATES: AtomicBool = AtomicBool::new(true);
static LIVE_LSP_AUTO_RECOVERY: AtomicBool = AtomicBool::new(true);
static LIVE_AI_AUTO_ROUTER: AtomicBool = AtomicBool::new(true);
static LIVE_LEARNING_MODE: AtomicBool = AtomicBool::new(false);
static LIVE_GUI_DESIGNER_LIVE_PREVIEW: AtomicBool = AtomicBool::new(true);
static LIVE_GUI_DESIGNER_WRAP_FN: AtomicBool = AtomicBool::new(true);
static LIVE_GUI_DESIGNER_AUTO_SYNC: AtomicBool = AtomicBool::new(true);
static LIVE_GUI_DESIGNER_HOT_RELOAD: AtomicBool = AtomicBool::new(true);
static LIVE_GUI_DESIGNER_LIVE_EDIT: AtomicBool = AtomicBool::new(true);
static LIVE_DB_AUTO_DISCOVER: AtomicBool = AtomicBool::new(true);
static LIVE_VARS_RESOLVE: AtomicBool = AtomicBool::new(true);
static LIVE_VARS_EXPORT_ENV: AtomicBool = AtomicBool::new(true);
static LIVE_MULTI_AI_DEBATE_ROUNDS: AtomicUsize = AtomicUsize::new(2);
static LIVE_MULTI_AI_USE_ALL_MODELS: AtomicBool = AtomicBool::new(true);
static LIVE_MULTI_AI_AUTO_VERIFY: AtomicBool = AtomicBool::new(true);
static LIVE_QA_FAIL_FAST: AtomicBool = AtomicBool::new(true);
static LIVE_QA_CHECK_HYGIENE: AtomicBool = AtomicBool::new(true);
static LIVE_QA_CHECK_BUILD: AtomicBool = AtomicBool::new(true);
static LIVE_QA_CHECK_TESTS: AtomicBool = AtomicBool::new(true);
static LIVE_QA_WORKTREE_ISOLATION: AtomicBool = AtomicBool::new(false);
static LIVE_QA_MAX_FILE_LINES: AtomicUsize = AtomicUsize::new(0);
static LIVE_QA_CUSTOM_BUILD: OnceLock<RwLock<String>> = OnceLock::new();
static LIVE_QA_CUSTOM_TEST: OnceLock<RwLock<String>> = OnceLock::new();
static LIVE_QA_WRITE_REPORT: OnceLock<RwLock<String>> = OnceLock::new();
fn qa_write_report_lock() -> &'static RwLock<String> {
    LIVE_QA_WRITE_REPORT.get_or_init(|| RwLock::new("on_fail".to_string()))
}
static LIVE_MULTI_AI_MAX_WRITE_OPS: AtomicUsize = AtomicUsize::new(50);
static LIVE_MULTI_AI_PRESET: OnceLock<RwLock<String>> = OnceLock::new();
fn multi_ai_preset_lock() -> &'static RwLock<String> {
    LIVE_MULTI_AI_PRESET.get_or_init(|| RwLock::new("fast".to_string()))
}
static LIVE_MULTI_AI_ROLES: OnceLock<RwLock<String>> = OnceLock::new();
fn multi_ai_roles_lock() -> &'static RwLock<String> {
    LIVE_MULTI_AI_ROLES.get_or_init(|| RwLock::new("Architect,Reviewer,Coder".to_string()))
}
static LIVE_MULTI_AI_DISC_PROMPT: OnceLock<RwLock<String>> = OnceLock::new();
fn multi_ai_disc_prompt_lock() -> &'static RwLock<String> {
    LIVE_MULTI_AI_DISC_PROMPT.get_or_init(|| RwLock::new(String::new()))
}
static LIVE_MULTI_AI_CONS_PROMPT: OnceLock<RwLock<String>> = OnceLock::new();
fn multi_ai_cons_prompt_lock() -> &'static RwLock<String> {
    LIVE_MULTI_AI_CONS_PROMPT.get_or_init(|| RwLock::new(String::new()))
}
static LIVE_MULTI_AI_CUSTOM_PROMPT: OnceLock<RwLock<String>> = OnceLock::new();
fn multi_ai_custom_prompt_lock() -> &'static RwLock<String> {
    LIVE_MULTI_AI_CUSTOM_PROMPT.get_or_init(|| RwLock::new(String::new()))
}
static LIVE_DB_ENGINE: OnceLock<RwLock<String>> = OnceLock::new();
fn db_engine_lock() -> &'static RwLock<String> {
    LIVE_DB_ENGINE.get_or_init(|| RwLock::new("sqlite".to_string()))
}

static LIVE_AI_HINT: OnceLock<RwLock<String>> = OnceLock::new();
static LIVE_EXT_REGISTRY: OnceLock<RwLock<String>> = OnceLock::new();
static LIVE_GUI_DESIGNER_MARKER: OnceLock<RwLock<String>> = OnceLock::new();

fn hint_lock() -> &'static RwLock<String> {
    LIVE_AI_HINT.get_or_init(|| RwLock::new(String::new()))
}

fn reg_lock() -> &'static RwLock<String> {
    LIVE_EXT_REGISTRY.get_or_init(|| RwLock::new("https://open-vsx.org".to_string()))
}

fn gui_marker_lock() -> &'static RwLock<String> {
    LIVE_GUI_DESIGNER_MARKER.get_or_init(|| RwLock::new("CODECRAFT-GUI".to_string()))
}

pub(super) fn sync_from_prefs(p: &IdePrefs) {
    LIVE_AI_CAPABILITY_GATES.store(p.ai_capability_gates, Ordering::Relaxed);
    LIVE_LSP_AUTO_RECOVERY.store(p.lsp_auto_recovery, Ordering::Relaxed);
    LIVE_AI_AUTO_ROUTER.store(p.ai_auto_router, Ordering::Relaxed);
    LIVE_AI_TEMP_BITS.store(
        p.ai_temperature.clamp(0.0, 1.2).to_bits(),
        Ordering::Relaxed,
    );
    LIVE_SANDBOX_BWRAP.store(p.sandbox_bwrap_enabled, Ordering::Relaxed);
    LIVE_SANDBOX_UNSHARE_NET.store(p.sandbox_unshare_net, Ordering::Relaxed);
    LIVE_SANDBOX_RO_MOUNTS.store(p.sandbox_readonly_mounts, Ordering::Relaxed);
    LIVE_BUILD_TASKS_AUTO.store(p.build_tasks_autodiscovery, Ordering::Relaxed);
    LIVE_EXT_PAGE_SIZE.store((p.ext_page_size as usize).clamp(10, 100), Ordering::Relaxed);
    LIVE_REPO_MAP_BUDGET.store(
        (p.repo_map_token_budget as usize).clamp(500, 32000),
        Ordering::Relaxed,
    );
    LIVE_AI_MAX_WRITES.store(
        (p.ai_max_write_files as usize).clamp(1, 50),
        Ordering::Relaxed,
    );
    LIVE_LEARNING_MODE.store(p.learning_mode, Ordering::Relaxed);
    LIVE_GUI_DESIGNER_LIVE_PREVIEW.store(p.gui_designer_live_preview, Ordering::Relaxed);
    LIVE_GUI_DESIGNER_WRAP_FN.store(p.gui_designer_wrap_fn, Ordering::Relaxed);
    LIVE_GUI_DESIGNER_AUTO_SYNC.store(p.gui_designer_auto_sync, Ordering::Relaxed);
    LIVE_GUI_DESIGNER_HOT_RELOAD.store(p.gui_designer_hot_reload, Ordering::Relaxed);
    LIVE_GUI_DESIGNER_LIVE_EDIT.store(p.gui_designer_live_edit, Ordering::Relaxed);
    LIVE_DB_AUTO_DISCOVER.store(p.db_auto_discover, Ordering::Relaxed);
    LIVE_VARS_RESOLVE.store(p.vars_resolve_templates, Ordering::Relaxed);
    LIVE_VARS_EXPORT_ENV.store(p.vars_export_env, Ordering::Relaxed);
    LIVE_MULTI_AI_DEBATE_ROUNDS.store(p.multi_ai_debate_rounds.clamp(1, 4), Ordering::Relaxed);
    LIVE_MULTI_AI_USE_ALL_MODELS.store(p.multi_ai_use_all_models, Ordering::Relaxed);
    LIVE_MULTI_AI_AUTO_VERIFY.store(p.multi_ai_auto_verify, Ordering::Relaxed);
    LIVE_QA_FAIL_FAST.store(p.qa_fail_fast, Ordering::Relaxed);
    LIVE_QA_CHECK_HYGIENE.store(p.qa_check_hygiene, Ordering::Relaxed);
    LIVE_QA_CHECK_BUILD.store(p.qa_check_build, Ordering::Relaxed);
    LIVE_QA_CHECK_TESTS.store(p.qa_check_tests, Ordering::Relaxed);
    LIVE_QA_WORKTREE_ISOLATION.store(p.qa_worktree_isolation, Ordering::Relaxed);
    LIVE_QA_MAX_FILE_LINES.store(p.qa_max_file_lines.min(5000), Ordering::Relaxed);
    if let Ok(mut g) = LIVE_QA_CUSTOM_BUILD.get_or_init(|| RwLock::new(String::new())).write() { *g = p.qa_custom_build_cmd.clone(); }
    if let Ok(mut g) = LIVE_QA_CUSTOM_TEST.get_or_init(|| RwLock::new(String::new())).write() { *g = p.qa_custom_test_cmd.clone(); }
    if let Ok(mut g) = qa_write_report_lock().write() {
        *g = p.qa_write_report.clone();
    }
    LIVE_MULTI_AI_MAX_WRITE_OPS.store(p.multi_ai_max_write_ops.clamp(1, 100), Ordering::Relaxed);
    if let Ok(mut g) = multi_ai_preset_lock().write() {
        *g = p.multi_ai_preset.clone();
    }
    if let Ok(mut g) = multi_ai_roles_lock().write() {
        *g = p.multi_ai_roles.clone();
    }
    if let Ok(mut g) = multi_ai_disc_prompt_lock().write() {
        *g = p.multi_ai_discourse_prompt.clone();
    }
    if let Ok(mut g) = multi_ai_cons_prompt_lock().write() {
        *g = p.multi_ai_consensus_prompt.clone();
    }
    if let Ok(mut g) = multi_ai_custom_prompt_lock().write() {
        *g = p.multi_ai_custom_role_prompt.clone();
    }
    if let Ok(mut g) = db_engine_lock().write() {
        *g = p.db_default_engine.clone();
    }
    if let Ok(mut g) = gui_marker_lock().write() {
        let tag = p.gui_designer_marker_tag.trim();
        *g = if tag.is_empty() {
            "CODECRAFT-GUI".to_string()
        } else {
            tag.to_string()
        };
    }
    if let Ok(mut g) = hint_lock().write() {
        *g = p.ai_system_hint.trim().to_string();
    }
    if let Ok(mut g) = reg_lock().write() {
        let u = p.ext_registry_url.trim().trim_end_matches('/');
        *g = if u.starts_with("http://") || u.starts_with("https://") {
            u.to_string()
        } else {
            "https://open-vsx.org".to_string()
        };
    }
}

pub fn ai_temperature_json() -> f64 {
    let t = f32::from_bits(LIVE_AI_TEMP_BITS.load(Ordering::Relaxed)).clamp(0.0, 1.2);
    (f64::from(t) * 100.0).round() / 100.0
}

pub fn ai_system_hint_block() -> String {
    let s = hint_lock().read().map(|g| g.clone()).unwrap_or_default();
    if s.is_empty() {
        String::new()
    } else {
        format!("\n\n[BENUTZER-SYSTEMHINWEIS]\n{}", s)
    }
}

pub fn sandbox_bwrap_enabled() -> bool {
    LIVE_SANDBOX_BWRAP.load(Ordering::Relaxed)
}
pub fn sandbox_unshare_net() -> bool {
    LIVE_SANDBOX_UNSHARE_NET.load(Ordering::Relaxed)
}
pub fn sandbox_readonly_mounts() -> bool {
    LIVE_SANDBOX_RO_MOUNTS.load(Ordering::Relaxed)
}
pub fn build_tasks_autodiscovery() -> bool {
    LIVE_BUILD_TASKS_AUTO.load(Ordering::Relaxed)
}
pub fn ext_page_size() -> usize {
    LIVE_EXT_PAGE_SIZE.load(Ordering::Relaxed).clamp(10, 100)
}
pub fn repo_map_token_budget() -> usize {
    LIVE_REPO_MAP_BUDGET
        .load(Ordering::Relaxed)
        .clamp(500, 32000)
}

#[allow(dead_code)]
pub fn ai_max_write_files() -> usize {
    LIVE_AI_MAX_WRITES.load(Ordering::Relaxed).clamp(1, 50)
}
#[allow(dead_code)]
pub fn learning_mode_enabled() -> bool {
    LIVE_LEARNING_MODE.load(Ordering::Relaxed)
}

pub fn ext_registry_url() -> String {
    reg_lock()
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "https://open-vsx.org".to_string())
}

pub fn gui_designer_live_preview() -> bool {
    LIVE_GUI_DESIGNER_LIVE_PREVIEW.load(Ordering::Relaxed)
}
pub fn gui_designer_wrap_fn() -> bool {
    LIVE_GUI_DESIGNER_WRAP_FN.load(Ordering::Relaxed)
}
pub fn gui_designer_marker_tag() -> String {
    gui_marker_lock()
        .read()
        .map(|g| g.clone())
        .unwrap_or_else(|_| "CODECRAFT-GUI".to_string())
}

pub fn gui_designer_auto_sync() -> bool {
    LIVE_GUI_DESIGNER_AUTO_SYNC.load(Ordering::Relaxed)
}
pub fn gui_designer_hot_reload() -> bool {
    LIVE_GUI_DESIGNER_HOT_RELOAD.load(Ordering::Relaxed)
}
pub fn gui_designer_live_edit() -> bool {
    LIVE_GUI_DESIGNER_LIVE_EDIT.load(Ordering::Relaxed)
}
pub fn db_auto_discover() -> bool {
    LIVE_DB_AUTO_DISCOVER.load(Ordering::Relaxed)
}
pub fn db_default_engine() -> String {
    db_engine_lock().read().map(|g| g.clone()).unwrap_or_else(|_| "sqlite".to_string())
}
pub fn vars_resolve_templates() -> bool {
    LIVE_VARS_RESOLVE.load(Ordering::Relaxed)
}
pub fn vars_export_env() -> bool {
    LIVE_VARS_EXPORT_ENV.load(Ordering::Relaxed)
}

pub fn multi_ai_preset() -> String {
    multi_ai_preset_lock().read().map(|g| g.clone()).unwrap_or_else(|_| "fast".to_string())
}
pub fn multi_ai_debate_rounds() -> usize {
    LIVE_MULTI_AI_DEBATE_ROUNDS.load(Ordering::Relaxed).clamp(1, 4)
}
pub fn multi_ai_use_all_models() -> bool {
    LIVE_MULTI_AI_USE_ALL_MODELS.load(Ordering::Relaxed)
}
pub fn multi_ai_auto_verify() -> bool {
    LIVE_MULTI_AI_AUTO_VERIFY.load(Ordering::Relaxed)
}
pub fn multi_ai_max_write_ops() -> usize {
    LIVE_MULTI_AI_MAX_WRITE_OPS.load(Ordering::Relaxed).clamp(1, 100)
}

pub fn multi_ai_roles() -> String {
    multi_ai_roles_lock().read().map(|g| g.clone()).unwrap_or_else(|_| "Architect,Reviewer,Coder".to_string())
}
pub fn multi_ai_discourse_prompt() -> String {
    multi_ai_disc_prompt_lock().read().map(|g| g.clone()).unwrap_or_default()
}
pub fn multi_ai_consensus_prompt() -> String {
    multi_ai_cons_prompt_lock().read().map(|g| g.clone()).unwrap_or_default()
}
pub fn multi_ai_custom_role_prompt() -> String {
    multi_ai_custom_prompt_lock().read().map(|g| g.clone()).unwrap_or_default()
}

pub fn qa_fail_fast() -> bool {
    LIVE_QA_FAIL_FAST.load(Ordering::Relaxed)
}
pub fn qa_write_report() -> String {
    qa_write_report_lock().read().map(|g| g.clone()).unwrap_or_else(|_| "on_fail".to_string())
}

pub fn qa_check_hygiene() -> bool { LIVE_QA_CHECK_HYGIENE.load(Ordering::Relaxed) }
pub fn qa_check_build() -> bool { LIVE_QA_CHECK_BUILD.load(Ordering::Relaxed) }
pub fn qa_check_tests() -> bool { LIVE_QA_CHECK_TESTS.load(Ordering::Relaxed) }
pub fn qa_max_file_lines() -> usize { LIVE_QA_MAX_FILE_LINES.load(Ordering::Relaxed) }
pub fn qa_custom_build_cmd() -> String {
    LIVE_QA_CUSTOM_BUILD.get_or_init(|| RwLock::new(String::new())).read().map(|g| g.clone()).unwrap_or_default()
}
pub fn qa_custom_test_cmd() -> String {
    LIVE_QA_CUSTOM_TEST.get_or_init(|| RwLock::new(String::new())).read().map(|g| g.clone()).unwrap_or_default()
}

pub fn qa_worktree_isolation() -> bool { LIVE_QA_WORKTREE_ISOLATION.load(Ordering::Relaxed) }

pub fn ai_capability_gates_live() -> bool {
    LIVE_AI_CAPABILITY_GATES.load(Ordering::Relaxed)
}

pub fn lsp_auto_recovery_live() -> bool {
    LIVE_LSP_AUTO_RECOVERY.load(Ordering::Relaxed)
}

pub fn ai_auto_router_live() -> bool {
    LIVE_AI_AUTO_ROUTER.load(Ordering::Relaxed)
}

#[cfg(test)]
mod router_flag_tests {
    use super::{ai_auto_router_live, sync_from_prefs};
    use crate::ui::settings::prefs::IdePrefs;

    #[test]
    fn auto_router_flag_is_pushed_to_live_state() {
        let mut p = IdePrefs { ai_auto_router: false, ..Default::default() };
        sync_from_prefs(&p);
        assert!(!ai_auto_router_live(), "aus muss live wirksam sein");

        p.ai_auto_router = true;
        sync_from_prefs(&p);
        assert!(ai_auto_router_live(), "an muss live wirksam sein");
    }
}
