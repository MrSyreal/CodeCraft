mod hub_client;
mod lan;
mod signature;

use std::time::{SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

#[allow(unused_imports)]
pub use hub_client::{
    apply_manifest_agents_json, audit_proposal_static, build_ai_review_prompt,
    build_pr_markdown, create_local_proposal, fetch_manifest, push_proposal_to_hub,
    RiskLevel, StaticAuditResult,
};
#[allow(unused_imports)]
pub use lan::{
    get_lan_token, is_lan_server_running, list_received_proposals, set_lan_token,
    start_lan_server, stop_lan_server,
};
#[allow(unused_imports)]
pub use signature::{
    canonical_manifest_payload, sign_manifest_file, sign_manifest_with_seed,
    verify_manifest_signature, SignatureStatus,
};

pub const DEFAULT_LAN_PORT: u16 = 47110;
pub const DEFAULT_INTERNET_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/MrSyreal/CodeCraft/main/community/manifest.json";

#[derive(Clone, Debug, Serialize, Deserialize)]

pub struct OptimizationProposal {
    pub id: String,
    pub title: String,
    pub author: String,
    pub summary: String,
    pub diff_preview: String,
    pub verified_pass: usize,
    pub verified_fail: usize,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SyncManifest {
    pub version: String,
    pub updated_at: String,
    pub source: String,
    pub agents_json: Option<serde_json::Value>,
    pub proposals: Vec<OptimizationProposal>,
    #[serde(default)]
    pub public_key_hex: Option<String>,
    #[serde(default)]
    pub signature_hex: Option<String>,
}


pub(super) fn unix_timestamp_str() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into())
}

/// Prüft Inhalte vor dem Teilen auf Secrets/Keys und anonymisiert lokale Home-Pfade.
pub fn sanitize_for_share(input: &str) -> Result<String, String> {
    let blocked_markers = [
        ["sk-", "proj-"].concat(),
        ["gh", "p_"].concat(),
        ["AI", "za"].concat(),
        "BEGIN PRIVATE KEY".to_string(),
    ];
    for marker in &blocked_markers {
        if input.contains(marker.as_str()) {
            return Err("Upload blockiert: potenzieller API-Key oder privater Schlüssel erkannt.".into());
        }
    }
    let mut cleaned = input.to_string();
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            cleaned = cleaned.replace(&home, "~");
        }
    }
    Ok(cleaned)
}


pub fn build_local_manifest() -> SyncManifest {
    let agents_json = std::fs::read_to_string("agents.json")
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
    SyncManifest {
        version: "0.1.0".into(),
        updated_at: unix_timestamp_str(),
        source: "codecraft-lan-hub".into(),
        agents_json,
        proposals: list_received_proposals(),
        public_key_hex: None,
        signature_hex: None,
    }
}

