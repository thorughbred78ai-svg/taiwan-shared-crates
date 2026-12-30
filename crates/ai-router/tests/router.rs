use ai_router::*;
use std::cell::Cell;

fn req(risk: RiskLevel, sensitivity: Sensitivity) -> JudgementRequest {
    JudgementRequest {
        summary: "test".into(),
        risk,
        sensitivity,
        action: ActionKind::Recommendation,
        evidence_count: 2,
        rules_settled: false,
    }
}

fn assess(model: &str, confidence: f32) -> ModelAssessment {
    ModelAssessment {
        model: model.into(),
        confidence,
        recommendation_zh: "建議".into(),
        recommendation_en: "Recommendation".into(),
    }
}

#[test]
fn local_high_confidence_accepted() {
    let d = evaluate_local(
        &req(RiskLevel::Low, Sensitivity::Public),
        &RouterConfig::default(),
        Some(&assess("qwen3.5:0.8b", 0.9)),
    );
    assert_eq!(d.route, Route::AcceptLocal);
    assert!(!d.human_confirmation_required && !d.cannot_judge);
}

#[test]
fn local_low_confidence_escalates_cloud_when_public() {
    let d = evaluate_local(
        &req(RiskLevel::Medium, Sensitivity::Public),
        &RouterConfig::default(),
        Some(&assess("qwen3.5:2b", 0.5)),
    );
    assert_eq!(d.route, Route::EscalateCloud);
    assert!(d.escalate_to_cloud);
}

#[test]
fn sensitive_data_never_escalates() {
    for s in [Sensitivity::Confidential, Sensitivity::PersonalData] {
        let d = evaluate_local(
            &req(RiskLevel::Medium, s),
            &RouterConfig::default(),
            Some(&assess("qwen3.5:2b", 0.5)),
        );
        assert_eq!(d.route, Route::HumanConfirmationRequired);
        assert!(!d.escalate_to_cloud);
        assert!(d.reasons.contains(&ReasonCode::SensitiveDataBlocksCloud));
    }
}

#[test]
fn high_risk_always_human_even_if_confident() {
    let d = evaluate_local(
        &req(RiskLevel::Critical, Sensitivity::Public),
        &RouterConfig::default(),
        Some(&assess("qwen3.5:2b", 0.99)),
    );
    assert_eq!(d.route, Route::HumanConfirmationRequired);
    assert!(d.human_confirmation_required);
}

#[test]
fn irreversible_always_human() {
    let mut r = req(RiskLevel::Low, Sensitivity::Public);
    r.action = ActionKind::IrreversibleOrSafetyCritical;
    let d = evaluate_local(
        &r,
        &RouterConfig::default(),
        Some(&assess("qwen3.5:0.8b", 0.95)),
    );
    assert!(d.human_confirmation_required);
}

#[test]
fn missing_evidence_is_cannot_judge_not_safe() {
    let mut r = req(RiskLevel::Low, Sensitivity::Public);
    r.evidence_count = 0;
    let d = evaluate_local(
        &r,
        &RouterConfig::default(),
        Some(&assess("qwen3.5:0.8b", 0.99)),
    );
    assert_eq!(d.route, Route::CannotJudge);
    assert!(d.cannot_judge && d.recommendation_en.contains("does not mean safe"));
}

#[test]
fn unknown_risk_and_invalid_confidence_cannot_judge() {
    let cfg = RouterConfig::default();
    let d = evaluate_local(
        &req(RiskLevel::Unknown, Sensitivity::Public),
        &cfg,
        Some(&assess("qwen3.5:0.8b", 0.9)),
    );
    assert!(d.cannot_judge);
    for bad in [f32::NAN, f32::INFINITY, -0.1, 1.1] {
        let d = evaluate_local(
            &req(RiskLevel::Low, Sensitivity::Public),
            &cfg,
            Some(&assess("qwen3.5:0.8b", bad)),
        );
        assert!(d.cannot_judge, "confidence {bad}");
    }
}

#[test]
fn non_whitelisted_local_model_rejected() {
    let d = evaluate_local(
        &req(RiskLevel::Low, Sensitivity::Public),
        &RouterConfig::default(),
        Some(&assess("some-other-model", 0.99)),
    );
    assert!(d.cannot_judge);
    assert!(d.reasons.contains(&ReasonCode::ModelNotWhitelisted));
}

#[test]
fn rules_settled_low_risk_skips_ai_but_not_high_risk() {
    let cfg = RouterConfig::default();
    let mut r = req(RiskLevel::Low, Sensitivity::Public);
    r.rules_settled = true;
    assert_eq!(evaluate_local(&r, &cfg, None).route, Route::RulesOnly);
    r.risk = RiskLevel::High;
    assert_ne!(evaluate_local(&r, &cfg, None).route, Route::RulesOnly);
}

#[test]
fn cloud_failure_and_low_confidence_cannot_judge() {
    let cfg = RouterConfig::default();
    let r = req(RiskLevel::Medium, Sensitivity::Internal);
    assert!(evaluate_cloud(&r, &cfg, None).cannot_judge);
    assert!(evaluate_cloud(&r, &cfg, Some(&assess("cloud-x", 0.4))).cannot_judge);
    let d = evaluate_cloud(&r, &cfg, Some(&assess("cloud-x", 0.9)));
    assert_eq!(d.route, Route::AcceptCloud);
}

