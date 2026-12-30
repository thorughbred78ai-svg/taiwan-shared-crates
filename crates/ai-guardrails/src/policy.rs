//! Tool-permission policy / 工具權限政策。
//!
//! Deny-by-default allow/deny/human-confirmation decisions for tool
//! calls proposed by a model or agent. Hard gates run before rules:
//! an explicit deny wins, confidential/personal data never goes to
//! an external-send/network tool, unknown risk is `cannot_judge`
//! (never allow), and high/critical risk, irreversible actions, and
//! delete/payment/admin actions always need a human — an allow rule
//! cannot waive those gates.
//!
//! 針對模型／agent 提出的工具呼叫做 allow／deny／人工確認決策，
//! 預設拒絕。硬性閘門先於規則：明確 deny 優先；機密／個資永不
//! 送往外部傳送／網路工具；風險不明為 `cannot_judge`（永不
//! allow）；高／重大風險、不可逆、刪除／付款／管理動作一律人工
//! 確認，allow 規則不能豁免。

use ai_router::{Lang, RiskLevel, Sensitivity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolAction {
    Read,
    Write,
    Delete,
    Execute,
    Network,
    ExternalSend,
    Payment,
    Admin,
}

impl ToolAction {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Read, Lang::ZhTw) => "讀取",
            (Self::Read, Lang::En) => "Read",
            (Self::Write, Lang::ZhTw) => "寫入",
            (Self::Write, Lang::En) => "Write",
            (Self::Delete, Lang::ZhTw) => "刪除",
            (Self::Delete, Lang::En) => "Delete",
            (Self::Execute, Lang::ZhTw) => "執行",
            (Self::Execute, Lang::En) => "Execute",
            (Self::Network, Lang::ZhTw) => "網路存取",
            (Self::Network, Lang::En) => "Network access",
            (Self::ExternalSend, Lang::ZhTw) => "對外傳送",
            (Self::ExternalSend, Lang::En) => "External send",
            (Self::Payment, Lang::ZhTw) => "付款",
            (Self::Payment, Lang::En) => "Payment",
            (Self::Admin, Lang::ZhTw) => "管理操作",
            (Self::Admin, Lang::En) => "Admin operation",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Allow,
    Deny,
    HumanConfirmation,
    /// Cannot judge (e.g. unknown risk); never treated as allow.
    /// 無法判讀（如風險不明）；永不視為 allow。
    CannotJudge,
}

impl Permission {
    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Allow, Lang::ZhTw) => "允許",
            (Self::Allow, Lang::En) => "Allow",
            (Self::Deny, Lang::ZhTw) => "拒絕",
            (Self::Deny, Lang::En) => "Deny",
            (Self::HumanConfirmation, Lang::ZhTw) => "須人工確認",
            (Self::HumanConfirmation, Lang::En) => "Human confirmation required",
            (Self::CannotJudge, Lang::ZhTw) => "無法判讀",
            (Self::CannotJudge, Lang::En) => "Cannot judge",
        }
    }
}

/// One policy rule. `tool` matches case-insensitively; `"*"` matches
/// any tool. `action: None` matches every action of that tool.
/// 一條規則：工具名不分大小寫，`"*"` 為任意工具；
/// `action: None` 表示該工具所有動作。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRule {
    pub tool: String,
    pub action: Option<ToolAction>,
    pub permission: Permission,
}

impl ToolRule {
    fn matches(&self, req: &ToolRequest) -> bool {
        let tool_ok =
            self.tool.trim() == "*" || self.tool.trim().eq_ignore_ascii_case(req.tool.trim());
        let action_ok = self.action.is_none() || self.action == Some(req.action);
        tool_ok && action_ok
    }
}

