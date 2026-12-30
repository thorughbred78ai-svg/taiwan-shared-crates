//! Shared core crate for the Taiwan Rust service series.
//! 台灣 Rust 服務系列共用核心：綁定位址解析、閒置追蹤、健康檢查、雙語輔助、
//! 選用 systemd socket activation（`runtime`）與 mimalloc v3 巨集（`mimalloc`）。
//! Creator: HHHuang. License: MIT.
//!
//! Design rules shared by every service built on this crate:
//! - Bind precedence: `BIND_ADDR` > `PORT` > default `127.0.0.1:<default_port>`.
//! - Local-first: default bind is loopback only; expose explicitly if needed.
//! - Idle exit (default 600s) pairs with systemd socket activation so
//!   low-frequency services cost ~0 RAM while unused.
//! - No secrets in code or repo: keys come from environment files (mode 600).

use serde::Serialize;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[cfg(feature = "mimalloc")]
pub use mimalloc;

/// Install `mimalloc` v3 as the binary's global allocator.
///
/// Consuming binaries opt in explicitly (e.g. gated behind their own
/// `#[cfg(feature = "mimalloc")]`) so library crates and platforms like
/// Termux are never forced onto mimalloc.
#[cfg(feature = "mimalloc")]
#[macro_export]
macro_rules! define_global_allocator {
    () => {
        #[global_allocator]
        static GLOBAL: $crate::mimalloc::MiMalloc = $crate::mimalloc::MiMalloc;
    };
}

/// Default idle timeout in seconds (socket-activation friendly).
pub const DEFAULT_IDLE_SECS: u64 = 600;

/// Resolve the bind address. Precedence: `BIND_ADDR` > `PORT` > default.
/// Empty/whitespace values are treated as unset; an invalid `PORT`
/// falls back to `default_port` instead of crashing.
pub fn resolve_bind(bind_addr: Option<&str>, port: Option<&str>, default_port: u16) -> String {
    if let Some(addr) = bind_addr.map(str::trim).filter(|s| !s.is_empty()) {
        return addr.to_string();
    }
    let port = port
        .map(str::trim)
        .and_then(|s| s.parse::<u16>().ok())
        .filter(|p| *p != 0)
        .unwrap_or(default_port);
    format!("127.0.0.1:{port}")
}

/// Same as [`resolve_bind`], reading `BIND_ADDR` / `PORT` from the environment.
pub fn bind_from_env(default_port: u16) -> String {
    resolve_bind(
        std::env::var("BIND_ADDR").ok().as_deref(),
        std::env::var("PORT").ok().as_deref(),
        default_port,
    )
}

/// Parse `IDLE_TIMEOUT_SECS`. `0` disables idle exit. Invalid/unset -> 600.
pub fn parse_idle_secs(raw: Option<&str>) -> u64 {
    raw.map(str::trim)
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(DEFAULT_IDLE_SECS)
}

pub fn idle_secs_from_env() -> u64 {
    parse_idle_secs(std::env::var("IDLE_TIMEOUT_SECS").ok().as_deref())
}

/// Tracks last request time for idle-exit decisions.
pub struct Activity {
    last: Mutex<Instant>,
}

impl Default for Activity {
    fn default() -> Self {
        Self::new()
    }
}

impl Activity {
    pub fn new() -> Self {
        Self {
            last: Mutex::new(Instant::now()),
        }
    }
    pub fn touch(&self) {
        if let Ok(mut g) = self.last.lock() {
            *g = Instant::now();
        }
    }
    pub fn idle_for(&self) -> Duration {
        self.last.lock().map(|g| g.elapsed()).unwrap_or_default()
    }
    /// True when idle exit is enabled (`idle_secs > 0`) and exceeded.
    pub fn should_exit(&self, idle_secs: u64) -> bool {
        idle_secs > 0 && self.idle_for() > Duration::from_secs(idle_secs)
    }
}

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Standard `/healthz` payload. `status` is "ok" only when the process
/// itself is serving; upstream/data health belongs in service-specific
/// fields — never fake "ok" for data you could not read (無法判讀 != 安全).
#[derive(Debug, Clone, Serialize)]
pub struct Health {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
    pub uptime_secs: u64,
    pub idle_secs: u64,
    pub now_epoch: i64,
}

impl Health {
    pub fn new(
        service: &'static str,
        version: &'static str,
        started: Instant,
        activity: &Activity,
    ) -> Self {
        Self {
            status: "ok",
            service,
            version,
            uptime_secs: started.elapsed().as_secs(),
            idle_secs: activity.idle_for().as_secs(),
            now_epoch: now_epoch(),
        }
    }
}

/// UI language. Every user-visible string ships in both languages;
/// data-driven lists included (no residual Chinese in English mode).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    ZhTw,
    En,
}

impl Lang {
    pub fn parse(raw: Option<&str>) -> Lang {
        match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
            Some("en") | Some("en-us") | Some("english") => Lang::En,
            _ => Lang::ZhTw,
        }
    }
    pub fn pick<'a>(&self, zh: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::ZhTw => zh,
            Lang::En => en,
        }
    }
}

/// Runtime helpers for systemd socket activation, activity middleware,
/// and graceful shutdown (`feature = "runtime"`).
#[cfg(feature = "runtime")]
pub mod runtime {
    use super::Activity;
    use std::sync::Arc;
    use std::time::Duration;

    /// Check whether `LISTEN_FDS` indicates systemd socket activation.
    pub fn has_listen_fds(raw: Option<&str>) -> bool {
        raw.map(str::trim)
            .and_then(|s| s.parse::<i32>().ok())
            .map(|n| n >= 1)
            .unwrap_or(false)
    }