#[test]
fn cloud_result_for_sensitive_data_rejected() {
    let d = evaluate_cloud(
        &req(RiskLevel::Low, Sensitivity::PersonalData),
        &RouterConfig::default(),
        Some(&assess("cloud-x", 0.99)),
    );
    assert!(d.cannot_judge && !d.escalate_to_cloud);
}

struct MockLocal(Option<ModelAssessment>, Cell<usize>);
impl LocalAssessor for MockLocal {
    fn assess(&self, _r: &JudgementRequest) -> Result<ModelAssessment, String> {
        self.1.set(self.1.get() + 1);
        self.0.clone().ok_or_else(|| "down".into())
    }
}
struct MockCloud(Option<ModelAssessment>, Cell<usize>);
impl CloudAssessor for MockCloud {
    fn assess(&self, _r: &JudgementRequest) -> Result<ModelAssessment, String> {
        self.1.set(self.1.get() + 1);
        self.0.clone().ok_or_else(|| "down".into())
    }
}

#[test]
fn run_router_local_first_cloud_not_called_when_confident() {
    let local = MockLocal(Some(assess("qwen3.5:0.8b", 0.92)), Cell::new(0));
    let cloud = MockCloud(Some(assess("cloud-x", 0.99)), Cell::new(0));
    let d = run_router(
        &req(RiskLevel::Low, Sensitivity::Public),
        &RouterConfig::default(),
        &local,
        Some(&cloud),
    );
    assert_eq!(d.route, Route::AcceptLocal);
    assert_eq!(cloud.1.get(), 0);
}

#[test]
fn run_router_escalates_once_and_preserves_human_gate() {
    let local = MockLocal(Some(assess("qwen3.5:2b", 0.5)), Cell::new(0));
    let cloud = MockCloud(Some(assess("cloud-x", 0.95)), Cell::new(0));
    let d = run_router(
        &req(RiskLevel::High, Sensitivity::Public),
        &RouterConfig::default(),
        &local,
        Some(&cloud),
    );
    assert_eq!(cloud.1.get(), 1);
    assert_eq!(d.route, Route::HumanConfirmationRequired);
    assert!(d.reasons.contains(&ReasonCode::LocalConfidenceLow));
    assert!(d.reasons.contains(&ReasonCode::HighRiskRequiresHuman));
}

#[test]
fn run_router_local_failure_escalates_public_human_for_sensitive() {
    let cfg = RouterConfig::default();
    let local = MockLocal(None, Cell::new(0));
    let cloud = MockCloud(Some(assess("cloud-x", 0.9)), Cell::new(0));
    let d = run_router(
        &req(RiskLevel::Low, Sensitivity::Public),
        &cfg,
        &local,
        Some(&cloud),
    );
    assert_eq!(d.route, Route::AcceptCloud);
    let d = run_router(
        &req(RiskLevel::Low, Sensitivity::Confidential),
        &cfg,
        &local,
        Some(&cloud),
    );
    assert_eq!(d.route, Route::HumanConfirmationRequired);
    assert_eq!(
        cloud.1.get(),
        1,
        "cloud must not be called for confidential"
    );
}

#[test]
fn run_router_without_cloud_provider_goes_human() {
    let local = MockLocal(Some(assess("qwen3.5:0.8b", 0.3)), Cell::new(0));
    let d = run_router(
        &req(RiskLevel::Low, Sensitivity::Public),
        &RouterConfig::default(),
        &local,
        None,
    );
    assert_eq!(d.route, Route::HumanConfirmationRequired);
    assert!(!d.escalate_to_cloud);
}

#[test]
fn invalid_config_cannot_judge() {
    let cfg = RouterConfig {
        local_accept_threshold: 2.0,
        ..RouterConfig::default()
    };
    assert!(cfg.validate().is_err());
    let local = MockLocal(Some(assess("qwen3.5:0.8b", 0.99)), Cell::new(0));
    let d = run_router(
        &req(RiskLevel::Low, Sensitivity::Public),
        &cfg,
        &local,
        None,
    );
    assert!(d.cannot_judge);
    assert_eq!(local.1.get(), 0);
}

#[test]
fn bilingual_labels_and_serde_roundtrip() {
    for route in [
        Route::RulesOnly,
        Route::AcceptLocal,
        Route::EscalateCloud,
        Route::AcceptCloud,
        Route::HumanConfirmationRequired,
        Route::CannotJudge,
    ] {
        assert!(!route.label(Lang::ZhTw).is_empty());
        assert!(!route.label(Lang::En).is_empty());
    }
    let d = evaluate_local(
        &req(RiskLevel::Low, Sensitivity::Public),
        &RouterConfig::default(),
        Some(&assess("qwen3.5:0.8b", 0.9)),
    );
    let json = serde_json::to_string(&d).unwrap();
    assert!(json.contains("\"accept_local\""));
    let back: Decision = serde_json::from_str(&json).unwrap();
    assert_eq!(back.route, Route::AcceptLocal);
    assert_eq!(back.recommendation(Lang::ZhTw), "建議");
}
