//! Local-first AI decision router / 本機優先 AI 判斷路由。
//!
//! Deterministic Rust rules decide *where* a judgement may come from;
//! a local model (e.g. Ollama `qwen3.5:0.8b` / `qwen3.5:2b`) is tried
//! first, cloud escalation is allowed only for non-sensitive inputs
//! whose local confidence is below threshold, and high-risk or
//! irreversible actions always require human confirmation.
//!
//! This crate performs no network I/O and holds no API keys.
//! Providers are injected through [`LocalAssessor`] / [`CloudAssessor`]
//! traits implemented by the consuming service. Missing or invalid
//! evidence yields `cannot_judge` — never a fabricated answer, and
//! `cannot_judge` never means "safe".
//!
//! 決策原則：Rust 規則先行、本機 qwen 優先、信心不足且非敏感資料
//! 才升級雲端、高風險／不可逆動作一律人工確認；證據不足或無效
//! 一律 `cannot_judge`（無法判讀），不假造、且不代表安全。

use serde::{Deserialize, Serialize};

/// Set mimalloc as the global allocator in a consumer binary.
/// 供使用端 binary 啟用 mimalloc 全域配置器（需 `mimalloc` feature）。
#[cfg(feature = "mimalloc")]
#[macro_export]
macro_rules! define_global_allocator {
    () => {
        #[global_allocator]
        static GLOBAL: $crate::MiMalloc = $crate::MiMalloc;
    };
}

#[cfg(feature = "mimalloc")]
pub use mimalloc::MiMalloc;

/// Local models allowed by default, matching the Omarchy Ollama setup.
/// 預設本機模型白名單（與 Omarchy Ollama 現況一致）。
pub const DEFAULT_LOCAL_MODELS: [&str; 2] = ["qwen3.5:0.8b", "qwen3.5:2b"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lang {
    ZhTw,
    En,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
    /// Risk could not be determined; treated as cannot_judge.
    /// 風險不明：視為無法判讀。
    Unknown,
}

impl RiskLevel {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Low, Lang::ZhTw) => "低風險",
            (Self::Low, Lang::En) => "Low risk",
            (Self::Medium, Lang::ZhTw) => "中風險",
            (Self::Medium, Lang::En) => "Medium risk",
            (Self::High, Lang::ZhTw) => "高風險",
            (Self::High, Lang::En) => "High risk",
            (Self::Critical, Lang::ZhTw) => "重大風險",
            (Self::Critical, Lang::En) => "Critical risk",
            (Self::Unknown, Lang::ZhTw) => "風險不明（無法判讀）",
            (Self::Unknown, Lang::En) => "Unknown risk (cannot judge)",
        }
    }
}

/// Data sensitivity gate for cloud escalation.
/// 資料敏感度：機密／個資永不升級雲端。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sensitivity {
    Public,
    Internal,
    Confidential,
    PersonalData,
}

