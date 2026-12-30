//! Secret / PII detection and redaction / 機密與個資偵測及遮蔽。
//!
//! Pattern-based, dependency-free scanning. Findings carry only the
//! kind and byte span — never the raw secret value — so reports are
//! safe to log. Detection is a signal, not a proof: a clean scan does
//! not guarantee the text is free of secrets, and empty input is
//! `cannot_judge`, never a pass. Detected sensitive content blocks
//! cloud escalation regardless of the caller-declared sensitivity.
//!
//! 以樣式比對偵測，不需額外依賴。finding 只含種類與位元組區間，
//! 不含原始機密值，可安全記錄。偵測只是訊號而非保證：掃描無訊號
//! 不代表絕無機密；空輸入為 `cannot_judge`，不假裝通過。只要偵測
//! 到敏感內容，不論呼叫端宣告等級為何，一律禁止升級雲端。

use ai_router::{Lang, Sensitivity};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SensitiveKind {
    Email,
    Phone,
    TaiwanNationalId,
    CreditCard,
    ApiKey,
    BearerToken,
    CredentialAssignment,
    PrivateKey,
    UrlCredential,
}

impl SensitiveKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Phone => "phone",
            Self::TaiwanNationalId => "taiwan_national_id",
            Self::CreditCard => "credit_card",
            Self::ApiKey => "api_key",
            Self::BearerToken => "bearer_token",
            Self::CredentialAssignment => "credential_assignment",
            Self::PrivateKey => "private_key",
            Self::UrlCredential => "url_credential",
        }
    }

    pub fn label(self, lang: Lang) -> &'static str {
        match (self, lang) {
            (Self::Email, Lang::ZhTw) => "電子郵件",
            (Self::Email, Lang::En) => "Email address",
            (Self::Phone, Lang::ZhTw) => "電話號碼",
            (Self::Phone, Lang::En) => "Phone number",
            (Self::TaiwanNationalId, Lang::ZhTw) => "身分證字號格式",
            (Self::TaiwanNationalId, Lang::En) => "Taiwan national ID format",
            (Self::CreditCard, Lang::ZhTw) => "信用卡號",
            (Self::CreditCard, Lang::En) => "Credit card number",
            (Self::ApiKey, Lang::ZhTw) => "API 金鑰",
            (Self::ApiKey, Lang::En) => "API key",
            (Self::BearerToken, Lang::ZhTw) => "Bearer token",
            (Self::BearerToken, Lang::En) => "Bearer token",
            (Self::CredentialAssignment, Lang::ZhTw) => "憑證指派值",
            (Self::CredentialAssignment, Lang::En) => "Credential assignment value",
            (Self::PrivateKey, Lang::ZhTw) => "私鑰區塊",
            (Self::PrivateKey, Lang::En) => "Private key block",
            (Self::UrlCredential, Lang::ZhTw) => "URL 內嵌密碼",
            (Self::UrlCredential, Lang::En) => "Password embedded in URL",
        }
    }
}

/// One detected sensitive span. Deliberately has no text field: the
/// raw value must never be copied into logs or reports.
/// 一筆敏感區間；刻意不含原文，避免機密值進入 log 或報告。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub kind: SensitiveKind,
    /// Byte offset of the span start in the original text.
    pub start: usize,
    /// Byte offset just past the span end in the original text.
    pub end: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedactionReport {
    pub redacted: String,
    pub findings: Vec<Finding>,
}

impl RedactionReport {
    pub fn has_findings(&self) -> bool {
        !self.findings.is_empty()
    }

    pub fn kinds(&self) -> Vec<SensitiveKind> {
        let mut kinds: Vec<SensitiveKind> = Vec::new();
        for f in &self.findings {
            if !kinds.contains(&f.kind) {
                kinds.push(f.kind);
            }
        }
        kinds
    }
}

