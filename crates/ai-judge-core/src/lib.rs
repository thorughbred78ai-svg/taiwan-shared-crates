//! AI judgment optimization core (Batch 3) for the Taiwan Rust service series.
//! AI 判斷優化核心（批次 3）：成本/額度儀表、離線佇列、模型健康檢查、快取批次。
//! Creator: HHHuang. License: MIT.
//!
//! Design rules:
//! - Local-first, no keys, no telemetry: this crate never reads credentials,
//!   never phones home, and adds no dependency beyond the workspace set
//!   (`serde` / `serde_json` / `sha2`).
//! - 無法判讀 != 安全 (cannot judge != safe): an unset quota, an unknown
//!   model price, a never-probed model, and an empty cache hit-rate are all
//!   reported as `Unknown` / `None`, never faked as "ok" or zero cost.
//! - Privacy: cache keys are SHA-256 hashes (the raw prompt is not stored);
//!   the offline queue stores an opaque caller payload so work can replay
//!   after an outage — callers must not put secrets or personal data in it,
//!   and the on-disk queue file is written mode `0600` on Unix.
//! - AI output still needs a professional's final judgement; the dashboard
//!   payload carries that disclaimer in both languages.

pub mod cache;
pub mod health;
pub mod queue;
pub mod quota;

pub use cache::{CacheStats, JudgeCache};
pub use health::{probe_http, HealthRegistry, HealthStatus, HealthView, ModelHealth, ProbeResult};
pub use queue::{EnqueueOutcome, FailureOutcome, OfflineQueue, QueueItem, QueueStats};
pub use quota::{
    format_micro_usd, CallDecision, Dashboard, ModelPrice, ModelUsage, QuotaLedger, QuotaLimit,
    QuotaState, QuotaStatus, UsageEvent,
};

/// Shared SHA-256 hex helper (cache keys, queue ids).
pub(crate) fn sha256_hex(parts: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            h.update([0u8]);
        }
        h.update(p.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}