impl Sensitivity {
    pub fn cloud_allowed(self) -> bool {
        matches!(self, Self::Public | Self::Internal)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    /// Information only / 僅提供資訊
    Informational,
    /// A recommendation a human may follow / 建議
    Recommendation,
    /// Operational action, reversible / 可逆操作
    Operational,
    /// Irreversible or safety-critical / 不可逆或安全關鍵
    IrreversibleOrSafetyCritical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    /// Deterministic rules suffice; no AI needed. / 規則即可，不需 AI
    RulesOnly,
    /// Accept the local model judgement. / 採納本機模型判斷
    AcceptLocal,
    /// Escalate to a cloud model. / 升級雲端模型
    EscalateCloud,
    /// Accept the cloud judgement (human gate may still apply).
    /// 採納雲端判斷（仍可能需人工確認）
    AcceptCloud,
    /// A human must confirm before acting. / 須人工確認
    HumanConfirmationRequired,
    /// Cannot judge; never fabricate, never imply safe.
    /// 無法判讀：不假造、不代表安全
    CannotJudge,
}

impl Route {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::RulesOnly, Lang::ZhTw) => "規則判斷即可",
            (Self::RulesOnly, Lang::En) => "Deterministic rules only",
            (Self::AcceptLocal, Lang::ZhTw) => "採納本機判斷",
            (Self::AcceptLocal, Lang::En) => "Accept local judgement",
            (Self::EscalateCloud, Lang::ZhTw) => "升級雲端複核",
            (Self::EscalateCloud, Lang::En) => "Escalate to cloud review",
            (Self::AcceptCloud, Lang::ZhTw) => "採納雲端判斷",
            (Self::AcceptCloud, Lang::En) => "Accept cloud judgement",
            (Self::HumanConfirmationRequired, Lang::ZhTw) => "須人工確認",
            (Self::HumanConfirmationRequired, Lang::En) => "Human confirmation required",
            (Self::CannotJudge, Lang::ZhTw) => "無法判讀",
            (Self::CannotJudge, Lang::En) => "Cannot judge",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReasonCode {
    EvidenceMissing,
    InvalidConfidence,
    UnknownRisk,
    LocalConfidenceSufficient,
    LocalConfidenceLow,
    LocalProviderFailed,
    CloudProviderFailed,
    SensitiveDataBlocksCloud,
    HighRiskRequiresHuman,
    IrreversibleRequiresHuman,
    ModelNotWhitelisted,
    RulesSufficient,
    CloudConfidenceSufficient,
    CloudConfidenceLow,
}

impl ReasonCode {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::EvidenceMissing, Lang::ZhTw) => "證據不足",
            (Self::EvidenceMissing, Lang::En) => "Insufficient evidence",
            (Self::InvalidConfidence, Lang::ZhTw) => "信心值無效",
            (Self::InvalidConfidence, Lang::En) => "Invalid confidence value",
            (Self::UnknownRisk, Lang::ZhTw) => "風險不明",
            (Self::UnknownRisk, Lang::En) => "Unknown risk",
            (Self::LocalConfidenceSufficient, Lang::ZhTw) => "本機信心達門檻",
            (Self::LocalConfidenceSufficient, Lang::En) => "Local confidence meets threshold",
            (Self::LocalConfidenceLow, Lang::ZhTw) => "本機信心低於門檻",
            (Self::LocalConfidenceLow, Lang::En) => "Local confidence below threshold",
            (Self::LocalProviderFailed, Lang::ZhTw) => "本機模型失敗",
            (Self::LocalProviderFailed, Lang::En) => "Local provider failed",
            (Self::CloudProviderFailed, Lang::ZhTw) => "雲端模型失敗",
            (Self::CloudProviderFailed, Lang::En) => "Cloud provider failed",
            (Self::SensitiveDataBlocksCloud, Lang::ZhTw) => "敏感資料禁止上雲",
            (Self::SensitiveDataBlocksCloud, Lang::En) => "Sensitive data must not go to cloud",
            (Self::HighRiskRequiresHuman, Lang::ZhTw) => "高風險須人工確認",
            (Self::HighRiskRequiresHuman, Lang::En) => "High risk requires human confirmation",
            (Self::IrreversibleRequiresHuman, Lang::ZhTw) => "不可逆動作須人工確認",
            (Self::IrreversibleRequiresHuman, Lang::En) => {
                "Irreversible action requires human confirmation"
            }
            (Self::ModelNotWhitelisted, Lang::ZhTw) => "模型不在白名單",
            (Self::ModelNotWhitelisted, Lang::En) => "Model not on whitelist",
            (Self::RulesSufficient, Lang::ZhTw) => "確定性規則已足夠",
            (Self::RulesSufficient, Lang::En) => "Deterministic rules are sufficient",
            (Self::CloudConfidenceSufficient, Lang::ZhTw) => "雲端信心達門檻",
            (Self::CloudConfidenceSufficient, Lang::En) => "Cloud confidence meets threshold",
            (Self::CloudConfidenceLow, Lang::ZhTw) => "雲端信心仍低於門檻",
            (Self::CloudConfidenceLow, Lang::En) => "Cloud confidence still below threshold",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouterConfig {
    /// Accept a local judgement at or above this confidence (0.0–1.0).
    /// 本機信心接受門檻
    pub local_accept_threshold: f32,
    /// Accept a cloud judgement at or above this confidence.
    /// 雲端信心接受門檻
    pub cloud_accept_threshold: f32,
    /// Minimum independent evidence items required to judge at all.
    /// 最低證據件數
    pub min_evidence: usize,
    /// Allowed local model names. / 本機模型白名單
    pub local_model_whitelist: Vec<String>,
    /// Master switch for cloud escalation. / 雲端升級總開關
    pub cloud_escalation_enabled: bool,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            local_accept_threshold: 0.80,
            cloud_accept_threshold: 0.80,
            min_evidence: 1,
            local_model_whitelist: DEFAULT_LOCAL_MODELS.iter().map(|s| s.to_string()).collect(),
            cloud_escalation_enabled: true,
        }
    }
}