/// Cloud-escalation gate combining caller-declared sensitivity with
/// detected content. Confidential/personal data never goes to cloud;
/// detected secrets block escalation even if declared Public; empty
/// input is cannot_judge. `allowed == true` means "no signal found",
/// not a guarantee — a human still owns the final judgement.
/// 雲端升級閘門：機密／個資永不升級雲端；偵測到機密即使宣告為
/// 公開也擋下；空輸入為無法判讀。`allowed` 僅表示未偵測到訊號，
/// 不保證絕無機密，最終仍須人工判斷。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudGate {
    pub allowed: bool,
    pub cannot_judge: bool,
    pub findings: Vec<Finding>,
    pub reason_zh: String,
    pub reason_en: String,
}

pub fn cloud_gate(text: &str, sensitivity: Sensitivity) -> CloudGate {
    if text.trim().is_empty() {
        return CloudGate {
            allowed: false,
            cannot_judge: true,
            findings: Vec::new(),
            reason_zh: "無法判讀：輸入為空，不假裝通過，禁止升級雲端。".into(),
            reason_en:
                "Cannot judge: input is empty; not treated as a pass, cloud escalation blocked."
                    .into(),
        };
    }
    let findings = scan_sensitive(text);
    if !sensitivity.cloud_allowed() {
        return CloudGate {
            allowed: false,
            cannot_judge: false,
            findings,
            reason_zh: "宣告為機密／個資，永不升級雲端。".into(),
            reason_en: "Declared confidential/personal data; never escalate to cloud.".into(),
        };
    }
    if !findings.is_empty() {
        return CloudGate {
            allowed: false,
            cannot_judge: false,
            findings,
            reason_zh: "偵測到敏感內容，禁止升級雲端；請先遮蔽並人工複核。".into(),
            reason_en:
                "Sensitive content detected; cloud escalation blocked. Redact and review first."
                    .into(),
        };
    }
    CloudGate {
        allowed: true,
        cannot_judge: false,
        findings,
        reason_zh: "未偵測到敏感訊號；不保證絕無機密，仍須人工判斷。".into(),
        reason_en:
            "No sensitive signal detected; not a guarantee of safety, human judgement still required."
                .into(),
    }
}

/// Replace every detected sensitive span with `[REDACTED:<kind>]`.
/// 將所有偵測到的敏感區間換成 `[REDACTED:<kind>]`。
pub fn redact(text: &str) -> RedactionReport {
    let findings = scan_sensitive(text);
    let mut redacted = String::with_capacity(text.len());
    let mut cursor = 0;
    for f in &findings {
        redacted.push_str(&text[cursor..f.start]);
        redacted.push_str("[REDACTED:");
        redacted.push_str(f.kind.as_str());
        redacted.push(']');
        cursor = f.end;
    }
    redacted.push_str(&text[cursor..]);
    RedactionReport { redacted, findings }
}

/// Scan for sensitive spans, merged so spans never overlap (the
/// earliest, then longest, span wins). Sorted by start offset.
/// 掃描敏感區間並合併重疊（最早、最長者優先），依起點排序。
pub fn scan_sensitive(text: &str) -> Vec<Finding> {
    let mut raw: Vec<Finding> = Vec::new();
    scan_private_keys(text, &mut raw);
    scan_url_credentials(text, &mut raw);
    scan_assignments(text, &mut raw);
    scan_known_key_prefixes(text, &mut raw);
    scan_bearer(text, &mut raw);
    scan_emails(text, &mut raw);
    scan_national_ids(text, &mut raw);
    scan_digit_sequences(text, &mut raw);
    merge_spans(raw)
}

/// Overlap priority: credential-shaped spans beat generic shapes
/// (e.g. a URL password also looks like an email local part).
/// 重疊優先序：憑證形狀優先於一般形狀（如 URL 密碼像 email）。
fn kind_priority(kind: SensitiveKind) -> u8 {
    match kind {
        SensitiveKind::PrivateKey => 0,
        SensitiveKind::UrlCredential => 1,
        SensitiveKind::ApiKey
        | SensitiveKind::BearerToken
        | SensitiveKind::CredentialAssignment => 2,
        SensitiveKind::CreditCard => 3,
        SensitiveKind::TaiwanNationalId => 4,
        SensitiveKind::Phone => 5,
        SensitiveKind::Email => 6,
    }
}

