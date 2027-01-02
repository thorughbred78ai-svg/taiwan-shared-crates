#!/usr/bin/env python3
"""hh-spec-v5 unified-spec checker + hh-c4-v1 + hh-benchmark-v1 (v1-v4 markers accepted) (HHHuang public MIT suite).

Stdlib only, no network, no build: safe to run across all repos and in CI.
Usage: check_unified_spec.py [repo_dir] [--strict] [--json]
Exit 1 if any REQUIRED check fails (warnings too with --strict).
Legacy equivalents are accepted (themeToggle, /api/ai/status, six-lang
option values) so already-revamped repos are not false-flagged as missed;
new adoptions should use the hh-*-v1 markers from the canonical snippets.
"""
import json, os, re, sys

FORBIDDEN_HEADER = ["水務局", "桃園市政府", "桃園市"]
SIX = ["zh-TW", "en", "ja", "ko", "fr", "de"]

def read(p):
    try:
        with open(p, encoding="utf-8", errors="ignore") as f: return f.read()
    except OSError:
        return ""

def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    strict = "--strict" in sys.argv
    as_json = "--json" in sys.argv
    root = os.path.abspath(args[0] if args else ".")
    name = os.path.basename(root)
    has = lambda rel: os.path.exists(os.path.join(root, rel))
    is_rust = has("Cargo.toml")
    html_files = [r for r in ("src/index.html", "index.html", "static/index.html",
                              "public/index.html") if has(r)]
    is_web = bool(html_files)
    kind = ("web-rust" if is_web and is_rust else "web-static" if is_web
            else "rust-cli/mcp" if is_rust else "docs/other")
    html = "\n".join(read(os.path.join(root, r)) for r in html_files)
    src = ""
    for dp, _, fns in os.walk(os.path.join(root, "src")):
        for fn in fns:
            if fn.endswith(".rs"): src += read(os.path.join(dp, fn))
    docs = read(os.path.join(root, "README.md")) + read(os.path.join(root, "docs/FLAGSHIP-PARITY.md")) \
        + read(os.path.join(root, "docs/SPEC-COMPLIANCE.md")) + read(os.path.join(root, "docs/AI.md"))
    exceptions = read(os.path.join(root, "docs/SPEC-EXCEPTIONS.md"))
    results = []  # (level, id, ok, detail) level: required|recommended|na
    def req(cid, ok, detail=""): results.append(("required", cid, bool(ok), detail))
    def rec(cid, ok, detail=""): results.append(("recommended", cid, bool(ok), detail))
    def na(cid, why): results.append(("na", cid, True, why))

    # --- governance / AI-handoff docs (all kinds) ---
    for f in ("AGENTS.md", "llms.txt", "ARCHITECTURE.md", "CONTRIBUTING.md",
              "ROADMAP.md", "LICENSE", "SECURITY.md", "README.md"):
        req(f"doc:{f}", has(f))
    for lang in ("ja", "ko", "fr", "de"):
        req(f"readme:{lang}", has(f"README.{lang}.md"), "summary stub ok, labelled")
    # --- licence (hh-license-v1): dual MIT OR Apache-2.0, AGPL upstream exempt ---
    lic_meta = read(os.path.join(root, "Cargo.toml")) + read(os.path.join(root, "package.json"))
    lic_head = read(os.path.join(root, "LICENSE"))[:4000]
    agpl = "AGPL" in lic_head or "AFFERO" in lic_head.upper()
    if agpl:
        na("license:dual", "AGPL upstream exception, labelled per project")
    else:
        rec("license:dual", has("LICENSE-APACHE") and "MIT OR Apache-2.0" in lic_meta,
            "LICENSE + LICENSE-APACHE, metadata MIT OR Apache-2.0 (hh-license-v1)")
    req("spec:compliance-file",
        has("docs/SPEC-COMPLIANCE.md") or has("docs/FLAGSHIP-PARITY.md"),
        "docs/SPEC-COMPLIANCE.md (or legacy FLAGSHIP-PARITY.md)")
    # --- CI ---
    req("ci:ci.yml", has(".github/workflows/ci.yml"))
    req("ci:spec-check.yml", has(".github/workflows/spec-check.yml"),
        "copy from taiwan-rust-service-template")
    if is_rust:
        req("ci:audit.yml(RustSec)", has(".github/workflows/audit.yml"))
    else:
        na("ci:audit.yml(RustSec)", "not a Rust repo")
    rec("ci:sbom+scorecard", has(".github/workflows/sbom.yml")
        and has(".github/workflows/scorecard.yml"))
    # --- web UI: theme / i18n / AI card / header ---
    if is_web:
        req("ui:theme-day-night", "hh-theme-v1" in html or "themeToggle" in html,
            "Primer+Linear, localStorage, follows system until chosen")
        six_ok = "hh-i18n-v1" in html or all(
            re.search(r'(value|["\'])%s["\']' % l, html) for l in ("ja", "ko", "fr", "de"))
        req("ui:i18n-six-lang", six_ok, "zh-TW/en/ja/ko/fr/de, partial labelled")
        req("ui:ai-card", "hh-ai-v1" in html or "/api/ai/status" in html,
            "start/stop gate only, shared Ollama untouched")
        head = " ".join(re.findall(r"<(?:title|h1|header)[^>]*>(.*?)</(?:title|h1|header)>",
                                   html, re.S | re.I))
        bad = [w for w in FORBIDDEN_HEADER if w in head]
        req("ui:header-clean", not bad,
            ("forbidden in title/h1/header: " + ",".join(bad)) if bad
            else "no 水務局/桃園市政府/桃園市, no header logo")
        rec("ui:no-cdn", not re.search(r'(?:src|href)="https?://', html),
            "offline-capable; CDN use must be documented")
    else:
        for cid in ("ui:theme-day-night", "ui:i18n-six-lang", "ui:ai-card", "ui:header-clean"):
            na(cid, f"{kind}: no web UI (record in SPEC-EXCEPTIONS if permanent)")
    # --- AI backend / evidence / guards ---
    if is_rust and is_web:
        req("ai:endpoints", "/api/ai/status" in src + html or "ai_status" in src)
        req("ai:temp-load-guard", ("85" in src + docs and "90" in src + docs),
            ">=85C downshift, >=90C defer, no cloud escalation; unreadable=cannot_judge")
    elif is_web:
        req("ai:static-cannot-judge", "cannot_judge" in html + docs,
            "static page: AI card probes status, failure labelled cannot_judge")
    else:
        na("ai:endpoints", kind)
    req("evidence:labels", "cannot_judge" in html + src + docs,
        "observed/satellite/model/registry/statistics/cannot_judge; cannot_judge != safe")
    rec("offline:documented", "ffline" in docs or "離線" in docs + html)
    if is_web:
        rec("docs:screenshot", has("docs/screenshot.png"), "real capture, never fabricated")
    if exceptions:
        rec("spec:exceptions-recorded", True, "docs/SPEC-EXCEPTIONS.md present")


    # --- hh-spec-v2 international-first (recommended during migration window) ---
    rec("intl:openssf-scorecard", has(".github/workflows/scorecard.yml"), "OpenSSF Scorecard workflow")
    rec("intl:spdx-sbom", has(".github/workflows/sbom.yml") or "SPDX" in docs, "SPDX SBOM (SLSA provenance on release)")
    rec("intl:wcag22aa", "WCAG" in docs+html, "WCAG 2.2 AA target documented; not a conformance claim")
    rec("intl:semver-changelog", has("CHANGELOG.md"), "SemVer + Keep a Changelog")
    rec("deploy:check-script", has("scripts/deploy_check.py"), "binary-freshness + health/version + temp guard")
    rec("deploy:version-visible", "version" in (html+src).lower(), "version badge/health version visible")
    rec("spec:exceptions-or-none", True, "exceptions in docs/SPEC-EXCEPTIONS.md; silence = miss")
    # --- hh-spec-v5 personal data protection (recommended in window) ---
    privacy = read(os.path.join(root, "docs/PRIVACY.md"))
    pii_doc = read(os.path.join(root, "docs/PERSONAL-DATA-PROTECTION.md"))
    rec("pii:protection-doc", "hh-pii-v1" in pii_doc + privacy + docs,
        "docs/PERSONAL-DATA-PROTECTION.md (hh-pii-v1) at next revamp")
    rec("pii:privacy-inventory", bool(privacy),
        "docs/PRIVACY.md data inventory or collects-nothing statement")
    rec("pii:scanner", has("scripts/check_pii.py"),
        "PII scan in verification gate; values never printed")
    rec("pii:zero-trust-rate-limit",
        ("zero-trust" in (pii_doc + privacy + docs).lower()
         or "零信任" in pii_doc + privacy + docs),
        "zero-trust API + rate limit + cumulative anomaly + kill switch")
    # --- hh-c4-v1 architecture diagrams (recommended in window) ---
    arch = read(os.path.join(root, "ARCHITECTURE.md"))
    rec("c4:context", "C4Context" in arch,
        "C4 L1 Context Mermaid diagram in ARCHITECTURE.md at next revamp")
    rec("c4:container", "C4Container" in arch,
        "C4 L2 Container Mermaid diagram; L3 for flagship/complex")
    rec("c4:guide", has("docs/ARCHITECTURE-C4.md") or "hh-c4-v1" in arch,
        "docs/ARCHITECTURE-C4.md guide/templates (hh-c4-v1)")

    # --- hh-benchmark-v1 model benchmark validation (recommended in window) ---
    bench = (read(os.path.join(root, "docs/BENCHMARK.md"))
             + read(os.path.join(root, "docs/MODEL-CARD.md")))
    bench_record = bench + docs
    bench_na = "benchmark: n/a" in bench_record.lower()
    rec("benchmark:inventory",
        "hh-benchmark-v1" in bench_record or bench_na,
        "every model has a benchmark record (hh-benchmark-v1) or "
        "SPEC-COMPLIANCE declares 'benchmark: n/a - no model'")
    rec("benchmark:provenance-licence",
        bench_na or (("licen" in bench_record.lower() or "授權" in bench_record)
                     and ("source" in bench_record.lower() or "來源" in bench_record)),
        "benchmark source/publisher/licence/attribution/version pinned; "
        "non-MIT data reference-only")
    rec("benchmark:metrics-limits",
        bench_na or (any(w in bench_record.lower() for w in
                         ("accuracy", "f1", "precision", "recall", "mae",
                          "rmse", "metric", "準確率", "誤差", "指標"))
                     and "cannot_judge" in bench_record),
        "metrics + n/distribution + threshold + limits; no benchmark = "
        "cannot_judge, never an accuracy/safety claim")
    rec("benchmark:guide",
        has("docs/MODEL-BENCHMARK.md") or "hh-benchmark-v1" in bench_record,
        "docs/MODEL-BENCHMARK.md guide/record template (hh-benchmark-v1)")
    fails = [r for r in results if r[0] == "required" and not r[2]]
    warns = [r for r in results if r[0] == "recommended" and not r[2]]
    if as_json:
        print(json.dumps({"repo": name, "kind": kind, "spec": "hh-spec-v5",
                          "results": [dict(level=l, id=i, ok=o, detail=d)
                                      for l, i, o, d in results],
                          "required_fail": len(fails), "warnings": len(warns)},
                         ensure_ascii=False, indent=1))
    else:
        print(f"== {name} [{kind}] hh-spec-v5 (v1-v4 accepted)")
        for level, cid, ok, detail in results:
            mark = "N/A " if level == "na" else "PASS" if ok else \
                   "FAIL" if level == "required" else "WARN"
            print(f"  {mark} {cid}" + (f" — {detail}" if detail and (not ok or level == 'na') else ""))
        print(f"  -> required fail: {len(fails)}, warnings: {len(warns)}")
    return 1 if fails or (strict and warns) else 0

if __name__ == "__main__":
    sys.exit(main())
