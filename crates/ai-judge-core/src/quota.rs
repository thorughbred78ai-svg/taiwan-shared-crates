//! Cost / quota dashboard （成本/額度儀表）.
//!
//! Money is integer micro-USD (1 USD = 1_000_000) to avoid float drift.
//! A model with no configured price has *unknown* cost — the dashboard
//! flags `cost_complete = false` instead of silently counting it as free.
//! Local models (e.g. Ollama) should be registered explicitly with
//! [`ModelPrice::local_free`] so "free" is a decision, not a default.

use serde::Serialize;
use std::collections::BTreeMap;

pub const MICRO_PER_USD: u64 = 1_000_000;
/// Fraction of a limit at which the state becomes `Warning`.
pub const WARNING_RATIO: f64 = 0.8;
pub const DEFAULT_MAX_EVENTS: usize = 10_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ModelPrice {
    pub input_per_1k_micro_usd: u64,
    pub output_per_1k_micro_usd: u64,
}

impl ModelPrice {
    /// Explicitly free local model (Ollama etc.).  本機模型明確標示免費。
    pub fn local_free() -> Self {
        Self {
            input_per_1k_micro_usd: 0,
            output_per_1k_micro_usd: 0,
        }
    }

    /// Build from USD-per-1k-token prices; `None` for negative/NaN/infinite.
    pub fn from_usd_per_1k(input_usd: f64, output_usd: f64) -> Option<Self> {
        let conv = |v: f64| -> Option<u64> {
            if v.is_finite() && v >= 0.0 {
                Some((v * MICRO_PER_USD as f64).round() as u64)
            } else {
                None
            }
        };
        Some(Self {
            input_per_1k_micro_usd: conv(input_usd)?,
            output_per_1k_micro_usd: conv(output_usd)?,
        })
    }