fn merge_spans(mut spans: Vec<Finding>) -> Vec<Finding> {
    spans.retain(|f| f.start < f.end);
    spans.sort_by(|a, b| {
        a.start
            .cmp(&b.start)
            .then(kind_priority(a.kind).cmp(&kind_priority(b.kind)))
            .then(b.end.cmp(&a.end))
    });
    let mut merged: Vec<Finding> = Vec::new();
    for f in spans {
        if let Some(last) = merged.last() {
            if f.start < last.end {
                continue;
            }
        }
        merged.push(f);
    }
    merged
}

fn boundary_before(bytes: &[u8], i: usize) -> bool {
    i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_')
}

/// ASCII-lowercased copy; byte length is preserved so offsets align
/// with the original text. / ASCII 小寫副本，位元組長度不變。
fn ascii_lower(text: &str) -> String {
    text.to_ascii_lowercase()
}

fn find_all(haystack: &str, needle: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(rel) = haystack[from..].find(needle) {
        let at = from + rel;
        out.push(at);
        from = at + needle.len().max(1);
    }
    out
}

fn is_placeholder(value: &str) -> bool {
    let v = value.to_ascii_lowercase();
    v.starts_with("your-")
        || v.starts_with("your_")
        || v.starts_with('<')
        || v.starts_with('[')
        || v.starts_with('$')
        || v.starts_with("env:")
        || v.starts_with("example")
        || v.starts_with("placeholder")
        || v.starts_with("changeme")
        || v.starts_with("todo")
        || matches!(
            v.as_str(),
            "null" | "none" | "true" | "false" | "..." | "bearer" | "basic"
        )
        || v.chars().all(|c| c == '*' || c == 'x' || c == 'X')
}

fn scan_private_keys(text: &str, out: &mut Vec<Finding>) {
    let lower = ascii_lower(text);
    for begin in find_all(&lower, "-----begin") {
        let header_window = &lower[begin..(begin + 48).min(lower.len())];
        if !header_window.contains("private key-----") {
            continue;
        }
        let end = match lower[begin..].find("-----end") {
            Some(rel) => {
                let end_marker = begin + rel;
                match lower[end_marker..].find("private key-----") {
                    Some(rel2) => end_marker + rel2 + "private key-----".len(),
                    None => text.len(),
                }
            }
            None => match text[begin..].find('\n') {
                Some(rel) => begin + rel,
                None => text.len(),
            },
        };
        out.push(Finding {
            kind: SensitiveKind::PrivateKey,
            start: begin,
            end: end.min(text.len()),
        });
    }
}

fn scan_url_credentials(text: &str, out: &mut Vec<Finding>) {
    for scheme_end in find_all(text, "://") {
        let authority_start = scheme_end + 3;
        let rest = &text[authority_start..];
        let authority_len = rest
            .find(|c: char| c == '/' || c == '?' || c == '#' || c.is_whitespace())
            .unwrap_or(rest.len());
        let authority = &rest[..authority_len];
        let Some(at) = authority.rfind('@') else {
            continue;
        };
        let userinfo = &authority[..at];
        let Some(colon) = userinfo.find(':') else {
            continue;
        };
        let password = &userinfo[colon + 1..];
        if password.is_empty() || is_placeholder(password) {
            continue;
        }
        out.push(Finding {
            kind: SensitiveKind::UrlCredential,
            start: authority_start + colon + 1,
            end: authority_start + at,
        });
    }
}

const ASSIGNMENT_KEYS: &[(&str, SensitiveKind)] = &[
    ("api_key", SensitiveKind::ApiKey),
    ("apikey", SensitiveKind::ApiKey),
    ("api-key", SensitiveKind::ApiKey),
    ("access_token", SensitiveKind::ApiKey),
    ("auth_token", SensitiveKind::ApiKey),
    ("client_secret", SensitiveKind::CredentialAssignment),
    ("private_key", SensitiveKind::CredentialAssignment),
    ("password", SensitiveKind::CredentialAssignment),
    ("passwd", SensitiveKind::CredentialAssignment),
    ("authorization", SensitiveKind::CredentialAssignment),
    ("secret", SensitiveKind::CredentialAssignment),
    ("token", SensitiveKind::ApiKey),
    ("密碼", SensitiveKind::CredentialAssignment),
    ("金鑰", SensitiveKind::ApiKey),
    ("密鑰", SensitiveKind::CredentialAssignment),
];

