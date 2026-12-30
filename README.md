# taiwan-shared-crates

Shared MIT Rust workspace extracted from the Taiwan public service suite (Batch 0 local verification stage).  
台灣公開 MIT 服務系列共用 Rust crate 工作區（Batch 0 本地驗證階段；穩定後再獨立建 repo + git tag）。

## Crates

| Crate | Purpose | Optional Features |
| :--- | :--- | :--- |
| `service-core` | Bind precedence (`BIND_ADDR > PORT > default`), idle tracking, `/healthz` payload, `Lang` bilingual helper, systemd socket activation (`LISTEN_FDS`), graceful shutdown, `mimalloc` v3 allocator macro | `runtime` (`tokio` + `axum`), `mimalloc` |
| `ogc-features` | OGC API Features Core types (`Collection`, `Feature`, `Bbox`, `PageQuery`), landing/conformance/collections/items JSON builders | — |
| `security-gateway` | SHA-256 hashed `ApiKeys` (constant-time comparison), token-bucket `RateLimiter`, ring-buffer `AuditLog` | — |
| `geotrust` | `sha256_hex`, `DatasetManifest`, provenance hash chain verification (`verify_chain`) | — |
| `tw-data-utils` | CSV escaping/parsing (BOM & quote handling), civil date conversion (UTC/UTC+8), `url_encode`, `xml_escape`, safe `curl -K -` stdin fetcher with retry | `curl-async` (`tokio`) |
| `ai-judge-core` | AI judgment optimization (Batch 3): cost/quota dashboard, offline queue with backoff/dead-letter, model health checks + circuit breaker, TTL/LRU batch cache; unknown quota/price/health = cannot judge, never faked ok | — |

## Verification

```bash
cargo test --workspace
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## Notes

- None of the 48 other repositories were modified in Batch 0.
- Batch 3 added `ai-judge-core` (cost/quota dashboard, offline queue,
  model health checks, batch cache) with zero new dependencies;
  no other repository was modified. See `SECURITY.md` / `PRIVACY.md`.
- `security-gateway` and `geotrust` are extracted for opt-in use only.
- Termux targets (`taoyuan-inspection-termux`) should keep default features without `mimalloc` or socket activation.
- Once verified in pilot migrations (Batch 1), publish this directory as its own git repository and pin downstream repos via `git = "...", tag = "v0.1.0"`.
