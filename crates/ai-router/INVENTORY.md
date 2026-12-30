# Batch 1 inventory / 批次 1 盤點（2026-12-31，Omarchy 本機）

> Batch 2 update: `ai-router` has been merged into the
> `taiwan-shared-crates` workspace (`crates/ai-router`) and
> `ai-guardrails` added beside it; the "Not done in batch 1" notes
> below are historical. 批次 2 已併入 workspace 並新增
> `ai-guardrails`；下方「批次 1 未做」為歷史記錄。

Read-only inventory; no existing module was modified.
唯讀盤點；未更動任何既有模組。

## Local models (Ollama 127.0.0.1:11434, via proxy 11435)
## 本機模型

- `qwen3.5:2b`, `qwen3.5:0.8b`, `qwen3-1.7b-efficient-8k:latest`
  (live `/api/tags` check). Router whitelist defaults to the two
  qwen3.5 models already used in production code.

## Existing Rust AI modules / 既有 Rust AI 模組

| Module | Local qwen | Cloud | Confidence/risk routing | Notes |
|---|---|---|---|---|
| `taiwan-geosecure/crates/geo-ai` | Ollama provider | Groq provider | router.rs + hybrid.rs, confidence, review queue/audit | Most complete; domain-specific (geospatial), not reused as-is |
| `taiwan-gis-ai` (8931) | qwen3.5:0.8b/2b whitelist via 11435 | none | cannot_judge on empty/HTTP/connect failure | Grounded Q&A + summaries |
| `rust-services/ollama-proxy` | proxy 11435→11434, logging | none | n/a | Monitoring proxy |
| `rust-services/classify-fb` | qwen3.5:0.8b via 11435 | none | none (single-shot) | FB post classification |
| `rust-services/log-patrol` | qwen3.5:0.8b via 11435 | none | fallback text on failure | Journal summary |
| `Work/omarchy-voice-cmd` router | qwen3.5:2b intent fallback, 0.8b summary | none | whitelist actions; dangerous needs spoken 確認 | Rules first, model only picks whitelisted action |

Cloud references elsewhere in `~/projects` Rust sources: only
geo-ai's Groq provider (plus README mentions). No OpenAI/Anthropic/
Gemini code integration found. `cannot_judge` already used in 33
Rust files across projects.

## Gap this crate fills / 本 crate 補的缺口

A domain-agnostic, shared decision layer (rules → local → cloud →
human) with explicit confidence thresholds, risk levels, sensitivity
gate (confidential/personal never cloud), bilingual recommendations
and reason codes — so classify-fb / log-patrol / gis-ai style
single-shot calls can adopt one audited policy instead of ad-hoc
fallbacks. Provider transport stays in each consumer; this crate
holds no keys and does no network I/O.

## Not done in batch 1 / 批次 1 未做

- Not merged into `taiwan-shared-crates` workspace yet (standalone
  `~/projects/taiwan-ai-router`, no git commit/push).
- No production service rewired; no real Ollama/cloud call from this
  crate (mock providers in tests/demo only).
- Consumer adoption order and thresholds per service await Frank's
  confirmation.