    /// Acquire the systemd socket-activated listening socket (fd 3 on Unix).
    /// Returns `None` when `LISTEN_FDS` is unset or `< 1`.
    #[cfg(unix)]
    pub fn socket_activated_listener() -> Option<std::io::Result<tokio::net::TcpListener>> {
        if !has_listen_fds(std::env::var("LISTEN_FDS").ok().as_deref()) {
            return None;
        }
        use std::os::unix::io::FromRawFd;
        // SAFETY: systemd guarantees fd 3 is the listening socket when
        // LISTEN_FDS >= 1; ownership transfers to the TcpListener exactly once.
        let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
        Some(
            std_listener
                .set_nonblocking(true)
                .and_then(|()| tokio::net::TcpListener::from_std(std_listener)),
        )
    }

    #[cfg(not(unix))]
    pub fn socket_activated_listener() -> Option<std::io::Result<tokio::net::TcpListener>> {
        None
    }

    /// Return the systemd socket-activated listener if present, otherwise
    /// bind `addr` directly.
    pub async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
        if let Some(res) = socket_activated_listener() {
            return res;
        }
        tokio::net::TcpListener::bind(addr).await
    }

    /// Attach an axum middleware layer that refreshes `activity` on every request.
    pub fn with_activity_tracking(router: axum::Router, activity: Arc<Activity>) -> axum::Router {
        router.layer(axum::middleware::from_fn(
            move |req: axum::extract::Request, next: axum::middleware::Next| {
                let act = activity.clone();
                async move {
                    act.touch();
                    next.run(req).await
                }
            },
        ))
    }

    /// Future that resolves on Ctrl-C, SIGTERM (Unix), or when `activity`
    /// stays idle past `idle_secs` (`0` disables idle exit).
    pub async fn shutdown_signal(activity: Arc<Activity>, idle_secs: u64) {
        let ctrl_c = async {
            let _ = tokio::signal::ctrl_c().await;
        };
        #[cfg(unix)]
        let terminate = async {
            match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
                Ok(mut sig) => {
                    sig.recv().await;
                }
                Err(_) => std::future::pending::<()>().await,
            }
        };
        #[cfg(not(unix))]
        let terminate = std::future::pending::<()>();

        let idle = async {
            if idle_secs == 0 {
                std::future::pending::<()>().await;
            }
            let poll = Duration::from_secs(idle_secs.clamp(1, 5));
            loop {
                tokio::time::sleep(poll).await;
                if activity.should_exit(idle_secs) {
                    eprintln!("idle {idle_secs}s, graceful exit for socket activation");
                    return;
                }
            }
        };

        tokio::select! {
            _ = ctrl_c => eprintln!("Ctrl-C received, graceful shutdown"),
            _ = terminate => eprintln!("SIGTERM received, graceful shutdown"),
            _ = idle => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_addr_wins_over_port() {
        assert_eq!(
            resolve_bind(Some("0.0.0.0:9000"), Some("1234"), 8936),
            "0.0.0.0:9000"
        );
    }

    #[test]
    fn port_used_when_no_bind_addr() {
        assert_eq!(resolve_bind(None, Some("1234"), 8936), "127.0.0.1:1234");
        assert_eq!(
            resolve_bind(Some("  "), Some("1234"), 8936),
            "127.0.0.1:1234"
        );
    }

    #[test]
    fn default_and_invalid_port() {
        assert_eq!(resolve_bind(None, None, 8936), "127.0.0.1:8936");
        assert_eq!(resolve_bind(None, Some("abc"), 8936), "127.0.0.1:8936");
        assert_eq!(resolve_bind(None, Some("0"), 8936), "127.0.0.1:8936");
        assert_eq!(resolve_bind(None, Some("99999"), 8936), "127.0.0.1:8936");
    }

    #[test]
    fn idle_parse() {
        assert_eq!(parse_idle_secs(None), 600);
        assert_eq!(parse_idle_secs(Some("0")), 0);
        assert_eq!(parse_idle_secs(Some(" 30 ")), 30);
        assert_eq!(parse_idle_secs(Some("x")), 600);
    }

    #[test]
    fn activity_idle_exit() {
        let a = Activity::new();
        assert!(!a.should_exit(600));
        assert!(!a.should_exit(0));
        a.touch();
        assert!(a.idle_for() < Duration::from_secs(5));
    }

    #[test]
    fn lang_parse_and_pick() {
        assert_eq!(Lang::parse(Some("en")), Lang::En);
        assert_eq!(Lang::parse(Some("en-US")), Lang::En);
        assert_eq!(Lang::parse(Some("zh-TW")), Lang::ZhTw);
        assert_eq!(Lang::parse(None), Lang::ZhTw);
        assert_eq!(Lang::En.pick("中文", "English"), "English");
        assert_eq!(Lang::ZhTw.pick("中文", "English"), "中文");
    }

    #[test]
    fn health_payload() {
        let a = Activity::new();
        let h = Health::new("demo", "0.1.0", Instant::now(), &a);
        assert_eq!(h.status, "ok");
        assert_eq!(h.service, "demo");
        assert!(h.now_epoch > 0);
    }

    #[cfg(feature = "runtime")]
    #[test]
    fn listen_fds_parsing() {
        assert!(!runtime::has_listen_fds(None));
        assert!(!runtime::has_listen_fds(Some("")));
        assert!(!runtime::has_listen_fds(Some("0")));
        assert!(!runtime::has_listen_fds(Some("abc")));
        assert!(runtime::has_listen_fds(Some("1")));
        assert!(runtime::has_listen_fds(Some(" 2 ")));
    }
}
