# Architecture — taiwan-shared-crates

## Overview
Public MIT service/tool (`taiwan-shared-crates`), bilingual zh-TW/English, local-first.

## Components
- Entry point and business logic in this repo (see README/SKILL/API docs).
- Shared crates (service-core, ogc-features, security-gateway, geotrust, tw-data-utils, ai-router/ai-guardrails/ai-judge-core) via taiwan-shared-crates where adopted; each package keeps only business logic.
- Socket activation / graceful bind (BIND_ADDR > PORT > default) where applicable; mimalloc where applicable.

## Data & safety
- Official/public data only; gaps labelled `cannot_judge`, never presented as safe/zero.
- No secrets in repo; local env files mode 600.

## Verification
- `cargo test`, clippy, RustSec `cargo audit` per revision; local Omarchy testing first.

## C4 diagrams (hh-c4-v1)

```mermaid
C4Context
title System Context — taiwan-shared-crates
Person(dev, "開發者/AI agent Developer", "maintains and reuses crates")
System(shared, "taiwan-shared-crates", "shared Rust crates + spec/checker scripts")
System_Ext(suite, "HHHuang public MIT suite", "consuming services, business logic only")
System_Ext(github, "GitHub / crates.io", "CI, RustSec, publishing")
Rel(dev, shared, "Develops", "git")
Rel(suite, shared, "Depends on", "Cargo git/path")
Rel(shared, github, "CI and publish", "HTTPS")
```

```mermaid
C4Container
title Container — taiwan-shared-crates (library, no runtime service)
Person(dev, "開發者/AI agent Developer", "maintains crates and spec")
System_Boundary(b, "taiwan-shared-crates") {
  Container(core, "service-core + tw-data-utils", "Rust crates", "bind, health, csv/date/curl utils")
  Container(geo, "ogc-features + geo-formats", "Rust crates", "OGC, STAC, MVT, GeoParquet, 3D Tiles")
  Container(sec, "security-gateway + geotrust", "Rust crates", "API keys, rate limit, hash chain")
  Container(ai, "ai-router + ai-judge-core + ai-guardrails", "Rust crates", "local-first routing, PII masking")
  Container(scripts, "Spec + checker scripts", "Python stdlib", "check_unified_spec, check_pii, verify gate")
}
System_Ext(suite, "Consuming services", "each keeps business logic only")
Rel(dev, scripts, "Runs checks", "CLI, no network")
Rel(suite, core, "Links", "Cargo")
Rel(suite, geo, "Links", "Cargo")
Rel(suite, sec, "Links", "Cargo")
Rel(suite, ai, "Links", "Cargo")
```
