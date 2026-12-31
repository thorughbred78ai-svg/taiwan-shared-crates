# Changelog

SemVer; Keep a Changelog format.

## Unreleased
- hh-benchmark-v1: model benchmark validation in hh-spec-v5 (every model finds a benchmark or is labelled cannot_judge/unvalidated; docs/MODEL-BENCHMARK.md). 2026-12-31.
- hh-c4-v1: C4 + Mermaid architecture diagrams in hh-spec-v5 (L1/L2 required at next revamp, L3 flagship, L4 never hand-drawn; docs/ARCHITECTURE-C4.md). 2026-12-31.
- hh-vpn-v1: VPN/private-network access rules in hh-spec-v5 (WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization). 2026-12-31.

- Six-language UI fix (hh-i18n-v2): unified zh-TW/en/ja/ko/fr/de layer superseding partial switchers.
- hh-spec-v2: international-first mapping, deploy check, migration script.

## Unreleased
- hh-spec-v3: verification gate + vulnerability scan + low-cost analysis/visual; AI default qwen3.5:0.8b think:false.

- Golden-data validation fixtures/script (RFC7946/STAC/OGC/SensorThings structures, synthetic values).
- hh-spec-v4: SWMM interop, Taiwan-wide coverage, source catalog (docs/SOURCE-CATALOG.md), analysis/visual low-cost patterns.
- hh-spec-v5: personal data protection (hh-pii-v1) — zero-trust API, rate limit + cumulative anomaly, DLP egress scan (check_pii.py), multi-tool scanning; docs/PERSONAL-DATA-PROTECTION.md.