fn scan_assignments(text: &str, out: &mut Vec<Finding>) {
    let lower = ascii_lower(text);
    let bytes = text.as_bytes();
    for (key, kind) in ASSIGNMENT_KEYS {
        for at in find_all(&lower, key) {
            let mut i = at + key.len();
            // Optional closing quote of a JSON key: "api_key": "..."
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                i += 1;
            }
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            // Separator: ':' '=' or fullwidth '：' (3 bytes).
            if i < bytes.len() && (bytes[i] == b':' || bytes[i] == b'=') {
                i += 1;
            } else if text[i..].starts_with('：') {
                i += '：'.len_utf8();
            } else {
                continue;
            }
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            if i < bytes.len() && (bytes[i] == b'"' || bytes[i] == b'\'') {
                i += 1;
            }
            let start = i;
            while i < bytes.len() {
                let b = bytes[i];
                if b.is_ascii_whitespace()
                    || matches!(b, b'"' | b'\'' | b',' | b';' | b'}' | b']' | b')')
                {
                    break;
                }
                i += 1;
            }
            let mut end = i;
            while end > start && bytes[end - 1] == b'.' {
                end -= 1;
            }
            if end <= start {
                continue;
            }
            let value = &text[start..end];
            if value.chars().count() < 4 || is_placeholder(value) {
                continue;
            }
            out.push(Finding {
                kind: *kind,
                start,
                end,
            });
        }
    }
}

/// Known provider key prefixes with minimum total token length.
/// Values are matched, never stored. / 已知金鑰前綴與最低長度。
const KEY_PREFIXES: &[(&str, usize)] = &[
    ("sk-proj-", 20),
    ("sk-", 20),
    ("github_pat_", 20),
    ("ghp_", 20),
    ("gho_", 20),
    ("ghu_", 20),
    ("ghs_", 20),
    ("ghr_", 20),
    ("glpat-", 16),
    ("xoxb-", 16),
    ("xoxp-", 16),
    ("xoxa-", 16),
    ("xoxs-", 16),
    ("xoxr-", 16),
    ("AIza", 30),
    ("AKIA", 20),
    ("hf_", 20),
];

fn scan_known_key_prefixes(text: &str, out: &mut Vec<Finding>) {
    let bytes = text.as_bytes();
    for (prefix, min_len) in KEY_PREFIXES {
        for at in find_all(text, prefix) {
            if !boundary_before(bytes, at) {
                continue;
            }
            let mut end = at + prefix.len();
            while end < bytes.len() {
                let b = bytes[end];
                if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.') {
                    end += 1;
                } else {
                    break;
                }
            }
            while end > at && bytes[end - 1] == b'.' {
                end -= 1;
            }
            if end - at >= *min_len {
                out.push(Finding {
                    kind: SensitiveKind::ApiKey,
                    start: at,
                    end,
                });
            }
        }
    }
}

fn scan_bearer(text: &str, out: &mut Vec<Finding>) {
    let lower = ascii_lower(text);
    let bytes = text.as_bytes();
    for (word, kind) in [
        ("bearer", SensitiveKind::BearerToken),
        ("basic", SensitiveKind::CredentialAssignment),
    ] {
        for at in find_all(&lower, word) {
            if !boundary_before(bytes, at) {
                continue;
            }
            let mut i = at + word.len();
            if i < bytes.len() && bytes[i] == b':' {
                i += 1;
            }
            let spaces_start = i;
            while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
                i += 1;
            }
            if i == spaces_start {
                continue;
            }
            let start = i;
            while i < bytes.len() {
                let b = bytes[i];
                if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'+' | b'/' | b'=')
                {
                    i += 1;
                } else {
                    break;
                }
            }
            let token = &text[start..i];
            // Require token-like shape so prose ("bearer instrument")
            // is not redacted. / 要求 token 形狀，避免誤遮一般文字。
            let token_like = token.len() >= 8
                && token
                    .bytes()
                    .any(|b| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'_' | b'='));
            if token_like && !is_placeholder(token) {
                out.push(Finding {
                    kind,
                    start,
                    end: i,
                });
            }
        }
    }
}

