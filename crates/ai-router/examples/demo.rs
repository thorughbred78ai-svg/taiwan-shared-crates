//! Offline demo with mock providers (no network, no keys).
//! 離線示範：mock provider，無網路、無金鑰。
#[cfg(feature = "mimalloc")]
ai_router::define_global_allocator!();

use ai_router::*;

struct Local;
impl LocalAssessor for Local {
    fn assess(&self, _r: &JudgementRequest) -> Result<ModelAssessment, String> {
        Ok(ModelAssessment {
            model: "qwen3.5:0.8b".into(),
            confidence: 0.55,
            recommendation_zh: "本機初步建議".into(),
            recommendation_en: "Local preliminary recommendation".into(),
        })
    }
}
struct Cloud;
impl CloudAssessor for Cloud {
    fn assess(&self, _r: &JudgementRequest) -> Result<ModelAssessment, String> {
        Ok(ModelAssessment {
            model: "cloud-review".into(),
            confidence: 0.91,
            recommendation_zh: "雲端複核建議".into(),
            recommendation_en: "Cloud-reviewed recommendation".into(),
        })
    }
}

fn main() {
    let req = JudgementRequest {
        summary: "demo".into(),
        risk: RiskLevel::Medium,
        sensitivity: Sensitivity::Public,
        action: ActionKind::Recommendation,
        evidence_count: 3,
        rules_settled: false,
    };
    let d = run_router(&req, &RouterConfig::default(), &Local, Some(&Cloud));
    println!(
        "route={} / {}",
        d.route.label(Lang::En),
        d.route.label(Lang::ZhTw)
    );
    println!("en: {}", d.recommendation(Lang::En));
    println!("zh: {}", d.recommendation(Lang::ZhTw));
    println!(
        "human_confirmation_required={}",
        d.human_confirmation_required
    );
}
