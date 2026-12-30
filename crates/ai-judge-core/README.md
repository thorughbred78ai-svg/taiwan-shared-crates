# ai-judge-core

AI judgment optimization core (Batch 3) for the Taiwan public MIT Rust
service suite. Creator: HHHuang. License: MIT.

AI 判斷優化核心（批次 3），供台灣公開 MIT Rust 服務系列共用。
建立者：HHHuang。授權：MIT。

## Modules / 模組

| Module | Purpose / 用途 |
| :--- | :--- |
| `quota` | Cost/quota dashboard （成本/額度儀表）: per-model usage, integer micro-USD cost, cache-saved calls, quota window with Within/Warning/Exceeded/**Unknown**, pre-call gate |
| `queue` | Offline queue （離線佇列）: dedup by SHA-256 id, exponential backoff, dead-letter + requeue, atomic JSONL persistence (mode `0600`) |
| `health` | Model health checks （模型健康檢查）: Unknown/Healthy/Degraded/Down, EWMA latency, stale flag, circuit breaker, dependency-free loopback HTTP probe |
| `cache` | Batch cache （快取批次）: hash-only keys (raw prompt never stored), TTL, LRU eviction, batch get/put, hit-rate stats |

## Rules / 原則

- **無法判讀 != 安全 (cannot judge != safe):** unset quota, unknown model
  price, never-probed model, and empty hit-rate report `Unknown`/`None`,
  never a faked "ok" or zero cost. Local models are registered explicitly
  as free (`ModelPrice::local_free`).
- **No keys, no personal data, no telemetry:** this crate reads no
  credentials and makes no external calls; the only network code is the
  caller-directed HTTP probe (loopback by default in the example).
  Queue payloads are opaque — callers must not enqueue secrets/PII.
- **Zero new dependencies:** only the workspace `serde` / `serde_json` /
  `sha2`. AI output still needs a professional's final judgement; the
  dashboard payload carries that disclaimer in zh-TW and English.

## Verify / 驗證

```bash
cargo test -p ai-judge-core
cargo run -p ai-judge-core --example local_dashboard   # probes Ollama 127.0.0.1:11434
```