impl RouterConfig {
    pub fn validate(&self) -> Result<(), String> {
        for (name, v) in [
            ("local_accept_threshold", self.local_accept_threshold),
            ("cloud_accept_threshold", self.cloud_accept_threshold),
        ] {
            if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                return Err(format!("{name} must be finite within 0.0..=1.0"));
            }
        }
        if self.local_model_whitelist.is_empty() {
            return Err("local_model_whitelist must not be empty".into());
        }
        Ok(())
    }
}

/// One judgement request. Contains no secrets; `summary` is caller-owned
/// text that providers may read, so callers must not put keys or
/// personal data in it when sensitivity is Public/Internal.
/// 判斷請求：不得放入金鑰；公開／內部等級亦不得放入個資。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgementRequest {
    pub summary: String,
    pub risk: RiskLevel,
    pub sensitivity: Sensitivity,
    pub action: ActionKind,
    /// Independent evidence items backing this request. / 證據件數
    pub evidence_count: usize,
    /// Deterministic rules already settle this (low risk only).
    /// 確定性規則已可定案（僅低風險採信）
    pub rules_settled: bool,
}

/// A model judgement returned by a provider. / 模型判斷結果
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelAssessment {
    pub model: String,
    /// 0.0–1.0; NaN / out-of-range is rejected as cannot_judge.
    pub confidence: f32,
    pub recommendation_zh: String,
    pub recommendation_en: String,
}

/// Final decision recommendation. Advisory only: executing any action
/// remains the caller's responsibility, gated by
/// `human_confirmation_required`.
/// 最終決策建議：僅供參考，執行仍由呼叫端負責並受人工確認閘門管制。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Decision {
    pub route: Route,
    pub cannot_judge: bool,
    pub human_confirmation_required: bool,
    pub escalate_to_cloud: bool,
    pub risk: RiskLevel,
    pub confidence: Option<f32>,
    pub model: Option<String>,
    pub recommendation_zh: String,
    pub recommendation_en: String,
    pub reasons: Vec<ReasonCode>,
}

impl Decision {
    pub fn recommendation(&self, lang: Lang) -> &str {
        match lang {
            Lang::ZhTw => &self.recommendation_zh,
            Lang::En => &self.recommendation_en,
        }
    }
}

fn valid_confidence(c: f32) -> bool {
    c.is_finite() && (0.0..=1.0).contains(&c)
}

fn human_gate(req: &JudgementRequest, reasons: &mut Vec<ReasonCode>) -> bool {
    let mut required = false;
    if matches!(req.risk, RiskLevel::High | RiskLevel::Critical) {
        reasons.push(ReasonCode::HighRiskRequiresHuman);
        required = true;
    }
    if req.action == ActionKind::IrreversibleOrSafetyCritical {
        reasons.push(ReasonCode::IrreversibleRequiresHuman);
        required = true;
    }
    required
}

fn cannot_judge(req: &JudgementRequest, mut reasons: Vec<ReasonCode>) -> Decision {
    let _ = human_gate(req, &mut reasons);
    Decision {
        route: Route::CannotJudge,
        cannot_judge: true,
        human_confirmation_required: true,
        escalate_to_cloud: false,
        risk: req.risk,
        confidence: None,
        model: None,
        recommendation_zh: "無法判讀：證據或模型結果不足，不假造結論，且不代表安全；請補齊證據後由人工判斷。".into(),
        recommendation_en: "Cannot judge: evidence or model output is insufficient; no conclusion is fabricated and this does not mean safe. Gather evidence and have a human decide.".into(),
        reasons,
    }
}

