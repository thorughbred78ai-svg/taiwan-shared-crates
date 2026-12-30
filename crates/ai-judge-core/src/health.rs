//! Model health checks （模型健康檢查） with a circuit breaker.
//!
//! A model that has never been probed is `Unknown`, not `Healthy`
//! （無法判讀 != 安全）. Three consecutive failures trip `Down`; while down
//! and inside the cooldown, [`ModelHealth::should_attempt`] is false so
//! callers enqueue offline instead of hammering a dead endpoint.
//!
//! [`probe_http`] is a dependency-free HTTP/1.0 GET over `std::net`,
//! sized for loopback model servers (e.g. Ollama `GET /api/tags`).
//! It sends no credentials and caps the response it will read.

use serde::Serialize;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

pub const FAILURES_TO_DOWN: u32 = 3;
pub const DEFAULT_DEGRADED_LATENCY_MS: u64 = 5_000;
const MAX_RESPONSE_BYTES: usize = 256 * 1024;
const MAX_SNIPPET_CHARS: usize = 32 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Unknown,
    Healthy,
    Degraded,
    Down,
}

impl HealthStatus {
    pub fn label_zh(&self) -> &'static str {
        match self {
            Self::Unknown => "無法判讀（尚未檢查）",
            Self::Healthy => "正常",
            Self::Degraded => "降級",
            Self::Down => "離線",
        }
    }
    pub fn label_en(&self) -> &'static str {
        match self {
            Self::Unknown => "cannot judge (not checked yet)",
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Down => "down",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelHealth {
    pub model: String,
    pub status: HealthStatus,
    pub checks: u64,
    pub failures: u64,
    pub consecutive_failures: u32,
    pub last_check_epoch: Option<i64>,
    pub last_ok_epoch: Option<i64>,
    pub last_latency_ms: Option<u64>,
    pub ewma_latency_ms: Option<f64>,
    pub last_error: Option<String>,
}

impl ModelHealth {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
            status: HealthStatus::Unknown,
            checks: 0,
            failures: 0,
            consecutive_failures: 0,
            last_check_epoch: None,
            last_ok_epoch: None,
            last_latency_ms: None,
            ewma_latency_ms: None,
            last_error: None,
        }
    }

    pub fn record(
        &mut self,
        ok: bool,
        latency_ms: Option<u64>,
        now_epoch: i64,
        degraded_latency_ms: u64,
        error: Option<String>,
    ) {
        self.checks += 1;
        self.last_check_epoch = Some(now_epoch);
        if let Some(ms) = latency_ms {
            self.last_latency_ms = Some(ms);
            self.ewma_latency_ms = Some(match self.ewma_latency_ms {
                Some(prev) => prev * 0.7 + ms as f64 * 0.3,
                None => ms as f64,
            });
        }
        if ok {
            self.consecutive_failures = 0;
            self.last_ok_epoch = Some(now_epoch);
            self.last_error = None;
            self.status = match latency_ms {
                Some(ms) if ms > degraded_latency_ms => HealthStatus::Degraded,
                _ => HealthStatus::Healthy,
            };
        } else {
            self.failures += 1;
            self.consecutive_failures += 1;
            self.last_error = error;
            self.status = if self.consecutive_failures >= FAILURES_TO_DOWN {
                HealthStatus::Down
            } else {
                HealthStatus::Degraded
            };
        }
    }

    /// Circuit breaker: while `Down` inside the cooldown, do not attempt —
    /// enqueue offline and probe again after the cooldown.
    pub fn should_attempt(&self, now_epoch: i64, cooldown_secs: i64) -> bool {
        if self.status != HealthStatus::Down {
            return true;
        }
        match self.last_check_epoch {
            Some(t) => now_epoch - t >= cooldown_secs,
            None => true,
        }
    }

    /// True when the last check is missing or older than `max_age_secs`;
    /// a stale `Healthy` must be shown as stale, not as current fact.
    pub fn is_stale(&self, now_epoch: i64, max_age_secs: i64) -> bool {
        match self.last_check_epoch {
            Some(t) => now_epoch - t > max_age_secs,
            None => true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct HealthView {
    #[serde(flatten)]
    pub health: ModelHealth,
    pub status_zh: &'static str,
    pub status_en: &'static str,
    pub stale: bool,
}

#[derive(Debug, Clone)]
pub struct HealthRegistry {
    models: BTreeMap<String, ModelHealth>,
    pub degraded_latency_ms: u64,
}

impl Default for HealthRegistry {
    fn default() -> Self {
        Self {
            models: BTreeMap::new(),
            degraded_latency_ms: DEFAULT_DEGRADED_LATENCY_MS,
        }
    }
}

impl HealthRegistry {
    pub fn register(&mut self, model: &str) {
        self.models
            .entry(model.to_string())
            .or_insert_with(|| ModelHealth::new(model));
    }

    pub fn record(
        &mut self,
        model: &str,
        ok: bool,
        latency_ms: Option<u64>,
        now_epoch: i64,
        error: Option<String>,
    ) {
        let threshold = self.degraded_latency_ms;
        self.models
            .entry(model.to_string())
            .or_insert_with(|| ModelHealth::new(model))
            .record(ok, latency_ms, now_epoch, threshold, error);
    }

    pub fn get(&self, model: &str) -> Option<&ModelHealth> {
        self.models.get(model)
    }

    /// Sorted snapshot for a dashboard/API; `stale` flags old data.
    pub fn snapshot(&self, now_epoch: i64, stale_after_secs: i64) -> Vec<HealthView> {
        self.models
            .values()
            .map(|h| HealthView {
                status_zh: h.status.label_zh(),
                status_en: h.status.label_en(),
                stale: h.is_stale(now_epoch, stale_after_secs),
                health: h.clone(),
            })
            .collect()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ProbeResult {
    pub ok: bool,
    pub status_code: Option<u16>,
    pub latency_ms: u64,
    /// Response body, capped; enough to check a model name is listed.
    pub body_snippet: String,
    pub error: Option<String>,
}

impl ProbeResult {
    fn fail(latency_ms: u64, error: String) -> Self {
        Self {
            ok: false,
            status_code: None,
            latency_ms,
            body_snippet: String::new(),
            error: Some(error),
        }
    }
}

/// Dependency-free HTTP/1.0 GET probe. Sends no credentials. Rejects
/// CR/LF in host/path (request-smuggling guard) and caps the response.
pub fn probe_http(host: &str, port: u16, path: &str, timeout: Duration) -> ProbeResult {
    let started = Instant::now();
    let elapsed = || started.elapsed().as_millis() as u64;
    if host.is_empty()
        || host.contains(['\r', '\n', ' ', '/'])
        || !path.starts_with('/')
        || path.contains(['\r', '\n', ' '])
    {
        return ProbeResult::fail(elapsed(), "invalid host or path".to_string());
    }
    let addr = match format!("{host}:{port}").to_socket_addrs() {
        Ok(mut it) => match it.next() {
            Some(a) => a,
            None => return ProbeResult::fail(elapsed(), "host did not resolve".to_string()),
        },
        Err(e) => return ProbeResult::fail(elapsed(), format!("resolve failed: {e}")),
    };
    let mut stream = match TcpStream::connect_timeout(&addr, timeout) {
        Ok(s) => s,
        Err(e) => return ProbeResult::fail(elapsed(), format!("connect failed: {e}")),
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    if let Err(e) = stream.write_all(req.as_bytes()) {
        return ProbeResult::fail(elapsed(), format!("write failed: {e}"));
    }
    let mut buf = Vec::with_capacity(8192);
    let mut chunk = [0u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if buf.len() >= MAX_RESPONSE_BYTES {
                    break;
                }
            }
            Err(e) => return ProbeResult::fail(elapsed(), format!("read failed: {e}")),
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let status_code = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok());
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    let body_snippet: String = body.chars().take(MAX_SNIPPET_CHARS).collect();
    match status_code {
        Some(code) => ProbeResult {
            ok: (200..300).contains(&code),
            status_code: Some(code),
            latency_ms: elapsed(),
            body_snippet,
            error: if (200..300).contains(&code) {
                None
            } else {
                Some(format!("HTTP {code}"))
            },
        },
        None => ProbeResult::fail(elapsed(), "no HTTP status line in response".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn unknown_until_checked_then_transitions() {
        let mut h = ModelHealth::new("qwen3.5:0.8b");
        assert_eq!(h.status, HealthStatus::Unknown);
        assert!(h.is_stale(100, 60));
        h.record(true, Some(120), 100, 5_000, None);
        assert_eq!(h.status, HealthStatus::Healthy);
        assert!(!h.is_stale(130, 60));
        assert!(h.is_stale(200, 60));
        h.record(true, Some(9_000), 200, 5_000, None); // slow but up
        assert_eq!(h.status, HealthStatus::Degraded);
        h.record(false, None, 300, 5_000, Some("refused".into()));
        assert_eq!(h.status, HealthStatus::Degraded);
        h.record(false, None, 310, 5_000, None);
        h.record(false, None, 320, 5_000, None);
        assert_eq!(h.status, HealthStatus::Down);
        // Circuit breaker: cooldown from last check (320).
        assert!(!h.should_attempt(340, 60));
        assert!(h.should_attempt(380, 60));
        h.record(true, Some(100), 400, 5_000, None);
        assert_eq!(h.status, HealthStatus::Healthy);
        assert_eq!(h.consecutive_failures, 0);
    }

    #[test]
    fn registry_snapshot_is_sorted_with_labels() {
        let mut r = HealthRegistry::default();
        r.register("qwen3.5:2b");
        r.record("qwen3.5:0.8b", true, Some(50), 100, None);
        let snap = r.snapshot(110, 60);
        assert_eq!(snap[0].health.model, "qwen3.5:0.8b");
        assert_eq!(snap[1].health.status, HealthStatus::Unknown);
        assert!(snap[1].stale);
        assert!(snap[1].status_zh.contains("無法判讀"));
    }

    #[test]
    fn probe_http_against_local_listener() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut req = [0u8; 1024];
            let _ = s.read(&mut req);
            let body = r#"{"models":[{"name":"qwen3.5:0.8b"}]}"#;
            let _ = write!(
                s,
                "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n{body}"
            );
        });
        let r = probe_http("127.0.0.1", port, "/api/tags", Duration::from_secs(3));
        server.join().unwrap();
        assert!(r.ok, "{r:?}");
        assert_eq!(r.status_code, Some(200));
        assert!(r.body_snippet.contains("qwen3.5:0.8b"));
    }

    #[test]
    fn probe_rejects_injection_and_dead_port() {
        let bad = probe_http(
            "127.0.0.1",
            11434,
            "/x\r\nInjected: 1",
            Duration::from_millis(200),
        );
        assert!(!bad.ok);
        // Bind then drop to get a (very likely) closed port.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let dead = probe_http("127.0.0.1", port, "/api/tags", Duration::from_millis(500));
        assert!(!dead.ok);
        assert!(dead.error.is_some());
    }
}