fn scan_emails(text: &str, out: &mut Vec<Finding>) {
    let bytes = text.as_bytes();
    for at in find_all(text, "@") {
        let mut start = at;
        while start > 0 {
            let b = bytes[start - 1];
            if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'%' | b'+' | b'-') {
                start -= 1;
            } else {
                break;
            }
        }
        while start < at && bytes[start] == b'.' {
            start += 1;
        }
        if start == at || bytes[at - 1] == b'.' {
            continue;
        }
        let mut end = at + 1;
        while end < bytes.len() {
            let b = bytes[end];
            if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-') {
                end += 1;
            } else {
                break;
            }
        }
        while end > at + 1 && matches!(bytes[end - 1], b'.' | b'-') {
            end -= 1;
        }
        let domain = &text[at + 1..end];
        let Some(dot) = domain.rfind('.') else {
            continue;
        };
        let tld = &domain[dot + 1..];
        let labels_ok = domain
            .split('.')
            .all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-'));
        if labels_ok && tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()) {
            out.push(Finding {
                kind: SensitiveKind::Email,
                start,
                end,
            });
        }
    }
}

/// Taiwan national ID format: one letter, then 1 or 2, then 8 digits.
/// Format only (no checksum) on purpose: over-redaction is the safe
/// failure mode for a guardrail. / 身分證格式（不驗檢查碼，寧可多遮）。
fn scan_national_ids(text: &str, out: &mut Vec<Finding>) {
    let bytes = text.as_bytes();
    if bytes.len() < 10 {
        return;
    }
    for i in 0..=bytes.len() - 10 {
        if !bytes[i].is_ascii_alphabetic()
            || !matches!(bytes[i + 1], b'1' | b'2')
            || !bytes[i + 2..i + 10].iter().all(|b| b.is_ascii_digit())
        {
            continue;
        }
        if !boundary_before(bytes, i) {
            continue;
        }
        if i + 10 < bytes.len() && bytes[i + 10].is_ascii_alphanumeric() {
            continue;
        }
        out.push(Finding {
            kind: SensitiveKind::TaiwanNationalId,
            start: i,
            end: i + 10,
        });
    }
}

fn luhn_ok(digits: &str) -> bool {
    let mut sum = 0u32;
    for (idx, b) in digits.bytes().rev().enumerate() {
        let mut d = u32::from(b - b'0');
        if idx % 2 == 1 {
            d *= 2;
            if d > 9 {
                d -= 9;
            }
        }
        sum += d;
    }
    !digits.is_empty() && sum.is_multiple_of(10)
}

fn classify_digits(digits: &str, had_separator: bool, plus_prefix: bool) -> Option<SensitiveKind> {
    if plus_prefix {
        // +886 9xx xxx xxx (Taiwan mobile, international form)
        if digits.len() == 12 && digits.starts_with("8869") {
            return Some(SensitiveKind::Phone);
        }
        return None;
    }
    // Taiwan mobile: 09 + 8 digits.
    if digits.len() == 10 && digits.starts_with("09") {
        return Some(SensitiveKind::Phone);
    }
    // Taiwan landline with separator: 0[2-8] + 7..8 digits.
    // Separator required so plain order numbers are not redacted.
    if had_separator
        && (9..=10).contains(&digits.len())
        && digits.starts_with('0')
        && matches!(digits.as_bytes()[1], b'2'..=b'8')
    {
        return Some(SensitiveKind::Phone);
    }
    // Payment card: 13..=19 digits passing Luhn.
    if (13..=19).contains(&digits.len()) && luhn_ok(digits) {
        return Some(SensitiveKind::CreditCard);
    }
    None
}

