#!/usr/bin/env python3
"""Switch local path dependencies on `taiwan-shared-crates` to a git tag.

Converts lines like:
  service-core = { path = "../taiwan-shared-crates/crates/service-core", features = ["runtime"] }
into:
  service-core = { git = "<url>", tag = "<tag>", features = ["runtime"] }

Preserves all remaining inline attributes (`features`, `default-features`, etc.).
Dry-run by default unless `--apply` is passed.
"""

import argparse
import os
import re
import sys

PROJECTS_DIR = "/home/thoroughbred78/projects"
DEFAULT_URL = "https://github.com/thorughbred78ai-svg/taiwan-shared-crates.git"
DEFAULT_TAG = "v0.1.0"
CRATES = ("service-core", "ogc-features", "security-gateway", "geotrust", "tw-data-utils")

PATH_DEP_RE = re.compile(
    r'^(?P<crate>' + "|".join(re.escape(c) for c in CRATES) + r')'
    r'(?P<eq>\s*=\s*\{\s*)'
    r'path\s*=\s*"\.\./taiwan-shared-crates/crates/(?P=crate)"'
    r'(?P<rest>[^}]*\})',
    re.M,
)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--url", default=DEFAULT_URL, help=f"Git repository URL (default: {DEFAULT_URL})")
    ap.add_argument("--tag", default=DEFAULT_TAG, help=f"Git tag to pin (default: {DEFAULT_TAG})")
    ap.add_argument("--apply", action="store_true", help="Write changes to Cargo.toml files")
    ap.add_argument("repos", nargs="*", help="Optional subset of repo names (default: all in projects dir)")
    args = ap.parse_args()

    candidates = args.repos or sorted(
        d for d in os.listdir(PROJECTS_DIR)
        if not d.startswith(".") and d != "taiwan-shared-crates"
        and os.path.isfile(os.path.join(PROJECTS_DIR, d, "Cargo.toml"))
    )

    touched_repos = 0
    total_deps = 0
    per_crate = {c: 0 for c in CRATES}

    for name in candidates:
        cargo_p = os.path.join(PROJECTS_DIR, name, "Cargo.toml")
        if not os.path.isfile(cargo_p):
            print(f"SKIP {name}: missing Cargo.toml")
            continue
        old = open(cargo_p, encoding="utf-8").read()
        found = []

        def _repl(m: re.Match) -> str:
            c = m.group("crate")
            found.append(c)
            per_crate[c] += 1
            return f'{c}{m.group("eq")}git = "{args.url}", tag = "{args.tag}"{m.group("rest")}'

        new = PATH_DEP_RE.sub(_repl, old)
        if not found:
            continue
        touched_repos += 1
        total_deps += len(found)
        print(f"{name:34s}: {', '.join(found)}")
        if args.apply and new != old:
            open(cargo_p, "w", encoding="utf-8").write(new)

    mode = "APPLIED" if args.apply else "DRY-RUN"
    print(f"\n[{mode}] {touched_repos} repos, {total_deps} deps -> {args.url} @ {args.tag}")
    print("By crate:", ", ".join(f"{k}={v}" for k, v in per_crate.items() if v))
    return 0


if __name__ == "__main__":
    sys.exit(main())
