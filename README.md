# taiwan-shared-crates

Shared MIT Rust workspace extracted from the Taiwan public service suite.  
台灣公開 MIT 服務系列共用 Rust crate 工作區。

## Crates

| Crate | Purpose | Optional Features |
|  | STAC 1.0 catalog/collection/item, MVT 2.1 vector tiles, GeoParquet 1.1 (WKB) writer, 3D Tiles 1.1 tileset + GLB points; cannot_judge unknowns, not certified |  |
| :--- | :--- | :--- |
| `service-core` | Bind precedence (`BIND_ADDR > PORT > default`), idle tracking, `/healthz` payload, `Lang` bilingual helper, systemd socket activation (`LISTEN_FDS`), graceful shutdown, `mimalloc` v3 allocator macro | `runtime` (`tokio` + `axum`), `mimalloc` |
| `ogc-features` | OGC API Features Core types (`Collection`, `Feature`, `Bbox`, `PageQuery`), landing/conformance/collections/items JSON builders | — |
| `geo-formats` | STAC 1.0 catalog/collection/item, MVT 2.1 vector tiles, GeoParquet 1.1 (WKB) writer, 3D Tiles 1.1 tileset + GLB points; cannot_judge unknowns, not certified | `serde_json` |
| `security-gateway` | SHA-256 hashed `ApiKeys` (constant-time comparison), token-bucket `RateLimiter`, ring-buffer `AuditLog` | — |
| `geotrust` | `sha256_hex`, `DatasetManifest`, provenance hash chain verification (`verify_chain`) | — |
| `tw-data-utils` | CSV escaping/parsing (BOM & quote handling), civil date conversion (UTC/UTC+8), `url_encode`, `xml_escape`, safe `curl -K -` stdin fetcher with retry | `curl-async` (`tokio`) |
| `ai-judge-core` | AI judgment optimization (Batch 3): cost/quota dashboard, offline queue with backoff/dead-letter, model health checks + circuit breaker, TTL/LRU batch cache; unknown quota/price/health = cannot judge, never faked ok | — |
| `ai-router` | Local-first AI decision router (Batch 1, merged in Batch 2): rules first, local qwen first, confidence threshold 0.80, cloud escalation only for non-sensitive data, high-risk/irreversible human confirmation, `cannot_judge` never means safe; no network I/O, no keys | `mimalloc` |
| `ai-guardrails` | AI guardrails (Batch 2): secret/PII redaction (findings carry spans, never raw values), prompt-injection detection (EN + zh-TW), deny-by-default tool permissions, deterministic eval cases, prompt semver/SHA-256 registry; confidential data never escalates to cloud, empty/unknown = cannot judge | — |

## Verification

```bash
cargo test --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo audit
```

## Notes

- None of the other repositories were modified in Batch 0.
- Batch 3 added `ai-judge-core` (cost/quota dashboard, offline queue,
  model health checks, batch cache) with zero new dependencies;
  no other repository was modified. See `SECURITY.md` / `PRIVACY.md`.
- Batch 2 merged `ai-router` (Batch 1) into this workspace and added
  `ai-guardrails`; the standalone `~/projects/taiwan-ai-router`
  directory is retained untouched as the batch-1 source. No
  production service was rewired; consumer adoption awaits screen/
  consumer confirmation. 批次 2 併入 `ai-router` 並新增
  `ai-guardrails`；未接任何正式服務，使用端導入待確認。
- `security-gateway` and `geotrust` are extracted for opt-in use only.
- Termux targets (`taoyuan-inspection-termux`) should keep default features without `mimalloc` or socket activation.
- Downstream repos pin this workspace via `git = "...", tag = "v0.1.0"`
  once a release tag is cut; until then they use path dependencies.

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 本 repo 為旗艦比照改版的共用正本：UI 主題 `docs/UI-THEME.md`
  （Primer+Linear 日夜 hh-theme-v1）、本機 AI 閘門 `docs/AI-STATUS.md`
  （≥85°C 降載、≥90°C 延後、讀不到 = cannot_judge）、證據標示
  tw-evidence-label/1。函式庫本身無 UI/服務，卡片在各消費端服務。
- 六語：ja/ko/fr/de 為摘要存根（部分翻譯，如實標示），全文以 README.md 為準。
- 離線：函式庫離線可用；消費端 CDN/圖磚/上游資料需連網。
- MIT · HHHuang。無密鑰、無個資。

> crates.io note (2027-01-02): tw-data-utils, ogc-features, service-core, ai-router and ai-guardrails are published on crates.io as hh-tw-data-utils, hh-ogc-features, hh-service-core, hh-ai-router and hh-ai-guardrails (name collisions); library crate names are unchanged, existing consumers migrate at their next revision.
