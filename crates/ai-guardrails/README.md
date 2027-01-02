# ai-guardrails

AI guardrails (Batch 2) for the Taiwan public MIT Rust service
suite. Creator: HHHuang. License: MIT.

AI 護欄（批次 2），供台灣公開 MIT Rust 服務系列共用。
建立者：HHHuang。授權：MIT。

## Modules / 模組

| Module | Purpose / 用途 |
| :--- | :--- |
| `redact` | Secret/PII detection + redaction （機密／個資遮蔽）: email, Taiwan phone/landline, national-ID format, Luhn-checked cards, known API-key prefixes, credential assignments (EN + zh-TW keys), bearer/basic tokens, URL passwords, private-key blocks. Findings carry kind + byte span only, never the raw value. `cloud_gate` blocks escalation on declared confidential/personal data **or** detected secrets. |
| `injection` | Prompt-injection signal detection （注入偵測） over normalized text (lowercase, fullwidth folded, zero-width removed, punctuation collapsed), EN + zh-TW phrases, role-marker spoofing, encoded blobs. Verdicts: `NoSignal` / `Suspicious` / `Blocked` / `CannotJudge`. |
| `policy` | Deny-by-default tool permissions （工具權限）: allow/deny/human-confirmation rules (tool + optional action, `*` wildcard), hard gates an allow rule cannot waive. Risk/sensitivity types shared with `ai-router`. |
| `eval` | Deterministic eval harness + built-in synthetic case set （評測集） for redaction/injection/cloud-gate; custom cases supported. |
| `prompt` | Prompt version registry （版本管理）: strict semver + SHA-256 hash, immutable name+version, hash-only storage, caret compatibility. |

## Rules / 原則

- **無法判讀 != 安全 (cannot judge != safe):** empty input, unknown
  risk, unregistered prompt versions, and empty eval sets are
  explicit cannot-judge outcomes, never faked passes. `NoSignal`
  and an allowed cloud gate mean "no known signal matched", not a
  safety guarantee. AI output still needs a professional's final
  judgement.
- **機密不升級雲端 (confidential never goes to cloud):** declared
  confidential/personal data and detected secrets block cloud
  escalation and external-send/network tools, whatever the caller
  declared.
- **Human gates cannot be waived:** high/critical risk,
  irreversible actions, and delete/payment/admin tools always need
  human confirmation, even with an allow rule. Unknown risk is
  never auto-allowed.
- **No keys, no personal data, no telemetry, no network I/O.**
  Findings/reports never echo raw secret values or attacker text;
  prompt registry stores hashes, not prompt text. Eval fixtures are
  synthetic and assembled at runtime.

## Limits / 限制

- Pattern-based detection has false positives (e.g. security docs
  discussing injection, ID-shaped codes) and false negatives
  (novel phrasing, short credential values under 4 chars, lowercase
  obfuscation, secrets split across lines). Treat verdicts as
  routing signals for review, not proof.
  樣式比對有誤判與漏檢；判定是複核路由訊號，不是證明。
- National-ID detection is format-only (no checksum) on purpose:
  over-redaction is the safe failure mode. 身分證只驗格式、寧可多遮。
- Tool policy decides permission only; executing (or not) remains
  the caller's responsibility. 政策只決定權限，執行由呼叫端負責。

## Verify / 驗證

```bash
cargo test -p ai-guardrails
cargo run -p ai-guardrails --example guardrails_demo   # offline, synthetic inputs
```

> Renamed from `ai-guardrails` to `hh-ai-guardrails` for crates.io publication (name collision); library crate name remains `ai_guardrails`.
