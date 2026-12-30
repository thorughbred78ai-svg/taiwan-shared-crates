//! AI guardrails (Batch 2) for the Taiwan public MIT Rust service suite.
//! AI 護欄（批次 2），供台灣公開 MIT Rust 服務系列共用。
//! Creator: HHHuang. License: MIT.
//!
//! Modules / 模組:
//! - [`redact`]: secret/PII detection and redaction; findings carry
//!   spans only, never raw values. 機密／個資偵測與遮蔽，finding
//!   只含區間不含原文。
//! - [`injection`]: prompt-injection signal detection (EN + zh-TW).
//!   Prompt injection 訊號偵測（中英雙語）。
//! - [`policy`]: deny-by-default tool permissions
//!   (allow/deny/human-confirmation). 工具權限，預設拒絕。
//! - [`eval`]: deterministic eval cases + runner with a built-in
//!   synthetic set. 確定性評測集與執行器，附合成案例。
//! - [`prompt`]: prompt semver + SHA-256 hash registry (immutable
//!   versions, hash-only storage). Prompt 版本管理，只存雜湊。
//!
//! Design rules / 設計原則:
//! - 無法判讀 != 安全 (cannot judge != safe): empty input, unknown
//!   risk, unregistered prompt versions, and empty eval sets are
//!   explicit cannot-judge outcomes, never faked passes. A clean
//!   scan (`NoSignal` / cloud gate allowed) means "no known signal
//!   matched", not a safety guarantee.
//! - 機密不升級雲端：confidential/personal data and detected
//!   secrets never escalate to cloud or external-send tools,
//!   regardless of caller-declared sensitivity.
//! - No keys, no personal data, no telemetry, no network I/O: this
//!   crate only inspects caller-provided text and proposals. Risk
//!   and sensitivity types are shared with `ai-router` (Batch 1).
//! - AI output still needs a professional's final judgement; these
//!   guardrails route and block, they do not decide the merits.

pub mod eval;
pub mod injection;
pub mod policy;
pub mod prompt;
pub mod redact;

pub use ai_router::{Lang, RiskLevel, Sensitivity};
pub use eval::{
    builtin_eval_cases, run_case, run_eval, EvalCase, EvalCategory, EvalOutcome, EvalReport,
    Expectation,
};
pub use injection::{
    detect_injection, InjectionFinding, InjectionReport, InjectionSeverity, InjectionVerdict,
};
pub use policy::{Permission, ToolAction, ToolDecision, ToolPolicy, ToolRequest, ToolRule};
pub use prompt::{PromptError, PromptRegistry, PromptVerify, PromptVersion, SemVer};
pub use redact::{
    cloud_gate, redact, scan_sensitive, CloudGate, Finding, RedactionReport, SensitiveKind,
};
