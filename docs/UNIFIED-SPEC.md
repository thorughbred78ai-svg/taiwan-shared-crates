# 統一規格 hh-spec-v2 / Unified Spec for the HHHuang Public MIT Suite

Creator: HHHuang. License: MIT. Version: `hh-spec-v2 (2026-12-31; v1 markers accepted).
Canonical home: `taiwan-shared-crates` (this file + `spec/` + `scripts/`).
Adoption template: `taiwan-rust-service-template`. Reference implementations:
`taiwan-geosecure`, `taiwan-water-hub`, `taiwan-gis-ai`, `taiwan-gov-data-mcp`.

## Why / 目的

56+ repos revamped by hand drift and get missed （漏改）. One spec + one
machine checker + CI gate replaces per-repo manual audits: adopt once by
copying snippets/scripts/workflow, then every push proves compliance.
This saves quota (no re-reading every repo) and makes gaps listable in
seconds: `for d in ~/projects/*/; do check_unified_spec.py "$d"; done`.

## Applicability / 適用分類

| kind | examples | web UI checks | AI backend |
|---|---|---|---|
| web-rust | geosecure, water-hub, most services | required | endpoints required |
| web-static | Sewage, water-service, reclamation | required | card probes status; failure = `cannot_judge` |
| rust-cli/mcp | gov-data-mcp, health-watch | N/A (record exception) | per-tool evidence |
| docs/other | Pages index, template docs | as applicable | N/A |

Permanent exceptions go in the repo's `docs/SPEC-EXCEPTIONS.md` with a
reason (e.g. no web UI, foreign remote, pinned vendor file). An exception
is explicit; silence is a miss.

## Required / 必備項目

1. **Governance docs**: `AGENTS.md`, `llms.txt`, `ARCHITECTURE.md`,
   `CONTRIBUTING.md`, `ROADMAP.md`, `LICENSE` (MIT), `SECURITY.md`,
   `README.md` (zh-TW + English first screen), `README.ja/ko/fr/de.md`
   (summary stubs allowed, labelled as such — never claim full translation).
2. **Compliance file**: `docs/SPEC-COMPLIANCE.md` stating spec version,
   kind, what is implemented, known limits (legacy
   `docs/FLAGSHIP-PARITY.md` accepted during migration).
3. **Theme** (`hh-theme-v1`, see `docs/UI-THEME.md`): Primer tokens +
   Linear type/radius, day/night toggle, `localStorage["hhhuang-theme"]`,
   follows system until the user chooses, no CDN, additive only — the
   original layout and operations must not change. Map tiles/canvas/
   status colours keep their colours; never claim full-page dark.
4. **i18n** (`hh-i18n-v2`, supersedes v1): unified six-language UI layer zh-TW/en/ja/ko/fr/de translating visible UI text (not only AI card / main copy); legacy zh/en and partial i18n6 selectors are hidden/synced; untranslated proper nouns or upstream data may remain original or English fallback and must be labelled; cannot_judge never means safe
   (`?lang=` + `localStorage["hhhuang-lang6"]`). Partial translation is
   allowed only when labelled in-page; untranslated text stays zh-TW/en.
5. **AI card** (`hh-ai-v1`): local-AI status card with start/stop/refresh.
   Start/stop toggles only this service's AI gate — never the shared
   Ollama daemon. Local model first; confidence < 0.80 or complex tasks
   may consider cloud; confidential/personal/unknown-sensitivity data
   never escalates; no cloud key = `cannot_judge`, never fabricated;
   high risk requires human confirmation; AI output needs expert final
   judgement. Load/temperature guard: >=85C smaller model + cloud off,
   >=90C inference deferred + no cloud escalation; unreadable
   load/temperature = `cannot_judge`, never "idle/safe".
6. **Evidence labels**: `observed / satellite / model / registry /
   statistics / cannot_judge` on data outputs; `cannot_judge` never
   means safe/good/zero. PMTiles/GeoParquet/STAC only where real geometry
   exists — otherwise `cannot_judge`, never an empty/fabricated file.
7. **Header rules**: no header logo; page title/h1/header must not contain
   「水務局」「桃園市政府」「桃園市」 (body content and data-source
   attribution are content, not header, and stay).
8. **CI**: `ci.yml`, RustSec `audit.yml` (Rust repos), and
   `spec-check.yml` running `scripts/check_unified_spec.py .`
   (stdlib only, 5-minute timeout). Recommended: SBOM + OpenSSF
   Scorecard workflows, `docs/screenshot.png` (real capture only),
   offline behaviour documented in README.

## Adoption / 套用步驟（每套約 10 分鐘，多為複製）

1. Copy from template: `scripts/check_unified_spec.py`,
   `.github/workflows/spec-check.yml`; snippets from
   `taiwan-shared-crates/spec/snippets/` (theme / i18n / AI card).
2. Paste snippets additively; do not restructure the existing page.
3. Write `docs/SPEC-COMPLIANCE.md` (+ `SPEC-EXCEPTIONS.md` if needed).
4. Run the checker locally; fix FAILs or record exceptions. Build/test
   sequentially at low parallelism (temperature guard applies to us too:
   pause builds >=85C). Screenshot after visible changes.
5. Commit/push only after Frank confirms; exclude `.bak`, pinned vendor
   files and other pre-existing dirty files unless he decides otherwise.

## Versioning / 版本

Markers in pages (`hh-theme-v1`, `hh-i18n-v2` (v1 accepted during migration), `hh-ai-v1`, `hh-spec-v1`)
identify the adopted revision. The checker also accepts legacy
equivalents (`themeToggle`, `/api/ai/status`, six-lang option values) so
already-revamped repos are not false-flagged. Bump to `hh-spec-v2` only
with a checker update + migration note here; repos migrate at their next
revamp, not in a flag-day rewrite.

## hh-spec-v2 — international rules first / 國際規則為主 (2026-12-31)

Frank directive: international standards are the canon; hh-spec only maps
them to this suite, it does not invent parallel rules.

| area | international standard | suite mapping |
|---|---|---|
| supply-chain security | OpenSSF Scorecard + Best Practices | scorecard.yml; SECURITY.md |
| build provenance | SLSA | provenance/cosign on release; never claim a level not met |
| SBOM / licence | SPDX | SPDX SBOM workflow; MIT + SPDX id in Cargo.toml |
| geospatial | OGC (API Features/STAC/GeoParquet/3D Tiles) | conformance_claimed:false until official validator passes |
| accessibility | WCAG 2.2 AA (target) | documented target, not a conformance claim |
| versioning | SemVer + Keep a Changelog | CHANGELOG.md; release-plz |
| AI governance | TW gov GenAI guidelines (2023-08-31) | expert final judgement; confidential never to cloud |

New in v2 (checker: WARN during migration window, not FAIL):
- **Deploy check** `scripts/deploy_check.py`: binary freshness (binary newer
  than src/Cargo.toml — prevents 未重建 misses), health/version endpoint,
  CPU temp <90C (unreadable = cannot_judge). Run after every revamp:
  build (low parallelism, pause >=85C) -> restart -> deploy_check -> screenshot.
- **Version visible**: health/UI shows version so stale binaries are obvious.
- **Screenshot automation**: real headless capture after visible changes;
  never fabricated; missing data = labelled, not faked.
- **Anti-churn**: spec version freeze between batch windows; repos migrate
  at their next revamp (no flag-day); backward compatible markers (v1
  accepted by v2 checker); exceptions explicit in SPEC-EXCEPTIONS.md;
  `scripts/migrate_spec.py` dry-run-first automated migration, no overwrites.

## hh-spec-v3 — verification gate, vulnerability scan, low-cost analysis/visual (2026-12-31)

Frank directive: next version bundles verification into every revamp, adopts
the low-cost strengths of AquaScope (analysis), Mini Taiwan (visual),
tileserver-rs / fastgeoapi (serve OGC/PMTiles/GeoParquet in place) and
deck.gl/Cesium only where GPU/3D is truly needed. Anti-churn still applies:
v1/v2 markers accepted, repos migrate at their next revamp, v3-only gaps are
WARN during the migration window — no flag-day rewrite of 56 repos.

1. **Verification gate** `scripts/verify_project.py` (sequential, stdlib,
   per-step timeouts, CPU guard pause >=85C / abort >=90C, unreadable =
   cannot_judge): spec-check -> secret-pattern scan (values never printed)
   -> RustSec `cargo audit` (offline DB, stale labelled) -> optional
   `cargo test` (CARGO_BUILD_JOBS=2) -> optional `deploy_check.py --port`
   (binary freshness + socket + health). After visible changes also:
   Playwright computed-style day/night check + real screenshot, never
   fabricated. A revamp is not done until the gate passes or each FAIL is
   recorded as an explicit exception.
2. **Vulnerability scan**: RustSec + Dependabot (Renovate stays disabled),
   OpenSSF Scorecard, SPDX SBOM, SLSA/cosign on release without claiming
   unmet levels; secret scan before every commit/push.
3. **Analysis (low cost)**: unified collector/schema, evidence labels
   (observed/satellite/model/registry/statistics/mixed/cannot_judge),
   reproducible pipelines only on real data; missing source = cannot_judge.
4. **Visual (low cost)**: situation-dashboard convergence, MapLibre +
   PMTiles/GeoParquet served in place (no second copy, no tile server to
   operate), inline SVG/canvas sparklines by default, no CDN, no heavy
   dependencies; deck.gl/Cesium lazy-loaded only for proven GPU/3D need.
5. **AI default**: local `qwen3.5:0.8b` with `think:false`, concurrency 1,
   in every tier (busy only tightens timeout and turns cloud off);
   confidence <0.80 or complex may consider cloud; confidential/personal/
   unknown never escalates; >=85C cloud off, >=90C defer; `qwen3.5:2b`
   only by explicit operator choice for a named task.

## hh-spec-v4 — SWMM, Taiwan-wide, source catalog, analysis/visual (2026-12-31)

Frank directive: start v4 bundling the low-cost strengths already assessed
(SWMM interop, MRRpy/FloodGuard analysis concepts, hk-open-data/dutch-data/
living-montreal source-catalog patterns) and expand Taoyuan-only scope to
all Taiwan. Anti-churn still applies: v1-v3 markers accepted, repos migrate
at their next revamp, v4-only gaps WARN during the window.

1. **SWMM interop** (storm-sewer-analyzer first): export EPA SWMM `.inp`
   from real section rows (junctions/outfall/conduits/xsections/DWF) and
   structurally validate `.inp` before an external engine run. Missing
   station/invert/ground/shape/Manning n = 422 `cannot_judge`, never
   fabricated defaults. No engine is bundled; simulation results are
   `cannot_judge` until run externally (EPA SWMM/PySWMM/swmm_api) and read
   back for comparison. Reference MIT projects are concept/reference only
   until licence+attribution are checked (docs/SOURCE-CATALOG.md).
2. **Taiwan-wide coverage**: county-by-county source inventory first; all
   22 counties listed, zero points / no keyless source = `cannot_judge`
   (never safe/normal). Pattern: `GET /api/coverage/taiwan` counting real
   runtime points per county/category.
3. **Source catalog** `tw-source-catalog/1`: every source declares
   publisher/licence/coverage/evidence/freshness/key_required/
   cannot_judge_when; validated by `scripts/check_source_catalog.py`.
4. **Analysis/visual (low cost)**: MRRpy-style rainfall-runoff/HAND and
   FloodGuard-style transparent risk score/safe-route only on real data,
   labelled model/heuristic, never an official warning; inline SVG
   longitudinal profile/sparklines, MapLibre+PMTiles in place, no CDN.
5. AI default and verification gate unchanged from v3
   (qwen3.5:0.8b think:false, concurrency 1, >=85C downshift, >=90C defer,
   confidential never escalates; verify_project.py gate + RustSec).

## hh-spec-v5 — personal data protection / 個資防護 (2026-12-31)

Frank directive: after the 2026-12 MyData incident (authentication bypass
+ low-volume, long-duration API scraping; single-tool source scans and
penetration tests missed the flaw), personal-data protection becomes a
standing revamp item for every project. Full checklist:
`docs/PERSONAL-DATA-PROTECTION.md` (marker `hh-pii-v1`). Anti-churn still
applies: v1-v4 markers accepted, repos migrate at their next revamp,
v5-only gaps are WARN during the migration window.

1. **Collect nothing by default**: data inventory in `docs/PRIVACY.md`
   (fields/purpose/source/retention/deletion), minimisation, purpose
   limitation; unknown retention = `cannot_judge`.
2. **Zero-trust API**: authn + object-level authz per request (no
   BOLA/IDOR), deny by default, never trust client identity fields,
   short-lived tokens with rotation/revocation, mTLS or signed
   service-to-service, fail closed (503 `cannot_judge`) when keys are
   unconfigured, bind `127.0.0.1` by default.
3. **Rate limit + anomaly**: per-identity/IP/endpoint quotas, bulk
   export caps, cumulative distinct-record alerts against low-and-slow
   scraping, endpoint/key kill switch.
4. **DLP at every egress**: scan/redact before logs, AI prompts,
   exports, errors and commits (`ai-guardrails` + `scripts/check_pii.py`,
   values never printed); mask UI/logs; hash-only lookup (breach.tw
   pattern); TLS/at-rest encryption; keys env mode 600; confidential/
   personal/unknown never escalates to cloud AI.
5. **Audit + multi-tool scan**: hash-chained access audit without raw
   personal data; verification gate gains a PII-scan step. RustSec +
   secret/PII scan + SAST/penetration/AI review complement each other;
   one clean scan never proves safe.
6. **Incident response**: disable endpoint/key first, preserve audit,
   assess cumulative scope, rotate, notify per law; never publish
   affected identifiers; synthetic labelled examples only.
   Reference MIT projects are concept only (breach.tw, lumen-argus,
   pii-veil, llm-redaction-gateway); external-API DLP that requires
   sending personal data out for scanning is excluded.

7. **VPN / private-network access (hh-vpn-v1)**: remote access via a
   WireGuard-based mesh (existing Tailscale, client BSD-3 not MIT;
   self-hosted Headscale/NetBird only after licence review; MIT VPN
   managers/wrappers concept only), never embedded per app. Bind
   `127.0.0.1` default, no public exposure of admin/personal-data
   endpoints, tailnet ACLs least-privilege per device/user/port, VPN
   membership != authorization (authn + object-level authz still apply),
   device approval, MFA/SSO where available, key expiry/rotation/
   revocation, auth keys never in repos/chat, exit-node/subnet-router
   off by default, audit metadata only; unverified ACL = `cannot_judge`.

8. **Architecture diagrams (hh-c4-v1)**: C4 model + Mermaid
   diagrams-as-code in `ARCHITECTURE.md` (GitHub-native rendering,
   no CDN, no image-only source). L1 Context + L2 Container required
   at next revamp; L3 Component for flagship/complex (multi-crate,
   gateway); L4 Code never hand-drawn (module map / generated).
   Person = role only, `System_Boundary` = trust boundary, external
   systems explicit, every relation labelled purpose + protocol
   (HTTP localhost / HTTPS / MCP stdio). No secrets, personal data
   or private topology in diagrams; unknown dependency =
   `cannot_judge`; a diagram never proves security. Architecture
   changes update the diagram in the same commit. Guide + templates:
   `docs/ARCHITECTURE-C4.md`; checker `c4:*` WARN in migration window.

9. **Model benchmark validation (hh-benchmark-v1)**: every model —
   ML/AI, engineering/simulation, heuristic/scoring — must find a
   benchmark to validate against before release (existing models at
   next revamp; checker `benchmark:*` WARN in migration window).
   Search order: official/standard test cases or reference engines,
   licensed public datasets (pinned version + retrieval date),
   expert-labelled local evaluation set, synthetic holdout last and
   labelled weakest. Record per model in `docs/BENCHMARK.md` or
   `docs/MODEL-CARD.md`: benchmark source/licence/attribution, n and
   distribution, split + leakage check, metrics with predefined
   acceptance threshold and baseline, reproducibility command/seed/
   date, limits and `cannot_judge` conditions. No benchmark found
   after a recorded search = `cannot_judge`/unvalidated, label
   visible, no accuracy/safety claim. Synthetic holdout != real-world
   validation; vendor scores != task validation; benchmark pass !=
   certification or engineer sign-off. Non-MIT benchmark data is
   reference-only, never redistributed; no personal/confidential
   data in benchmark sets. Re-run on model/parameter/prompt/threshold
   change. Projects with no model declare `benchmark: n/a — no model`
   in `docs/SPEC-COMPLIANCE.md`; silence = missed revamp. Guide +
   record template: `docs/MODEL-BENCHMARK.md`. Performance benchmarks
   (latency/RSS) never substitute for model-validity validation.


10. Licence (hh-license-v1, 2027-01-02): new projects default to dual
    licence MIT OR Apache-2.0 — `LICENSE` (MIT) + `LICENSE-APACHE`
    (Apache-2.0 full text), Cargo.toml/package.json
    `license = "MIT OR Apache-2.0"`, README badge/section, CITATION.cff /
    codemeta.json / .zenodo.json / SBOM / AUDIT synced, CONTRIBUTING
    contribution-licensing clause (contributions dual-licensed).
    Upstream-licensed exceptions keep their own licence and are labelled
    per project, never relabelled: AGPL-3.0-only zh-TW apps (5) stay
    AGPL-3.0-only; forks keep upstream licence. GitHub licence detection
    may still display MIT (LICENSE precedence) — repo files and metadata
    are authoritative. Checker `license:dual` WARN in migration window.
