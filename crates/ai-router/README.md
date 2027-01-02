# ai-router

Local-first AI decision router for Rust services (creator: HHHuang, MIT).

Deterministic rules decide *where* a judgement may come from:

1. **Rules first** — settled low-risk cases need no AI.
2. **Local first** — a whitelisted local model (default Ollama
   `qwen3.5:0.8b` / `qwen3.5:2b`) is tried before any cloud call.
3. **Confidence thresholds** — local/cloud judgements are accepted
   only at or above the configured threshold (default 0.80).
4. **Cloud escalation** — only when local confidence is low *and* the
   data is Public/Internal. Confidential or personal data never
   leaves the machine.
5. **Human confirmation** — High/Critical risk and irreversible or
   safety-critical actions always require a human, whatever the
   model confidence.
6. **cannot_judge** — missing evidence, unknown risk, invalid
   confidence, non-whitelisted model, or provider failure yields an
   explicit cannot-judge decision. Nothing is fabricated, and
   cannot-judge never means "safe".

This crate does no network I/O and holds no API keys. Consuming
services inject providers via the `LocalAssessor` / `CloudAssessor`
traits; any cloud key stays in the consumer's own config (mode 600).
Decisions are advisory recommendations with bilingual (zh-TW/English)
text and machine-readable reason codes for audit.

Optional `mimalloc` feature: consumer binaries call
`ai_router::define_global_allocator!()` once.

```sh
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo run --example demo --all-features   # offline mock demo
```

Status: batch 1 crate, merged into the `taiwan-shared-crates`
workspace in batch 2 alongside `ai-guardrails` (which shares this
crate's `RiskLevel`/`Sensitivity` types). Not yet wired into any
production service; existing modules (GeoSecure `geo-ai`,
taiwan-gis-ai, classify-fb, log-patrol, voice router) are unchanged,
and screen/consumer confirmation is still pending. The standalone
batch-1 directory is retained as source.

---

# ai-router（繁體中文）

Rust 服務用的本機優先 AI 判斷路由（創作者 HHHuang，MIT）。

1. **規則先行**：確定性規則可定案的低風險案件不需 AI。
2. **本機優先**：先用白名單本機模型（預設 Ollama `qwen3.5:0.8b`／
   `qwen3.5:2b`），不直接上雲。
3. **信心門檻**：本機／雲端判斷信心達門檻（預設 0.80）才採納。
4. **升級雲端**：僅本機信心不足且資料為公開／內部等級時；
   機密或個資永不離開本機。
5. **人工確認**：高／重大風險、不可逆或安全關鍵動作，不論模型
   信心多高，一律人工確認。
6. **無法判讀（cannot_judge）**：證據不足、風險不明、信心無效、
   模型不在白名單或 provider 失敗時明確回報無法判讀，不假造
   結論，且不代表安全。

本 crate 不做網路 I/O、不持有任何金鑰；使用端以
`LocalAssessor`／`CloudAssessor` trait 注入 provider，雲端金鑰
只留在使用端設定（mode 600）。決策為建議性質，附雙語文字與
可稽核的原因碼。

可選 `mimalloc` feature：使用端 binary 呼叫一次
`ai_router::define_global_allocator!()`。

狀態：批次 1 crate，已於批次 2 併入 `taiwan-shared-crates`
workspace，與 `ai-guardrails` 並列（共用本 crate 的
`RiskLevel`／`Sensitivity` 型別）；尚未接任何正式服務，既有模組
（GeoSecure `geo-ai`、taiwan-gis-ai、classify-fb、log-patrol、
語音 router）未更動，畫面／使用端確認仍待進行。批次 1 獨立
目錄保留為原始來源。

> Renamed from `ai-router` to `hh-ai-router` for crates.io publication (name collision); library crate name remains `ai_router`.