    /// Cost of one call, rounded up to the next micro-USD.
    pub fn cost_micro_usd(&self, input_tokens: u64, output_tokens: u64) -> u64 {
        let total = input_tokens as u128 * self.input_per_1k_micro_usd as u128
            + output_tokens as u128 * self.output_per_1k_micro_usd as u128;
        let micro = total.div_ceil(1000);
        micro.min(u64::MAX as u128) as u64
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageEvent {
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub at_epoch: i64,
    /// Served from cache: counted as a saved call, cost 0.
    pub cached: bool,
}

impl UsageEvent {
    pub fn new(model: &str, input_tokens: u64, output_tokens: u64, at_epoch: i64) -> Self {
        Self {
            model: model.to_string(),
            input_tokens,
            output_tokens,
            at_epoch,
            cached: false,
        }
    }
    pub fn cached(model: &str, input_tokens: u64, output_tokens: u64, at_epoch: i64) -> Self {
        Self {
            cached: true,
            ..Self::new(model, input_tokens, output_tokens, at_epoch)
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct QuotaLimit {
    pub limit_cost_micro_usd: Option<u64>,
    pub limit_tokens: Option<u64>,
    pub window_start_epoch: i64,
    /// `<= 0` means a single open-ended window starting at `window_start_epoch`.
    pub window_secs: i64,
}

impl QuotaLimit {
    /// (current window start, reset epoch if the window rolls)
    fn window_at(&self, now_epoch: i64) -> (i64, Option<i64>) {
        if self.window_secs <= 0 || now_epoch < self.window_start_epoch {
            let reset = if self.window_secs > 0 {
                Some(self.window_start_epoch + self.window_secs)
            } else {
                None
            };
            return (self.window_start_epoch, reset);
        }
        let elapsed = now_epoch - self.window_start_epoch;
        let start = self.window_start_epoch + (elapsed / self.window_secs) * self.window_secs;
        (start, Some(start + self.window_secs))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaState {
    Within,
    Warning,
    Exceeded,
    /// No limit configured, or cost incomplete under a cost limit:
    /// cannot judge — never rendered as "ok".  無法判讀。
    Unknown,
}

impl QuotaState {
    pub fn label_zh(&self) -> &'static str {
        match self {
            Self::Within => "額度內",
            Self::Warning => "接近上限",
            Self::Exceeded => "已超額",
            Self::Unknown => "無法判讀（未設定額度或成本不完整）",
        }
    }
    pub fn label_en(&self) -> &'static str {
        match self {
            Self::Within => "within quota",
            Self::Warning => "near limit",
            Self::Exceeded => "quota exceeded",
            Self::Unknown => "cannot judge (no quota set or incomplete cost)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CallDecision {
    Allow,
    Warn,
    Deny,
    /// Cannot judge (no quota / unknown price): caller decides, we do not fake Allow.
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModelUsage {
    pub model: String,
    pub calls: u64,
    pub cached_calls: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_micro_usd: u64,
    /// False when any non-cached call had no configured price.
    pub cost_known: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuotaStatus {
    pub state: QuotaState,
    pub state_zh: &'static str,
    pub state_en: &'static str,
    pub used_cost_pct: Option<f64>,
    pub used_tokens_pct: Option<f64>,
    pub remaining_cost_micro_usd: Option<u64>,
    pub remaining_tokens: Option<u64>,
    pub window_start_epoch: Option<i64>,
    pub resets_at_epoch: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Dashboard {
    pub generated_at_epoch: i64,
    pub models: Vec<ModelUsage>,
    pub total_calls: u64,
    pub total_tokens: u64,
    pub total_cost_micro_usd: u64,
    pub total_cost_display: String,
    /// False => `total_cost_micro_usd` is a lower bound, not the real total.
    pub cost_complete: bool,
    pub cache_saved_calls: u64,
    pub quota: QuotaStatus,
    pub disclaimer_zh: &'static str,
    pub disclaimer_en: &'static str,
}

pub fn format_micro_usd(micro: u64) -> String {
    format!("${}.{:06}", micro / MICRO_PER_USD, micro % MICRO_PER_USD)
}

#[derive(Debug, Clone)]
pub struct QuotaLedger {
    prices: BTreeMap<String, ModelPrice>,
    events: Vec<UsageEvent>,
    max_events: usize,
    quota: Option<QuotaLimit>,
}

impl Default for QuotaLedger {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_EVENTS)
    }
}

impl QuotaLedger {
    pub fn new(max_events: usize) -> Self {
        Self {
            prices: BTreeMap::new(),
            events: Vec::new(),
            max_events: max_events.max(1),
            quota: None,
        }
    }

    pub fn set_price(&mut self, model: &str, price: ModelPrice) {
        self.prices.insert(model.to_string(), price);
    }

    pub fn set_quota(&mut self, quota: Option<QuotaLimit>) {
        self.quota = quota;
    }

    /// Cost of an event: cached = 0, unknown price = `None` (cannot judge).
    pub fn cost_of(&self, event: &UsageEvent) -> Option<u64> {
        if event.cached {
            return Some(0);
        }
        self.prices
            .get(&event.model)
            .map(|p| p.cost_micro_usd(event.input_tokens, event.output_tokens))
    }

    /// Record a call; returns its cost if known. Oldest events are dropped
    /// past `max_events` so a long-running service stays bounded.
    pub fn record(&mut self, event: UsageEvent) -> Option<u64> {
        let cost = self.cost_of(&event);
        self.events.push(event);
        if self.events.len() > self.max_events {
            let excess = self.events.len() - self.max_events;
            self.events.drain(..excess);
        }
        cost
    }

    fn window_events(&self, now_epoch: i64) -> (Vec<&UsageEvent>, Option<i64>, Option<i64>) {
        match &self.quota {
            None => (self.events.iter().collect(), None, None),
            Some(q) => {
                let (start, reset) = q.window_at(now_epoch);
                let ev = self.events.iter().filter(|e| e.at_epoch >= start).collect();
                (ev, Some(start), reset)
            }
        }
    }

    pub fn dashboard(&self, now_epoch: i64) -> Dashboard {
        let (events, window_start, resets_at) = self.window_events(now_epoch);
        let mut by_model: BTreeMap<String, ModelUsage> = BTreeMap::new();
        let mut cost_complete = true;
        for e in &events {
            let m = by_model
                .entry(e.model.clone())
                .or_insert_with(|| ModelUsage {
                    model: e.model.clone(),
                    calls: 0,
                    cached_calls: 0,
                    input_tokens: 0,
                    output_tokens: 0,
                    cost_micro_usd: 0,
                    cost_known: true,
                });
            m.calls += 1;
            if e.cached {
                m.cached_calls += 1;
            }
            m.input_tokens += e.input_tokens;
            m.output_tokens += e.output_tokens;
            match self.cost_of(e) {
                Some(c) => m.cost_micro_usd = m.cost_micro_usd.saturating_add(c),
                None => {
                    m.cost_known = false;
                    cost_complete = false;
                }
            }
        }
        let models: Vec<ModelUsage> = by_model.into_values().collect();
        let total_calls = models.iter().map(|m| m.calls).sum();
        let total_tokens = models
            .iter()
            .map(|m| m.input_tokens + m.output_tokens)
            .sum();
        let total_cost: u64 = models.iter().map(|m| m.cost_micro_usd).sum();
        let cache_saved_calls = models.iter().map(|m| m.cached_calls).sum();

        let quota = self.quota_status(
            total_cost,
            total_tokens,
            cost_complete,
            window_start,
            resets_at,
        );
        Dashboard {
            generated_at_epoch: now_epoch,
            models,
            total_calls,
            total_tokens,
            total_cost_micro_usd: total_cost,
            total_cost_display: format_micro_usd(total_cost),
            cost_complete,
            cache_saved_calls,
            quota,
            disclaimer_zh: "AI 判斷結果需經專業人員最終判斷，不得作為行政處分之唯一依據。",
            disclaimer_en: "AI judgments require a professional's final judgement and must not be the sole basis for administrative action.",
        }
    }

    fn quota_status(
        &self,
        used_cost: u64,
        used_tokens: u64,
        cost_complete: bool,
        window_start: Option<i64>,
        resets_at: Option<i64>,
    ) -> QuotaStatus {
        let pct = |used: u64, limit: Option<u64>| -> Option<f64> {
            match limit {
                Some(l) if l > 0 => Some(used as f64 / l as f64 * 100.0),
                _ => None,
            }
        };
        let (limit_cost, limit_tokens) = match &self.quota {
            Some(q) => (q.limit_cost_micro_usd, q.limit_tokens),
            None => (None, None),
        };
        let exceeded = matches!(limit_cost, Some(l) if used_cost > l)
            || matches!(limit_tokens, Some(l) if used_tokens > l);
        let state = if limit_cost.is_none() && limit_tokens.is_none() {
            QuotaState::Unknown
        } else if exceeded {
            QuotaState::Exceeded
        } else if limit_cost.is_some() && !cost_complete {
            // Real spend could already be over; do not claim Within.
            QuotaState::Unknown
        } else {
            let ratios = [pct(used_cost, limit_cost), pct(used_tokens, limit_tokens)];
            if ratios.iter().flatten().any(|p| *p >= WARNING_RATIO * 100.0) {
                QuotaState::Warning
            } else {
                QuotaState::Within
            }
        };
        QuotaStatus {
            state,
            state_zh: state.label_zh(),
            state_en: state.label_en(),
            used_cost_pct: pct(used_cost, limit_cost),
            used_tokens_pct: pct(used_tokens, limit_tokens),
            remaining_cost_micro_usd: limit_cost.map(|l| l.saturating_sub(used_cost)),
            remaining_tokens: limit_tokens.map(|l| l.saturating_sub(used_tokens)),
            window_start_epoch: window_start,
            resets_at_epoch: resets_at,
        }
    }

    /// Pre-call gate. `Unknown` when there is nothing to judge against.
    pub fn check_before_call(
        &self,
        model: &str,
        est_input_tokens: u64,
        est_output_tokens: u64,
        now_epoch: i64,
    ) -> CallDecision {
        let Some(q) = &self.quota else {
            return CallDecision::Unknown;
        };
        if q.limit_cost_micro_usd.is_none() && q.limit_tokens.is_none() {
            return CallDecision::Unknown;
        }
        let dash = self.dashboard(now_epoch);
        if let Some(limit) = q.limit_tokens {
            let projected = dash.total_tokens + est_input_tokens + est_output_tokens;
            if projected > limit {
                return CallDecision::Deny;
            }
            if limit > 0 && projected as f64 >= limit as f64 * WARNING_RATIO {
                return CallDecision::Warn;
            }
        }
        if let Some(limit) = q.limit_cost_micro_usd {
            let Some(price) = self.prices.get(model) else {
                return CallDecision::Unknown;
            };
            if !dash.cost_complete {
                return CallDecision::Unknown;
            }
            let projected = dash.total_cost_micro_usd
                + price.cost_micro_usd(est_input_tokens, est_output_tokens);
            if projected > limit {
                return CallDecision::Deny;
            }
            if limit > 0 && projected as f64 >= limit as f64 * WARNING_RATIO {
                return CallDecision::Warn;
            }
        }
        CallDecision::Allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ledger_with_quota() -> QuotaLedger {
        let mut l = QuotaLedger::default();
        // $0.15 / $0.60 per 1k tokens.
        l.set_price("cloud-a", ModelPrice::from_usd_per_1k(0.15, 0.60).unwrap());
        l.set_price("qwen3.5:0.8b", ModelPrice::local_free());
        l.set_quota(Some(QuotaLimit {
            limit_cost_micro_usd: Some(1_000_000), // $1
            limit_tokens: Some(100_000),
            window_start_epoch: 0,
            window_secs: 86_400,
        }));
        l
    }

    #[test]
    fn cost_math_and_format() {
        let p = ModelPrice::from_usd_per_1k(0.15, 0.60).unwrap();
        assert_eq!(p.cost_micro_usd(1000, 1000), 750_000);
        assert_eq!(p.cost_micro_usd(1, 0), 150); // ceil to micro
        assert_eq!(format_micro_usd(750_000), "$0.750000");
        assert!(ModelPrice::from_usd_per_1k(-1.0, 0.0).is_none());
        assert!(ModelPrice::from_usd_per_1k(f64::NAN, 0.0).is_none());
    }

    #[test]
    fn dashboard_totals_cache_and_local_free() {
        let mut l = ledger_with_quota();
        l.record(UsageEvent::new("cloud-a", 1000, 1000, 100));
        l.record(UsageEvent::cached("cloud-a", 1000, 1000, 200));
        l.record(UsageEvent::new("qwen3.5:0.8b", 500, 500, 300));
        let d = l.dashboard(400);
        assert_eq!(d.total_calls, 3);
        assert_eq!(d.cache_saved_calls, 1);
        assert_eq!(d.total_cost_micro_usd, 750_000);
        assert!(d.cost_complete);
        assert_eq!(d.quota.state, QuotaState::Within); // 75% cost, 4% tokens
        assert_eq!(d.quota.remaining_cost_micro_usd, Some(250_000));
        assert_eq!(d.quota.resets_at_epoch, Some(86_400));
    }

    #[test]
    fn unknown_price_is_cannot_judge_not_free() {
        let mut l = ledger_with_quota();
        assert_eq!(l.record(UsageEvent::new("mystery", 10, 10, 100)), None);
        let d = l.dashboard(200);
        assert!(!d.cost_complete);
        assert_eq!(d.quota.state, QuotaState::Unknown);
        assert_eq!(
            l.check_before_call("mystery", 1, 1, 200),
            CallDecision::Unknown
        );
    }

    #[test]
    fn no_quota_is_unknown_and_gate_unknown() {
        let mut l = QuotaLedger::default();
        l.set_price("qwen3.5:0.8b", ModelPrice::local_free());
        l.record(UsageEvent::new("qwen3.5:0.8b", 10, 10, 0));
        assert_eq!(l.dashboard(0).quota.state, QuotaState::Unknown);
        assert_eq!(
            l.check_before_call("qwen3.5:0.8b", 1, 1, 0),
            CallDecision::Unknown
        );
    }

    #[test]
    fn warning_exceeded_and_pre_call_deny() {
        let mut l = ledger_with_quota();
        l.record(UsageEvent::new("cloud-a", 1000, 1000, 0)); // $0.75
        assert_eq!(
            l.check_before_call("cloud-a", 1000, 1000, 10),
            CallDecision::Deny
        );
        l.record(UsageEvent::new("cloud-a", 1000, 0, 20)); // +$0.15 = 90%
        assert_eq!(l.dashboard(30).quota.state, QuotaState::Warning);
        l.record(UsageEvent::new("cloud-a", 1000, 1000, 40)); // over $1
        assert_eq!(l.dashboard(50).quota.state, QuotaState::Exceeded);
    }

    #[test]
    fn window_rolls_and_old_events_excluded() {
        let mut l = ledger_with_quota();
        l.record(UsageEvent::new("cloud-a", 1000, 1000, 100));
        let d = l.dashboard(86_400 + 10); // next window
        assert_eq!(d.total_calls, 0);
        assert_eq!(d.quota.window_start_epoch, Some(86_400));
        assert_eq!(d.quota.resets_at_epoch, Some(172_800));
    }

    #[test]
    fn events_are_bounded() {
        let mut l = QuotaLedger::new(3);
        for i in 0..10 {
            l.record(UsageEvent::new("m", 1, 1, i));
        }
        assert_eq!(l.dashboard(100).total_calls, 3);
    }
}
