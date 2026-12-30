//! GeoTrust: dataset integrity for Taiwan GeoSecure.
//! 資料完整性：SHA-256 manifest、驗證、來源追溯 hash chain。
//! Creator: HHHuang. License: MIT.
//!
//! A manifest binds a dataset id + version + source + license to the
//! SHA-256 of its exact bytes. Verification never guesses: a mismatch
//! is `false`, and callers must surface it (無法判讀 != 安全).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatasetManifest {
    pub dataset_id: String,
    pub version: String,
    pub source: String,
    pub license: String,
    pub sha256: String,
    pub bytes: u64,
    /// Hash of the previous manifest in the provenance chain, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
}

impl DatasetManifest {
    pub fn create(
        dataset_id: &str,
        version: &str,
        source: &str,
        license: &str,
        data: &[u8],
        previous: Option<String>,
    ) -> Self {
        Self {
            dataset_id: dataset_id.into(),
            version: version.into(),
            source: source.into(),
            license: license.into(),
            sha256: sha256_hex(data),
            bytes: data.len() as u64,
            previous,
        }
    }

    /// True only when byte length and SHA-256 both match exactly.
    pub fn verify(&self, data: &[u8]) -> bool {
        self.bytes == data.len() as u64 && self.sha256 == sha256_hex(data)
    }

    /// Stable hash of this manifest (canonical field order), used as the
    /// `previous` link of the next manifest in the chain.
    pub fn manifest_hash(&self) -> String {
        let canonical = format!(
            "{}\n{}\n{}\n{}\n{}\n{}\n{}",
            self.dataset_id,
            self.version,
            self.source,
            self.license,
            self.sha256,
            self.bytes,
            self.previous.as_deref().unwrap_or("")
        );
        sha256_hex(canonical.as_bytes())
    }
}

/// Verify a provenance chain: each manifest's `previous` must equal the
/// prior manifest's hash, and the first must have no previous (or match
/// `anchor` when supplied). Empty chain is invalid, never "ok".
pub fn verify_chain(chain: &[DatasetManifest], anchor: Option<&str>) -> bool {
    if chain.is_empty() {
        return false;
    }
    match (&chain[0].previous, anchor) {
        (None, None) => {}
        (Some(p), Some(a)) if p == a => {}
        _ => return false,
    }
    chain
        .windows(2)
        .all(|w| w[1].previous.as_deref() == Some(w[0].manifest_hash().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_verify_roundtrip_and_tamper() {
        let m = DatasetManifest::create("demo", "1", "src", "MIT", b"hello", None);
        assert!(m.verify(b"hello"));
        assert!(!m.verify(b"hellp"));
        assert!(!m.verify(b"hello!"));
    }

    #[test]
    fn chain_links_and_breaks() {
        let a = DatasetManifest::create("d", "1", "s", "MIT", b"a", None);
        let b = DatasetManifest::create("d", "2", "s", "MIT", b"b", Some(a.manifest_hash()));
        assert!(verify_chain(&[a.clone(), b.clone()], None));
        let forged = DatasetManifest::create("d", "2", "s", "MIT", b"b", Some("00".into()));
        assert!(!verify_chain(&[a, forged], None));
        assert!(!verify_chain(&[], None));
        assert!(verify_chain(
            std::slice::from_ref(&b),
            Some(b.previous.as_deref().unwrap())
        ));
    }

    #[test]
    fn known_sha256_vector() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}
