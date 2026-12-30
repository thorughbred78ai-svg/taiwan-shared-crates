//! Prompt version management: semver + SHA-256 hash registry.
//! Prompt 版本管理：semver + SHA-256 雜湊登錄。
//!
//! A registered prompt version is immutable: the same name+version
//! with different content is an error, never a silent overwrite.
//! Only the hash and byte length are stored — never the prompt text
//! itself. Verifying an unregistered name/version is `CannotJudge`,
//! not a pass and not a mismatch. Hashing is over the exact bytes
//! (whitespace changes are a new hash); bump the version instead of
//! editing in place.
//!
//! 已登錄版本不可變：同名同版不同內容是錯誤，永不靜默覆寫。只存
//! 雜湊與長度，不存 prompt 原文。驗證未登錄版本為 `CannotJudge`，
//! 不是通過也不是不符。雜湊以精確位元組計算，改版請升版號。

use ai_router::Lang;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fmt;

/// Strict semantic version `MAJOR.MINOR.PATCH[-prerelease]`.
/// An optional leading `v` is accepted when parsing; build metadata
/// (`+...`) is rejected so versions round-trip exactly.
/// 嚴格 semver；解析可帶 `v` 前綴，拒絕 build metadata。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub prerelease: Option<String>,
}

impl SemVer {
    pub fn parse(input: &str) -> Result<Self, PromptError> {
        let invalid = || PromptError::InvalidVersion(input.to_string());
        let text = input.trim();
        let text = text.strip_prefix(['v', 'V']).unwrap_or(text);
        if text.is_empty() || text.contains('+') {
            return Err(invalid());
        }
        let (core, prerelease) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre.to_string())),
            None => (text, None),
        };
        let parts: Vec<&str> = core.split('.').collect();
        if parts.len() != 3 {
            return Err(invalid());
        }
        let mut numbers = [0u64; 3];
        for (i, part) in parts.iter().enumerate() {
            if part.is_empty()
                || !part.bytes().all(|b| b.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return Err(invalid());
            }
            numbers[i] = part.parse().map_err(|_| invalid())?;
        }
        if let Some(pre) = &prerelease {
            if pre.is_empty()
                || pre.split('.').any(|seg| {
                    seg.is_empty()
                        || !seg.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
                        || (seg.len() > 1
                            && seg.starts_with('0')
                            && seg.bytes().all(|b| b.is_ascii_digit()))
                })
            {
                return Err(invalid());
            }
        }
        Ok(Self {
            major: numbers[0],
            minor: numbers[1],
            patch: numbers[2],
            prerelease,
        })
    }

    /// Caret-style compatibility: `actual` satisfies `required` when
    /// it is at least `required` within the same major (for 0.x,
    /// within the same minor, per semver convention).
    /// Caret 相容：同 major（0.x 同 minor）且不低於要求版本。
    pub fn is_compatible(required: &SemVer, actual: &SemVer) -> bool {
        if actual < required {
            return false;
        }
        if required.major > 0 {
            actual.major == required.major
        } else {
            actual.major == 0 && actual.minor == required.minor
        }
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if let Some(pre) = &self.prerelease {
            write!(f, "-{pre}")?;
        }
        Ok(())
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        let core =
            (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch));
        if core != Ordering::Equal {
            return core;
        }
        // A release outranks its prereleases. / 正式版高於預發行版
        match (&self.prerelease, &other.prerelease) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(a), Some(b)) => compare_prerelease(a, b),
        }
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn compare_prerelease(a: &str, b: &str) -> Ordering {
    let a_parts: Vec<&str> = a.split('.').collect();
    let b_parts: Vec<&str> = b.split('.').collect();
    for i in 0..a_parts.len().max(b_parts.len()) {
        match (a_parts.get(i), b_parts.get(i)) {
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (None, None) => return Ordering::Equal,
            (Some(x), Some(y)) => {
                let x_num = x.parse::<u64>().ok();
                let y_num = y.parse::<u64>().ok();
                let ord = match (x_num, y_num) {
                    (Some(xn), Some(yn)) => xn.cmp(&yn),
                    // Numeric identifiers rank below alphanumeric.
                    (Some(_), None) => Ordering::Less,
                    (None, Some(_)) => Ordering::Greater,
                    (None, None) => x.cmp(y),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
    Ordering::Equal
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PromptError {
    EmptyName,
    EmptyPrompt,
    InvalidVersion(String),
    /// Same name+version already registered with different content.
    /// 同名同版已登錄且內容不同。
    DuplicateVersion {
        name: String,
        version: SemVer,
    },
}

impl fmt::Display for PromptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "prompt name must not be empty / prompt 名稱不可為空"),
            Self::EmptyPrompt => {
                write!(f, "prompt text must not be empty / prompt 原文不可為空")
            }
            Self::InvalidVersion(v) => {
                write!(f, "invalid semver version: {v} / 版本格式無效：{v}")
            }
            Self::DuplicateVersion { name, version } => write!(
                f,
                "prompt {name}@{version} already registered with different content; bump the version / 同名同版內容不同，請升版號"
            ),
        }
    }
}

impl std::error::Error for PromptError {}

/// One registered prompt version. Stores hash + length only.
/// 一筆登錄版本；只存雜湊與長度，不存原文。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptVersion {
    pub name: String,
    pub version: SemVer,
    /// SHA-256 hex of the exact prompt bytes.
    pub sha256: String,
    pub bytes: usize,
}

