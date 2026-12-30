//! Security Gateway: hashed API keys, rate limiting, audit log.
//! 安全閘道：API 金鑰雜湊儲存、token bucket 限流、稽核紀錄。
//! Creator: HHHuang. License: MIT.
//!
//! Keys are stored only as SHA-256 hashes; plaintext keys come from the
//! environment (mode 600 file) and never enter the repo or logs. Audit
//! entries record key id (never the key), path, and decision.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub fn hash_key(key: &str) -> String {
    let mut h = Sha256::new();
    h.update(key.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Constant-time equality for equal-length hex digests.
fn ct_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

#[derive(Debug, Default)]
pub struct ApiKeys {
    /// `key_id -> sha256 hex of the key`
    entries: HashMap<String, String>,
}

impl ApiKeys {
    /// Parse `"id1:key1,id2:key2"` from environment. Empty = no keys
    /// configured (gateway reports cannot_judge, never fake-auth).
    pub fn from_env_value(raw: &str) -> Self {
        let mut entries = HashMap::new();
        for pair in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            if let Some((id, key)) = pair.split_once(':') {
                if !id.trim().is_empty() && !key.trim().is_empty() {
                    entries.insert(id.trim().to_string(), hash_key(key.trim()));
                }
            }
        }
        Self { entries }
    }

    pub fn is_configured(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Returns the `key_id` when the presented key matches.
    pub fn authenticate(&self, presented: &str) -> Option<String> {
        let digest = hash_key(presented);
        self.entries
            .iter()
            .find(|(_, stored)| ct_eq(stored, &digest))
            .map(|(id, _)| id.clone())
    }
}

/// Token bucket per identity. Default: burst 60, refill 1/sec.
pub struct RateLimiter {
    buckets: Mutex<HashMap<String, (f64, Instant)>>,
    pub capacity: f64,
    pub refill_per_sec: f64,
}

impl RateLimiter {
    pub fn new(capacity: f64, refill_per_sec: f64) -> Self {
        Self {
            buckets: Mutex::new(HashMap::new()),
            capacity,
            refill_per_sec,
        }
    }

    pub fn allow(&self, identity: &str) -> bool {
        self.allow_at(identity, Instant::now())
    }

    pub fn allow_at(&self, identity: &str, now: Instant) -> bool {
        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        let (tokens, last) = map
            .entry(identity.to_string())
            .or_insert((self.capacity, now));
        let elapsed = now.duration_since(*last).as_secs_f64();
        *tokens = (*tokens + elapsed * self.refill_per_sec).min(self.capacity);
        *last = now;
        if *tokens >= 1.0 {
            *tokens -= 1.0;
            true
        } else {
            false
        }
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new(60.0, 1.0)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AuditEntry {
    pub epoch: i64,
    pub identity: String,
    pub method: String,
    pub path: String,
    /// `allow | deny_auth | deny_rate | cannot_judge`
    pub decision: String,
}

pub struct AuditLog {
    entries: Mutex<VecDeque<AuditEntry>>,
    capacity: usize,
}

impl AuditLog {
    pub fn new(capacity: usize) -> Self {
        Self {
            entries: Mutex::new(VecDeque::new()),
            capacity: capacity.max(1),
        }
    }

    pub fn record(&self, identity: &str, method: &str, path: &str, decision: &str) {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut q = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        if q.len() >= self.capacity {
            q.pop_front();
        }
        q.push_back(AuditEntry {
            epoch,
            identity: identity.into(),
            method: method.into(),
            path: path.into(),
            decision: decision.into(),
        });
    }

    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        let q = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        q.iter().rev().take(limit).cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.entries.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub const DEFAULT_AUDIT_CAPACITY: usize = 500;

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn keys_hashed_and_authenticate() {
        let keys = ApiKeys::from_env_value("alice:s3cret,bob:hunter2");
        assert!(keys.is_configured());
        assert_eq!(keys.authenticate("s3cret").as_deref(), Some("alice"));
        assert!(keys.authenticate("wrong").is_none());
        assert!(!ApiKeys::from_env_value("").is_configured());
        assert!(!ApiKeys::from_env_value("no-colon").is_configured());
    }

    #[test]
    fn rate_limit_burst_then_refill() {
        let rl = RateLimiter::new(2.0, 1.0);
        let t0 = Instant::now();
        assert!(rl.allow_at("ip", t0));
        assert!(rl.allow_at("ip", t0));
        assert!(!rl.allow_at("ip", t0));
        assert!(rl.allow_at("other", t0));
        assert!(rl.allow_at("ip", t0 + Duration::from_secs(1)));
    }

    #[test]
    fn audit_ring_caps_and_orders() {
        let log = AuditLog::new(2);
        log.record("a", "GET", "/ogc", "allow");
        log.record("a", "GET", "/api", "deny_auth");
        log.record("b", "POST", "/api", "allow");
        assert_eq!(log.len(), 2);
        assert_eq!(log.recent(1)[0].identity, "b");
    }
}