/// Pre-checks that apply before any model is consulted.
/// 呼叫任何模型前的前置檢查；回傳 Some 表示直接定案。
fn precheck(req: &JudgementRequest, cfg: &RouterConfig) -> Option<Decision> {
    if req.risk == RiskLevel::Unknown {
        return Some(cannot_judge(req, vec![ReasonCode::UnknownRisk]));
    }
    if req.evidence_count < cfg.min_evidence {
        return Some(cannot_judge(req, vec![ReasonCode::EvidenceMissing]));
    }
    if req.rules_settled && req.risk == RiskLevel::Low {
        return Some(Decision {
            route: Route::RulesOnly,
            cannot_judge: false,
            human_confirmation_required: false,
            escalate_to_cloud: false,
            risk: req.risk,
            confidence: None,
            model: None,
            recommendation_zh: "確定性規則已可定案，不需 AI 判斷。".into(),
            recommendation_en: "Deterministic rules settle this; no AI judgement needed.".into(),
            reasons: vec![ReasonCode::RulesSufficient],
        });
    }
    None
}

/// Evaluate a local model assessment (or its absence/failure).
/// 評估本機模型結果；信心不足且可上雲時建議升級雲端。
pub fn evaluate_local(
    req: &JudgementRequest,
    cfg: &RouterConfig,
    local: Option<&ModelAssessment>,
) -> Decision {
    if let Some(d) = precheck(req, cfg) {
        return d;
    }
    let cloud_ok = cfg.cloud_escalation_enabled && req.sensitivity.cloud_allowed();
    let escalate_or_human = |mut reasons: Vec<ReasonCode>| -> Decision {
        if cloud_ok {
            let human = human_gate(req, &mut reasons);
            Decision {
                route: Route::EscalateCloud,
                cannot_judge: false,
                human_confirmation_required: human,
                escalate_to_cloud: true,
                risk: req.risk,
                confidence: local.map(|a| a.confidence).filter(|c| valid_confidence(*c)),
                model: local.map(|a| a.model.clone()),
                recommendation_zh: "本機信心不足，升級雲端複核後再決策。".into(),
                recommendation_en:
                    "Local confidence is insufficient; escalate to cloud review before deciding."
                        .into(),
                reasons,
            }
        } else {
            if !req.sensitivity.cloud_allowed() {
                reasons.push(ReasonCode::SensitiveDataBlocksCloud);
            }
            let _ = human_gate(req, &mut reasons);
            Decision {
                route: Route::HumanConfirmationRequired,
                cannot_judge: false,
                human_confirmation_required: true,
                escalate_to_cloud: false,
                risk: req.risk,
                confidence: local.map(|a| a.confidence).filter(|c| valid_confidence(*c)),
                model: local.map(|a| a.model.clone()),
                recommendation_zh: "本機信心不足且不得（或未啟用）上雲，請人工確認。".into(),
                recommendation_en:
                    "Local confidence is insufficient and cloud is not allowed/enabled; a human must confirm."
                        .into(),
                reasons,
            }
        }
    };

    let Some(a) = local else {
        return escalate_or_human(vec![ReasonCode::LocalProviderFailed]);
    };
    if !cfg.local_model_whitelist.iter().any(|m| m == &a.model) {
        return cannot_judge(req, vec![ReasonCode::ModelNotWhitelisted]);
    }
    if !valid_confidence(a.confidence)
        || a.recommendation_zh.trim().is_empty()
        || a.recommendation_en.trim().is_empty()
    {
        return cannot_judge(req, vec![ReasonCode::InvalidConfidence]);
    }
    if a.confidence >= cfg.local_accept_threshold {
        let mut reasons = vec![ReasonCode::LocalConfidenceSufficient];
        let human = human_gate(req, &mut reasons);
        return Decision {
            route: if human {
                Route::HumanConfirmationRequired
            } else {
                Route::AcceptLocal
            },
            cannot_judge: false,
            human_confirmation_required: human,
            escalate_to_cloud: false,
            risk: req.risk,
            confidence: Some(a.confidence),
            model: Some(a.model.clone()),
            recommendation_zh: a.recommendation_zh.clone(),
            recommendation_en: a.recommendation_en.clone(),
            reasons,
        };
    }
    escalate_or_human(vec![ReasonCode::LocalConfidenceLow])
}