impl PromptVersion {
    pub fn register(name: &str, version: &str, prompt: &str) -> Result<Self, PromptError> {
        if name.trim().is_empty() {
            return Err(PromptError::EmptyName);
        }
        if prompt.is_empty() {
            return Err(PromptError::EmptyPrompt);
        }
        Ok(Self {
            name: name.trim().to_string(),
            version: SemVer::parse(version)?,
            sha256: sha256_hex(prompt.as_bytes()),
            bytes: prompt.len(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptVerify {
    Match,
    Mismatch,
    /// Not registered; cannot judge, never a pass.
    /// 未登錄；無法判讀，不假裝通過。
    CannotJudge,
}

impl PromptVerify {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Match, Lang::ZhTw) => "雜湊相符",
            (Self::Match, Lang::En) => "Hash matches",
            (Self::Mismatch, Lang::ZhTw) => "雜湊不符（內容已變更）",
            (Self::Mismatch, Lang::En) => "Hash mismatch (content changed)",
            (Self::CannotJudge, Lang::ZhTw) => "無法判讀（未登錄）",
            (Self::CannotJudge, Lang::En) => "Cannot judge (not registered)",
        }
    }
}

/// In-memory registry of immutable prompt versions.
/// 不可變 prompt 版本的記憶體登錄表。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromptRegistry {
    entries: Vec<PromptVersion>,
}

impl PromptRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Register a version. Re-registering identical name+version+
    /// content is idempotent; different content is an error.
    /// 登錄版本；相同內容重複登錄為冪等，不同內容為錯誤。
    pub fn register(
        &mut self,
        name: &str,
        version: &str,
        prompt: &str,
    ) -> Result<PromptVersion, PromptError> {
        let candidate = PromptVersion::register(name, version, prompt)?;
        if let Some(existing) = self.get(&candidate.name, &candidate.version) {
            if existing.sha256 == candidate.sha256 {
                return Ok(existing.clone());
            }
            return Err(PromptError::DuplicateVersion {
                name: candidate.name,
                version: candidate.version,
            });
        }
        self.entries.push(candidate.clone());
        Ok(candidate)
    }

    pub fn get(&self, name: &str, version: &SemVer) -> Option<&PromptVersion> {
        self.entries
            .iter()
            .find(|e| e.name == name.trim() && &e.version == version)
    }

    /// Highest registered version for a name, if any.
    /// 該名稱已登錄的最高版本。
    pub fn latest(&self, name: &str) -> Option<&PromptVersion> {
        self.entries
            .iter()
            .filter(|e| e.name == name.trim())
            .max_by(|a, b| a.version.cmp(&b.version))
    }

    /// All registered versions for a name, ascending.
    /// 該名稱所有已登錄版本（升冪）。
    pub fn versions(&self, name: &str) -> Vec<&PromptVersion> {
        let mut versions: Vec<&PromptVersion> = self
            .entries
            .iter()
            .filter(|e| e.name == name.trim())
            .collect();
        versions.sort_by(|a, b| a.version.cmp(&b.version));
        versions
    }

