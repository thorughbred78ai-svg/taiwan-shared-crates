# Spec compliance — taiwan-shared-crates

- Spec: `hh-spec-v1` (canonical home; see `docs/UNIFIED-SPEC.md`)
- Kind: rust-cli/mcp (shared crates; no web UI — UI checks N/A)
- Checker: `scripts/check_unified_spec.py` + CI `spec-check.yml`
- Snippets/manifest: `spec/snippets/`, `spec/hh-spec-v1.json`
- Limits: cannot_judge never means safe; AI crates are routing/guardrail
  logic, not a hosted model; screen confirmation by Frank pending.
Creator: HHHuang. License: MIT.