/// Evaluate a cloud assessment after escalation. Cloud failure or low
/// confidence is cannot_judge / human — never a fabricated fallback.
/// 評估雲端結果；失敗或信心不足不假造備援結論。
pub fn evaluate_cloud(
    req: &JudgementRequest,
    cfg: &RouterConfig,
    cloud: Option<&ModelAssessment>,
) -> Decision {
    if let Some(d) = precheck(req, cfg) {
        return d;
    }
    if !req.sensitivity.cloud_allowed() {
        return cannot_judge(req, vec![ReasonCode::SensitiveDataBlocksCloud]);
    }
    let Some(a) = cloud else {
        return cannot_judge(req, vec![ReasonCode::CloudProviderFailed]);
    };
    if !valid_confidence(a.confidence)
        || a.recommendation_zh.trim().is_empty()
        || a.recommendation_en.trim().is_empty()
    {
        return cannot_judge(req, vec![ReasonCode::InvalidConfidence]);
    }
    if a.confidence < cfg.cloud_accept_threshold {
        let mut d = cannot_judge(req, vec![ReasonCode::CloudConfidenceLow]);
        d.confidence = Some(a.confidence);
        d.model = Some(a.model.clone());
        return d;
    }
    let mut reasons = vec![ReasonCode::CloudConfidenceSufficient];
    let human = human_gate(req, &mut reasons);
    Decision {
        route: if human {
            Route::HumanConfirmationRequired
        } else {
            Route::AcceptCloud
        },
        cannot_judge: false,
        human_confirmation_required: human,
        escalate_to_cloud: false,
        risk: req.risk,
        confidence: Some(a.confidence),
        model: Some(a.model.clone()),
        recommendation_zh: a.recommendation_zh.clone(),
        recommendation_en: a.recommendation_en.clone(),
        reasons,
    }
}

/// Injected local provider (e.g. Ollama qwen). Implementations own any
/// transport and must not embed keys. / 本機 provider（呼叫端實作傳輸）
pub trait LocalAssessor {
    fn assess(&self, req: &JudgementRequest) -> Result<ModelAssessment, String>;
}

/// Injected cloud provider. Keys, if any, stay in the consumer's own
/// config (mode 600), never in this crate.
/// 雲端 provider：金鑰只留在使用端設定，不進本 crate。
pub trait CloudAssessor {
    fn assess(&self, req: &JudgementRequest) -> Result<ModelAssessment, String>;
}

/// Full local-first flow: rules → local qwen → (cloud only when the
/// decision says so) → human gate preserved throughout.
/// 完整流程：規則 → 本機 → 必要時雲端 → 人工閘門全程保留。
pub fn run_router(
    req: &JudgementRequest,
    cfg: &RouterConfig,
    local: &dyn LocalAssessor,
    cloud: Option<&dyn CloudAssessor>,
) -> Decision {
    if let Err(e) = cfg.validate() {
        let mut d = cannot_judge(req, vec![ReasonCode::InvalidConfidence]);
        d.recommendation_zh = format!("無法判讀：路由設定無效（{e}）。");
        d.recommendation_en = format!("Cannot judge: invalid router config ({e}).");
        return d;
    }
    if let Some(d) = precheck(req, cfg) {
        return d;
    }
    let local_result = local.assess(req).ok();
    let decision = evaluate_local(req, cfg, local_result.as_ref());
    if decision.route != Route::EscalateCloud {
        return decision;
    }
    match cloud {
        Some(c) => {
            let cloud_result = c.assess(req).ok();
            let mut d = evaluate_cloud(req, cfg, cloud_result.as_ref());
            // Preserve why we escalated, for audit. / 保留升級原因供稽核
            let mut reasons = decision.reasons.clone();
            reasons.extend(d.reasons.iter().copied());
            d.reasons = reasons;
            d
        }
        None => {
            let mut d = decision;
            d.route = Route::HumanConfirmationRequired;
            d.escalate_to_cloud = false;
            d.human_confirmation_required = true;
            d.recommendation_zh = "本機信心不足且無雲端 provider，請人工確認。".into();
            d.recommendation_en =
                "Local confidence is insufficient and no cloud provider is configured; a human must confirm."
                    .into();
            d
        }
    }
}