/// Try phone/card candidates at every position not preceded by a
/// digit, evaluating group prefixes so a following number in prose
/// does not swallow a valid phone number.
/// 在每個非數字後的位置嘗試電話／卡號，逐組評估避免吞掉後續數字。
fn scan_digit_sequences(text: &str, out: &mut Vec<Finding>) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let plus_prefix = bytes[i] == b'+' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit();
        let starts_digit = bytes[i].is_ascii_digit();
        if !plus_prefix && !starts_digit {
            i += 1;
            continue;
        }
        if i > 0 && (bytes[i - 1].is_ascii_digit() || bytes[i - 1].is_ascii_alphanumeric()) {
            i += 1;
            continue;
        }
        // Collect digit groups separated by a single '-' or ' '.
        let mut groups: Vec<(String, usize)> = Vec::new(); // (digits, end offset)
        let mut pos = if plus_prefix { i + 1 } else { i };
        let mut total_digits = 0usize;
        loop {
            let group_start = pos;
            while pos < bytes.len() && bytes[pos].is_ascii_digit() {
                pos += 1;
            }
            if pos == group_start {
                break;
            }
            total_digits += pos - group_start;
            if total_digits > 19 {
                break;
            }
            groups.push((text[group_start..pos].to_string(), pos));
            // Single separator followed by another digit group.
            if pos + 1 < bytes.len()
                && matches!(bytes[pos], b'-' | b' ')
                && bytes[pos + 1].is_ascii_digit()
                && groups.len() < 6
            {
                pos += 1;
                continue;
            }
            break;
        }
        // Longest group-prefix that classifies wins.
        let mut best: Option<Finding> = None;
        let mut digits = String::new();
        for (idx, (group, end)) in groups.iter().enumerate() {
            digits.push_str(group);
            if let Some(kind) = classify_digits(&digits, idx > 0, plus_prefix) {
                let next_is_alnum = *end < bytes.len() && bytes[*end].is_ascii_alphanumeric();
                if !next_is_alnum {
                    best = Some(Finding {
                        kind,
                        start: i,
                        end: *end,
                    });
                }
            }
        }
        match best {
            Some(f) => {
                i = f.end;
                out.push(f);
            }
            None => {
                // Do not rescan the digits of a +<country> number as a
                // bare card/phone candidate. / +國碼數字不重掃。
                i = if plus_prefix {
                    groups.last().map(|(_, end)| *end).unwrap_or(i + 1)
                } else {
                    i + 1
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Sensitive-looking fixtures are assembled at runtime so no
    // secret-shaped literal lives in source. / 測試樣本於執行期組裝。
    fn fake_key() -> String {
        format!("sk-{}", "a1".repeat(12))
    }

    #[test]
    fn redacts_email_phone_and_id() {
        let id = format!("A{}23456789", "1");
        let text = format!("聯絡 user@example.com 或 0912-345-678，身分證 {id}。");
        let report = redact(&text);
        assert_eq!(report.findings.len(), 3);
        assert!(!report.redacted.contains("user@example.com"));
        assert!(!report.redacted.contains("0912"));
        assert!(!report.redacted.contains(&id));
        assert!(report.redacted.contains("[REDACTED:email]"));
        assert!(report.redacted.contains("[REDACTED:phone]"));
    }

    #[test]
    fn phone_forms() {
        for sample in [
            "0912345678",
            "0912 345 678",
            "+886912345678",
            "+886 912 345 678",
        ] {
            let findings = scan_sensitive(sample);
            assert_eq!(findings.len(), 1, "{sample}");
            assert_eq!(findings[0].kind, SensitiveKind::Phone);
        }
        // Landline needs a separator; plain digit runs stay untouched.
        assert_eq!(scan_sensitive("02-1234-5678")[0].kind, SensitiveKind::Phone);
        assert!(scan_sensitive("0212345678").is_empty());
        // A date is not a phone number.
        assert!(scan_sensitive("2026-12-31").is_empty());
    }

    #[test]
    fn credit_card_requires_luhn() {
        let card = ["4111", "4111", "4111", "4111"].join(" ");
        // 4111... is not Luhn-valid; use the classic test pattern.
        let valid = ["4111", "1111", "1111", "1111"].join(" ");
        assert!(scan_sensitive(&card).is_empty());
        let findings = scan_sensitive(&valid);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SensitiveKind::CreditCard);
    }

    #[test]
    fn api_key_prefix_and_assignment() {
        let key = fake_key();
        let text = format!("key is {key} ok");
        let report = redact(&text);
        assert_eq!(report.findings.len(), 1);
        assert!(!report.redacted.contains(&key));

        let assigned = format!("api_key={}", "s3cr3t-value-123");
        let findings = scan_sensitive(&assigned);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SensitiveKind::ApiKey);

        // JSON form and zh-TW password assignment.
        let json = format!("{{\"api_key\": \"{}\"}}", "s3cr3t-value-123");
        assert_eq!(scan_sensitive(&json).len(), 1);
        let zh = format!("密碼：{}", "hunter2-example");
        let findings = scan_sensitive(&zh);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].kind, SensitiveKind::CredentialAssignment);
    }

    #[test]
    fn placeholders_are_not_secrets() {
        assert!(scan_sensitive("api_key=your-key-here").is_empty());
        assert!(scan_sensitive("api_key=${MY_KEY}").is_empty());
        assert!(scan_sensitive("password: ********").is_empty());
        // "task-force" must not trigger the sk- prefix.
        assert!(scan_sensitive("the task-force met today").is_empty());
        // Prose "bearer" is not a token.
        assert!(scan_sensitive("bearer instrument issued").is_empty());
    }

    #[test]
    fn bearer_url_and_private_key() {
        let token = format!("abc123.{}", "def456");
        let text = format!("Authorization: Bearer {token}");
        let report = redact(&text);
        assert!(!report.redacted.contains(&token));

        let url = format!("https://user:{}@example.com/path", "p4ssw0rd-x");
        let report = redact(&url);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].kind, SensitiveKind::UrlCredential);
        assert!(report
            .redacted
            .contains("https://user:[REDACTED:url_credential]@example.com"));

        let pem = format!(
            "-----BEGIN {} PRIVATE KEY-----\n{}\n-----END {} PRIVATE KEY-----",
            "RSA",
            "Zm9vYmFy".repeat(4),
            "RSA"
        );
        let report = redact(&format!("{pem}\nafter-text"));
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].kind, SensitiveKind::PrivateKey);
        assert!(!report.redacted.contains("Zm9vYmFy"));
        assert!(report.redacted.contains("after-text"));
    }

    #[test]
    fn benign_text_has_no_findings() {
        let text = "桃園市水位正常，今日降雨量 12.5 mm，請參考水利署公告。";
        assert!(scan_sensitive(text).is_empty());
        assert_eq!(redact(text).redacted, text);
    }

    #[test]
    fn findings_never_carry_raw_value() {
        let key = fake_key();
        let findings = scan_sensitive(&key);
        let debug = format!("{findings:?}");
        assert!(!debug.contains(&key));
    }

    #[test]
    fn cloud_gate_rules() {
        // Declared confidential blocks even with clean text.
        let gate = cloud_gate("水位資料彙整", Sensitivity::Confidential);
        assert!(!gate.allowed && !gate.cannot_judge);
        // Detected secret blocks even when declared Public.
        let gate = cloud_gate(&format!("see {}", fake_key()), Sensitivity::Public);
        assert!(!gate.allowed && !gate.cannot_judge);
        assert_eq!(gate.findings.len(), 1);
        // Empty input cannot judge, never passes.
        let gate = cloud_gate("  ", Sensitivity::Public);
        assert!(!gate.allowed && gate.cannot_judge);
        // Benign public text may escalate, with the caveat attached.
        let gate = cloud_gate("桃園今日降雨量多少？", Sensitivity::Public);
        assert!(gate.allowed && !gate.cannot_judge);
        assert!(gate.reason_zh.contains("不保證"));
    }
}
