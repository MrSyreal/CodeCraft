use ed25519_dalek::{Signer, Verifier};
use ed25519_dalek::{Signature, SigningKey, VerifyingKey};
use super::{SyncManifest};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignatureStatus {
    Valid,
    Unsigned,
    Invalid,
}

#[allow(dead_code)]
fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, String> {
    let h = hex.trim();
    if !h.len().is_multiple_of(2) {
        return Err("Ungültige Hex-Länge".into());
    }
    (0..h.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&h[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

/// Deterministische Nutzlast eines Manifests (ohne Signaturfelder) für Ed25519.
pub fn canonical_manifest_payload(manifest: &SyncManifest) -> String {
    serde_json::json!({
        "version": manifest.version,
        "updated_at": manifest.updated_at,
        "source": manifest.source,
        "agents_json": manifest.agents_json,
        "proposals": manifest.proposals,
    })
    .to_string()
}

/// Signiert ein Manifest mit einem 32-Byte-Ed25519-Seed (für Maintainer-Releases & Tests).
#[allow(dead_code)]
pub fn sign_manifest_with_seed(manifest: &mut SyncManifest, seed: &[u8; 32]) {
    let sk = SigningKey::from_bytes(seed);
    let vk = sk.verifying_key();
    let payload = canonical_manifest_payload(manifest);
    let sig: Signature = sk.sign(payload.as_bytes());
    manifest.public_key_hex = Some(bytes_to_hex(&vk.to_bytes()));
    manifest.signature_hex = Some(bytes_to_hex(&sig.to_bytes()));
}

/// Prüft die Ed25519-Signatur eines empfangenen Manifests.
pub fn verify_manifest_signature(
    manifest: &SyncManifest,
    trusted_pubkey_hex: Option<&str>,
) -> SignatureStatus {
    let Some(ref sig_hex) = manifest.signature_hex else {
        return SignatureStatus::Unsigned;
    };
    let pk_hex = match trusted_pubkey_hex
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .or(manifest.public_key_hex.as_deref())
    {
        Some(pk) => pk,
        None => return SignatureStatus::Invalid,
    };

    let Ok(pk_vec) = hex_to_bytes(pk_hex) else {
        return SignatureStatus::Invalid;
    };
    let Ok(sig_vec) = hex_to_bytes(sig_hex) else {
        return SignatureStatus::Invalid;
    };
    let Ok(pk_arr): Result<[u8; 32], _> = pk_vec.try_into() else {
        return SignatureStatus::Invalid;
    };
    let Ok(sig_arr): Result<[u8; 64], _> = sig_vec.try_into() else {
        return SignatureStatus::Invalid;
    };
    let Ok(vk) = VerifyingKey::from_bytes(&pk_arr) else {
        return SignatureStatus::Invalid;
    };
    let sig = Signature::from_bytes(&sig_arr);
    let payload = canonical_manifest_payload(manifest);
    if vk.verify(payload.as_bytes(), &sig).is_ok() {
        SignatureStatus::Valid
    } else {
        SignatureStatus::Invalid
    }
}


/// Liest ein Manifest von Platte, signiert es mit einem 32-Byte-Hex-Seed und schreibt es zurück.
pub fn sign_manifest_file(path: &str, seed_hex: &str) -> Result<String, String> {
    let seed_vec = hex_to_bytes(seed_hex)?;
    let seed: [u8; 32] = seed_vec
        .try_into()
        .map_err(|_| "CODECRAFT_SIGNING_KEY_HEX muss exakt 64 Hex-Zeichen (32 Bytes) lang sein.".to_string())?;
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Manifest '{}' konnte nicht gelesen werden: {}", path, e))?;
    let mut manifest: SyncManifest = serde_json::from_str(&raw)
        .map_err(|e| format!("Ungültiges Manifest-JSON: {}", e))?;
    sign_manifest_with_seed(&mut manifest, &seed);
    let pk = manifest.public_key_hex.clone().unwrap_or_default();
    let pretty = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    std::fs::write(path, pretty)
        .map_err(|e| format!("Manifest '{}' konnte nicht geschrieben werden: {}", path, e))?;
    Ok(pk)
}

/// Optional per Build-Env (`CODECRAFT_RELEASE_PUBKEY_HEX`) fest verdrahteter Release-Public-Key.
pub fn pinned_release_pubkey_hex() -> Option<&'static str> {
    option_env!("CODECRAFT_RELEASE_PUBKEY_HEX")
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Strikte Verifikation: akzeptiert niemals einen selbst-eingebetteten Public Key ohne
/// explizit gepinnten (oder im Binary eingebetteten) Vertrauensschlüssel.
#[allow(dead_code)]
pub fn verify_manifest_strict(
    manifest: &SyncManifest,
    trusted_pubkey_hex: Option<&str>,
) -> SignatureStatus {
    let pinned = trusted_pubkey_hex
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| pinned_release_pubkey_hex());
    let Some(pk) = pinned else {
        return SignatureStatus::Invalid;
    };
    verify_manifest_signature(manifest, Some(pk))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_verification_rejects_unpinned_or_wrong_key() {
        let mut m = SyncManifest {
            version: "0.2.1".into(),
            updated_at: "2026-12-27T00:00:00Z".into(),
            source: "test".into(),
            agents_json: Some(serde_json::json!({})),
            proposals: vec![],
            public_key_hex: None,
            signature_hex: None,
        };
        let seed_a = [7u8; 32];
        let seed_b = [9u8; 32];
        sign_manifest_with_seed(&mut m, &seed_a);
        let pk_a = m.public_key_hex.clone().unwrap();

        assert_eq!(verify_manifest_strict(&m, None), SignatureStatus::Invalid);
        assert_eq!(verify_manifest_strict(&m, Some(&pk_a)), SignatureStatus::Valid);

        let mut other = m.clone();
        sign_manifest_with_seed(&mut other, &seed_b);
        assert_eq!(verify_manifest_strict(&other, Some(&pk_a)), SignatureStatus::Invalid);
    }
}
