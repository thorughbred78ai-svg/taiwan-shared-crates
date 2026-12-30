//! Local-only demo / smoke check （本機示範）: probe Ollama on loopback,
//! then print the quota dashboard, health snapshot, queue and cache stats
//! as one JSON document. No keys, no external network, synthetic payloads.
//!
//! Run: `cargo run -p ai-judge-core --example local_dashboard`
//! Exit code 0 when at least one model is healthy, 2 otherwise.

use ai_judge_core::{
    probe_http, HealthRegistry, HealthStatus, JudgeCache, ModelPrice, OfflineQueue, QuotaLedger,
    UsageEvent,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn main() {
    let now = now_epoch();
    let models = ["qwen3.5:0.8b", "qwen3.5:2b"];

    // 1) Model health: one loopback probe, per-model presence check.
    let probe = probe_http("127.0.0.1", 11434, "/api/tags", Duration::from_secs(3));
    let mut health = HealthRegistry::default();
    for model in models {
        health.register(model);
        let listed = probe.body_snippet.contains(model);
        let ok = probe.ok && listed;
        let error = if ok {
            None
        } else if !probe.ok {
            probe.error.clone()
        } else {
            Some("model not listed by /api/tags".to_string())
        };
        health.record(model, ok, Some(probe.latency_ms), now, error);
    }
    let any_healthy = models
        .iter()
        .any(|m| health.get(m).map(|h| h.status) == Some(HealthStatus::Healthy));

    // 2) Cost/quota dashboard: local models explicitly free, no quota set
    //    => quota state stays "unknown" (cannot judge), never faked ok.
    let mut ledger = QuotaLedger::default();
    for model in models {
        ledger.set_price(model, ModelPrice::local_free());
    }
    ledger.record(UsageEvent::cached(models[0], 0, 0, now));

    // 3) Offline queue + cache with clearly synthetic demo payloads.
    let mut queue = OfflineQueue::default();
    queue.enqueue(models[0], "demo-synthetic-payload", now);
    let mut cache = JudgeCache::default();
    cache.put_batch(&[(models[0], "demo prompt", "demo judgment")], now);
    let _ = cache.get_batch(&[(models[0], "demo prompt"), (models[0], "demo miss")], now);

    let out = serde_json::json!({
        "demo": true,
        "note_zh": "本機示範：合成資料，無金鑰、無個資、未連外網",
        "note_en": "Local demo: synthetic data, no keys, no personal data, no external network",
        "probe": { "ok": probe.ok, "status_code": probe.status_code, "latency_ms": probe.latency_ms },
        "health": health.snapshot(now, 300),
        "dashboard": ledger.dashboard(now),
        "queue": queue.stats(now),
        "cache": cache.stats(),
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
    std::process::exit(if any_healthy { 0 } else { 2 });
}
