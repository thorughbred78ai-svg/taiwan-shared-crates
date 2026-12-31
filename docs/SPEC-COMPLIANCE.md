# Spec compliance — taiwan-shared-crates

- Spec: `hh-spec-v2 (v1 accepted)` (canonical home; see `docs/UNIFIED-SPEC.md`)
- Kind: rust-cli/mcp (shared crates; no web UI — UI checks N/A)
- Checker: `scripts/check_unified_spec.py` + CI `spec-check.yml`
- Snippets/manifest: `spec/snippets/`, `spec/hh-spec-v2 (v1 accepted).json`
- Limits: cannot_judge never means safe; AI crates are routing/guardrail
  logic, not a hosted model; screen confirmation by Frank pending.
Creator: HHHuang. License: MIT.
- v2: international-first mapping, deploy_check.py, migration window (new items WARN).
- A11y target: WCAG 2.2 AA (documented target, not a conformance claim).

Golden data: see docs/GOLDEN-DATA.md; run scripts/validate_golden.py.
- hh-spec-v4 adopted: spec/hh-spec-v4.json; source catalog docs/SOURCE-CATALOG.md; SWMM/Taiwan-wide patterns per UNIFIED-SPEC v4.
- hh-spec-v5 adopted: personal data protection (hh-pii-v1), docs/PERSONAL-DATA-PROTECTION.md, spec/hh-spec-v5.json, scripts/check_pii.py in verification gate.
- hh-c4-v1 adopted: C4 + Mermaid architecture diagrams (docs/ARCHITECTURE-C4.md; L1 Context + L2 Container in ARCHITECTURE.md; checker c4:* WARN in migration window).
- hh-benchmark-v1 adopted: every model needs a benchmark record (docs/MODEL-BENCHMARK.md); current record: ai-guardrails evaluation set (original synthetic cases, MIT, source in the ai-guardrails crate) metric pass rate 17/17, not real-world validation; no benchmark = cannot_judge, never an accuracy/safety claim; checker benchmark:* WARN in migration window.
