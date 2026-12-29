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
static LIVE_LEARNING_MODE: AtomicBool = AtomicBool::new(false);
static LIVE_GUI_DESIGNER_LIVE_PREVIEW: AtomicBool = AtomicBool::new(true);
static LIVE_GUI_DESIGNER_WRAP_FN: AtomicBool = AtomicBool::new(true);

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