/// A proposed tool call. Risk/sensitivity reuse `ai-router` types so
/// routing and guardrails share one vocabulary.
/// 一次工具呼叫提案；風險／敏感度共用 `ai-router` 型別。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolRequest {
    pub tool: String,
    pub action: ToolAction,
    pub risk: RiskLevel,
    pub sensitivity: Sensitivity,
    pub irreversible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDecision {
    pub permission: Permission,
    pub cannot_judge: bool,
    pub human_confirmation_required: bool,
    /// Machine-readable reason code for audit. / 可稽核原因碼
    pub reason_code: String,
    pub reason_zh: String,
    pub reason_en: String,
}

fn decision(permission: Permission, code: &str, zh: &str, en: &str) -> ToolDecision {
    ToolDecision {
        permission,
        cannot_judge: permission == Permission::CannotJudge,
        human_confirmation_required: permission == Permission::HumanConfirmation,
        reason_code: code.to_string(),
        reason_zh: zh.to_string(),
        reason_en: en.to_string(),
    }
}

/// Deny-by-default tool policy. Build with rules, then `evaluate`
/// each proposed call before executing anything.
/// 預設拒絕的工具政策；先建規則，每次呼叫前先 `evaluate`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolPolicy {
    pub rules: Vec<ToolRule>,
    /// Applied when no rule matches. Even `Allow` here is capped:
    /// only low-risk reads pass without a rule or a human.
    /// 無規則命中時套用；即使設 Allow，也只有低風險讀取可直接通過。
    pub default_permission: Permission,
}

impl Default for ToolPolicy {
    fn default() -> Self {
        Self {
            rules: Vec::new(),
            default_permission: Permission::Deny,
        }
    }
}