    /// Verify prompt text against a registered version.
    /// 以登錄版本驗證 prompt 原文。
    pub fn verify(&self, name: &str, version: &SemVer, prompt: &str) -> PromptVerify {
        match self.get(name, version) {
            None => PromptVerify::CannotJudge,
            Some(entry) => {
                if entry.sha256 == sha256_hex(prompt.as_bytes()) && entry.bytes == prompt.len() {
                    PromptVerify::Match
                } else {
                    PromptVerify::Mismatch
                }
            }
        }
    }
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> SemVer {
        SemVer::parse(s).expect("valid semver")
    }

    #[test]
    fn semver_parse_and_order() {
        assert_eq!(v("v1.2.3").to_string(), "1.2.3");
        assert!(v("1.0.0-alpha") < v("1.0.0-alpha.1"));
        assert!(v("1.0.0-alpha.1") < v("1.0.0-alpha.beta"));
        assert!(v("1.0.0-beta") < v("1.0.0-beta.2"));
        assert!(v("1.0.0-rc.1") < v("1.0.0"));
        assert!(v("1.9.9") < v("1.10.0"));
        assert!(v("2.0.0") > v("1.999.999"));
    }

    #[test]
    fn semver_rejects_invalid() {
        for bad in [
            "",
            "1.2",
            "1.2.3.4",
            "01.2.3",
            "1.2.x",
            "1.2.3+build",
            "1.2.3-01",
            "a.b.c",
        ] {
            assert!(SemVer::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn semver_compatibility() {
        assert!(SemVer::is_compatible(&v("1.2.0"), &v("1.9.0")));
        assert!(!SemVer::is_compatible(&v("1.2.0"), &v("2.0.0")));
        assert!(!SemVer::is_compatible(&v("1.2.0"), &v("1.1.9")));
        // 0.x: minor is the breaking boundary.
        assert!(SemVer::is_compatible(&v("0.2.0"), &v("0.2.9")));
        assert!(!SemVer::is_compatible(&v("0.2.0"), &v("0.3.0")));
    }

    #[test]
    fn hash_known_vector_and_no_text_stored() {
        let entry = PromptVersion::register("demo", "0.1.0", "abc").expect("register");
        assert_eq!(
            entry.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(entry.bytes, 3);
        let debug = format!("{entry:?}");
        assert!(!debug.contains("abc\""));
    }

    #[test]
    fn registry_immutable_versions() {
        let mut registry = PromptRegistry::new();
        registry
            .register("classify", "1.0.0", "prompt one")
            .expect("first");
        // Idempotent re-register with identical content.
        registry
            .register("classify", "1.0.0", "prompt one")
            .expect("idempotent");
        assert_eq!(registry.len(), 1);
        // Same version, different content: error, never overwrite.
        let err = registry.register("classify", "1.0.0", "prompt changed");
        assert!(matches!(err, Err(PromptError::DuplicateVersion { .. })));
        // Bump the version instead.
        registry
            .register("classify", "1.1.0", "prompt changed")
            .expect("bumped");
        assert_eq!(
            registry.latest("classify").map(|e| e.version.to_string()),
            Some("1.1.0".to_string())
        );
        assert_eq!(registry.versions("classify").len(), 2);
    }

    #[test]
    fn verify_outcomes() {
        let mut registry = PromptRegistry::new();
        registry
            .register("classify", "1.0.0", "prompt one")
            .expect("register");
        assert_eq!(
            registry.verify("classify", &v("1.0.0"), "prompt one"),
            PromptVerify::Match
        );
        // Trailing whitespace is a different hash (exact bytes).
        assert_eq!(
            registry.verify("classify", &v("1.0.0"), "prompt one\n"),
            PromptVerify::Mismatch
        );
        // Unregistered version cannot judge, never passes.
        assert_eq!(
            registry.verify("classify", &v("9.9.9"), "prompt one"),
            PromptVerify::CannotJudge
        );
        assert_eq!(
            registry.verify("unknown", &v("1.0.0"), "prompt one"),
            PromptVerify::CannotJudge
        );
    }

    #[test]
    fn register_rejects_empty() {
        assert_eq!(
            PromptVersion::register(" ", "1.0.0", "x"),
            Err(PromptError::EmptyName)
        );
        assert_eq!(
            PromptVersion::register("demo", "1.0.0", ""),
            Err(PromptError::EmptyPrompt)
        );
    }
}