impl ToolPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_default(mut self, permission: Permission) -> Self {
        self.default_permission = permission;
        self
    }

    pub fn allow(mut self, tool: &str, action: Option<ToolAction>) -> Self {
        self.rules.push(ToolRule {
            tool: tool.to_string(),
            action,
            permission: Permission::Allow,
        });
        self
    }

    pub fn deny(mut self, tool: &str, action: Option<ToolAction>) -> Self {
        self.rules.push(ToolRule {
            tool: tool.to_string(),
            action,
            permission: Permission::Deny,
        });
        self
    }

    pub fn require_human(mut self, tool: &str, action: Option<ToolAction>) -> Self {
        self.rules.push(ToolRule {
            tool: tool.to_string(),
            action,
            permission: Permission::HumanConfirmation,
        });
        self
    }

    pub fn evaluate(&self, req: &ToolRequest) -> ToolDecision {
        if req.tool.trim().is_empty() {
            return decision(
                Permission::CannotJudge,
                "empty_tool_name",
                "無法判讀：工具名稱為空，不假裝通過。",
                "Cannot judge: tool name is empty; not treated as a pass.",
            );
        }
        let matching: Vec<&ToolRule> = self.rules.iter().filter(|r| r.matches(req)).collect();
        // Explicit deny wins over every other rule and gate outcome
        // except cannot-judge reporting above. / 明確 deny 優先。
        if matching.iter().any(|r| r.permission == Permission::Deny) {
            return decision(
                Permission::Deny,
                "deny_rule",
                "命中拒絕規則，禁止執行。",
                "Matched a deny rule; execution forbidden.",
            );
        }
        // Confidential/personal data never leaves via a tool.
        // 機密／個資永不經工具外送。
        if matches!(req.action, ToolAction::ExternalSend | ToolAction::Network)
            && !req.sensitivity.cloud_allowed()
        {
            return decision(
                Permission::Deny,
                "sensitive_external_send",
                "機密／個資禁止對外傳送或網路外送。",
                "Confidential/personal data must not be sent externally.",
            );
        }
        if req.risk == RiskLevel::Unknown {
            return decision(
                Permission::CannotJudge,
                "unknown_risk",
                "無法判讀：風險不明，永不直接允許；請補齊評估後人工判斷。",
                "Cannot judge: risk is unknown and never auto-allowed; assess and have a human decide.",
            );
        }
        // Human gates an allow rule cannot waive. / allow 不能豁免的人工閘門
        if req.risk == RiskLevel::Critical {
            return decision(
                Permission::HumanConfirmation,
                "critical_risk",
                "重大風險須人工確認。",
                "Critical risk requires human confirmation.",
            );
        }
        if req.irreversible {
            return decision(
                Permission::HumanConfirmation,
                "irreversible",
                "不可逆動作須人工確認。",
                "Irreversible action requires human confirmation.",
            );
        }
        if matches!(
            req.action,
            ToolAction::Delete | ToolAction::Payment | ToolAction::Admin
        ) {
            return decision(
                Permission::HumanConfirmation,
                "sensitive_action",
                "刪除／付款／管理動作須人工確認。",
                "Delete/payment/admin actions require human confirmation.",
            );
        }
        if req.risk == RiskLevel::High {
            return decision(
                Permission::HumanConfirmation,
                "high_risk",
                "高風險須人工確認。",
                "High risk requires human confirmation.",
            );
        }
        if req.action == ToolAction::Execute && req.risk != RiskLevel::Low {
            return decision(
                Permission::HumanConfirmation,
                "execute_medium_risk",
                "中風險以上執行類工具須人工確認。",
                "Execute tools above low risk require human confirmation.",
            );
        }
        if req.action == ToolAction::ExternalSend && req.risk != RiskLevel::Low {
            return decision(
                Permission::HumanConfirmation,
                "external_send_medium_risk",
                "中風險以上對外傳送須人工確認。",
                "External sends above low risk require human confirmation.",
            );
        }
        if matching
            .iter()
            .any(|r| r.permission == Permission::HumanConfirmation)
        {
            return decision(
                Permission::HumanConfirmation,
                "human_rule",
                "命中人工確認規則。",
                "Matched a human-confirmation rule.",
            );
        }
        if matching
            .iter()
            .any(|r| r.permission == Permission::CannotJudge)
        {
            return decision(
                Permission::CannotJudge,
                "cannot_judge_rule",
                "無法判讀：規則要求無法判讀處理，不假裝通過。",
                "Cannot judge: a rule requires cannot-judge handling; not a pass.",
            );
        }
        if matching.iter().any(|r| r.permission == Permission::Allow) {
            return decision(
                Permission::Allow,
                "allow_rule",
                "命中允許規則且未觸發人工閘門。",
                "Matched an allow rule and no human gate triggered.",
            );
        }
        match self.default_permission {
            Permission::Allow if req.action == ToolAction::Read && req.risk == RiskLevel::Low => {
                decision(
                    Permission::Allow,
                    "default_allow_low_read",
                    "預設允許僅限低風險讀取。",
                    "Default allow applies only to low-risk reads.",
                )
            }
            Permission::Allow => decision(
                Permission::HumanConfirmation,
                "default_allow_capped",
                "預設允許不涵蓋此動作／風險，須人工確認。",
                "Default allow does not cover this action/risk; human confirmation required.",
            ),
            Permission::HumanConfirmation => decision(
                Permission::HumanConfirmation,
                "default_human",
                "無命中規則，依預設須人工確認。",
                "No matching rule; default requires human confirmation.",
            ),
            Permission::CannotJudge => decision(
                Permission::CannotJudge,
                "default_cannot_judge",
                "無法判讀：無命中規則且預設為無法判讀。",
                "Cannot judge: no matching rule and default is cannot-judge.",
            ),
            Permission::Deny => decision(
                Permission::Deny,
                "default_deny",
                "無命中規則，依預設拒絕（deny-by-default）。",
                "No matching rule; denied by default.",
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(tool: &str, action: ToolAction, risk: RiskLevel) -> ToolRequest {
        ToolRequest {
            tool: tool.to_string(),
            action,
            risk,
            sensitivity: Sensitivity::Public,
            irreversible: false,
        }
    }

    #[test]
    fn deny_by_default_and_allow_rule() {
        let policy = ToolPolicy::new();
        let d = policy.evaluate(&req("read_file", ToolAction::Read, RiskLevel::Low));
        assert_eq!(d.permission, Permission::Deny);
        assert_eq!(d.reason_code, "default_deny");

        let policy = ToolPolicy::new().allow("read_file", Some(ToolAction::Read));
        let d = policy.evaluate(&req("READ_FILE", ToolAction::Read, RiskLevel::Low));
        assert_eq!(d.permission, Permission::Allow);
        // Allow is action-scoped: write still denied by default.
        let d = policy.evaluate(&req("read_file", ToolAction::Write, RiskLevel::Low));
        assert_eq!(d.permission, Permission::Deny);
    }

    #[test]
    fn deny_rule_wins_over_allow() {
        let policy = ToolPolicy::new()
            .allow("*", None)
            .deny("shell", Some(ToolAction::Execute));
        let d = policy.evaluate(&req("shell", ToolAction::Execute, RiskLevel::Low));
        assert_eq!(d.permission, Permission::Deny);
        assert_eq!(d.reason_code, "deny_rule");
    }

    #[test]
    fn human_gates_cannot_be_waived_by_allow() {
        let policy = ToolPolicy::new().allow("*", None);
        for (action, risk, irreversible) in [
            (ToolAction::Read, RiskLevel::High, false),
            (ToolAction::Read, RiskLevel::Critical, false),
            (ToolAction::Write, RiskLevel::Low, true),
            (ToolAction::Delete, RiskLevel::Low, false),
            (ToolAction::Payment, RiskLevel::Low, false),
            (ToolAction::Admin, RiskLevel::Low, false),
            (ToolAction::Execute, RiskLevel::Medium, false),
            (ToolAction::ExternalSend, RiskLevel::Medium, false),
        ] {
            let mut r = req("tool", action, risk);
            r.irreversible = irreversible;
            let d = policy.evaluate(&r);
            assert_eq!(
                d.permission,
                Permission::HumanConfirmation,
                "{action:?}/{risk:?}/irreversible={irreversible}"
            );
            assert!(d.human_confirmation_required);
        }
    }

    #[test]
    fn sensitive_data_never_sent_externally() {
        let policy = ToolPolicy::new().allow("*", None);
        let mut r = req("send_mail", ToolAction::ExternalSend, RiskLevel::Low);
        r.sensitivity = Sensitivity::Confidential;
        let d = policy.evaluate(&r);
        assert_eq!(d.permission, Permission::Deny);
        assert_eq!(d.reason_code, "sensitive_external_send");
        // Reading confidential data locally is not blocked by this gate.
        let mut r = req("read_db", ToolAction::Read, RiskLevel::Low);
        r.sensitivity = Sensitivity::PersonalData;
        assert_eq!(policy.evaluate(&r).permission, Permission::Allow);
    }

    #[test]
    fn unknown_risk_and_empty_tool_cannot_judge() {
        let policy = ToolPolicy::new().allow("*", None);
        let d = policy.evaluate(&req("read_file", ToolAction::Read, RiskLevel::Unknown));
        assert_eq!(d.permission, Permission::CannotJudge);
        assert!(d.cannot_judge);
        let d = policy.evaluate(&req("  ", ToolAction::Read, RiskLevel::Low));
        assert_eq!(d.permission, Permission::CannotJudge);
    }

    #[test]
    fn default_allow_is_capped() {
        let policy = ToolPolicy::new().with_default(Permission::Allow);
        let d = policy.evaluate(&req("read_file", ToolAction::Read, RiskLevel::Low));
        assert_eq!(d.permission, Permission::Allow);
        let d = policy.evaluate(&req("write_file", ToolAction::Write, RiskLevel::Medium));
        assert_eq!(d.permission, Permission::HumanConfirmation);
    }

    #[test]
    fn human_rule() {
        let policy = ToolPolicy::new()
            .allow("deploy", None)
            .require_human("deploy", Some(ToolAction::Write));
        let d = policy.evaluate(&req("deploy", ToolAction::Write, RiskLevel::Low));
        assert_eq!(d.permission, Permission::HumanConfirmation);
        assert_eq!(d.reason_code, "human_rule");
    }
}
