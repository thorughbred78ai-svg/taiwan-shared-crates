#!/usr/bin/env python3
"""Delegate duplicated pure data helpers to local `tw-data-utils`.

Matches top-level `fn <name>(...) -> ... { ... }` blocks by brace balance
and replaces only their bodies with 1-line delegations so call sites stay
unchanged and existing unit tests verify exact equivalence.

Dry-run by default unless `--apply` is passed.
"""

import argparse
import os
import re
import sys

PROJECTS_DIR = "/home/thoroughbred78/projects"
DATA_UTILS_REL = "../taiwan-shared-crates/crates/tw-data-utils"
SKIP_REPOS = {
    "taiwan-geosecure",
    "taiwan-rust-service-template",
    "taoyuan-inspection-termux",
    "taiwan-gov-data-mcp",
}

TARGETS = [
    ("csv_escape", re.compile(r"^fn csv_escape\(([a-z]+): &str\) -> String\s*\{"), lambda m: f"tw_data_utils::csv_escape({m.group(1)})"),
    ("parse_csv", re.compile(r"^fn parse_csv\(([a-z]+): &str\) -> Vec<Vec<String>>\s*\{"), lambda m: f"tw_data_utils::parse_csv({m.group(1)})"),
    ("url_encode", re.compile(r"^fn url_encode\(([a-z]+): &str\) -> String\s*\{"), lambda m: f"tw_data_utils::url_encode({m.group(1)})"),
    ("xml_escape", re.compile(r"^fn xml_escape\(([a-z]+): &str\) -> String\s*\{"), lambda m: f"tw_data_utils::xml_escape({m.group(1)})"),
    (
        "days_from_civil",
        re.compile(r"^fn days_from_civil\((\w+): i64,\s*(\w+): (u32|i64),\s*(\w+): (u32|i64)\) -> i64\s*\{"),
        lambda m: (
            f"tw_data_utils::days_from_civil({m.group(1)}, "
            f"{m.group(2)}{' as u32' if m.group(3) == 'i64' else ''}, "
            f"{m.group(4)}{' as u32' if m.group(5) == 'i64' else ''})"
        ),
    ),
    (
        "civil_from_days",
        re.compile(r"^fn civil_from_days\((\w+): i64\) -> \(i64,\s*(u32|i64),\s*(u32|i64)\)\s*\{"),
        lambda m: (
            f"tw_data_utils::civil_from_days({m.group(1)})"
            if m.group(2) == "u32" and m.group(3) == "u32"
            else f"{{ let (y, m, d) = tw_data_utils::civil_from_days({m.group(1)}); (y, m as i64, d as i64) }}"
        ),
    ),
]


def find_fn_end(lines: list[str], start_idx: int) -> int | None:
    """Return exclusive end index of a brace-balanced function starting at start_idx.

    Skips simple string/char literals so braces inside quotes don't confuse depth.
    """
    depth = 0
    started = False
    for idx in range(start_idx, len(lines)):
        line = lines[idx]
        i = 0
        n = len(line)
        while i < n:
            ch = line[i]
            if ch == '/' and i + 1 < n and line[i + 1] == '/':
                break  # rest of line is comment
            if ch == '"':
                i += 1
                while i < n:
                    if line[i] == '\\':
                        i += 2
                        continue
                    if line[i] == '"':
                        break
                    i += 1
            elif ch == "'":
                # handle char literals like '{', '}', '\'', '\u{feff}'
                if i + 2 < n and line[i + 1] == '\\':
                    end_q = line.find("'", i + 2)
                    if end_q != -1:
                        i = end_q
                elif i + 2 < n and line[i + 2] == "'":
                    i += 2
            elif ch == '{':
                depth += 1
                started = True
            elif ch == '}':
                depth -= 1
                if started and depth == 0:
                    return idx + 1
            i += 1
    return None


def add_dep(cargo_path: str) -> None:
    txt = open(cargo_path, encoding="utf-8").read()
    if "tw-data-utils" in txt:
        return
    txt, n = re.subn(
        r"(?m)^\[dependencies\]\s*\n",
        f'[dependencies]\ntw-data-utils = {{ path = "{DATA_UTILS_REL}" }}\n',
        txt,
        count=1,
    )
    if n != 1:
        raise RuntimeError(f"missing [dependencies] in {cargo_path}")
    open(cargo_path, "w", encoding="utf-8").write(txt)


def process_file(fp: str, apply: bool) -> list[str]:
    lines = open(fp, encoding="utf-8").read().splitlines(True)
    changes = []
    # Process targets one at a time, re-scanning after each replacement
    for name, pat, body_fn in TARGETS:
        for i, line in enumerate(lines):
            m = pat.match(line)
            if not m:
                continue
            # Skip already-delegated functions
            if i + 1 < len(lines) and "tw_data_utils::" in lines[i + 1]:
                break
            if "tw_data_utils::" in line:
                break
            end = find_fn_end(lines, i)
            if end is None:
                continue
            # Check single-line or multi-line body cleanly
            header = line[: line.index("{") + 1].rstrip()
            expr = body_fn(m)
            # Safety: skip if function isn't a pure helper (e.g. references `self`, `await`, `Command`, or > 45 lines)
            body_text = "".join(lines[i:end])
            if (end - i) > 45 or ".await" in body_text or "Command::" in body_text or "static " in body_text:
                continue
            replacement = [f"{header}\n", f"    {expr}\n", "}\n"]
            lines = lines[:i] + replacement + lines[end:]
            changes.append(f"{name}(-{end - i - 3}L)")
            break
    if changes and apply:
        open(fp, "w", encoding="utf-8").write("".join(lines))
    return changes


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--apply", action="store_true")
    args = ap.parse_args()

    repos = sorted([
        d for d in os.listdir(PROJECTS_DIR)
        if d not in SKIP_REPOS and not d.startswith(".")
        and os.path.isdir(f"{PROJECTS_DIR}/{d}/.git")
        and os.path.isfile(f"{PROJECTS_DIR}/{d}/Cargo.toml")
        and os.path.isfile(f"{PROJECTS_DIR}/{d}/LICENSE")
        and "MIT" in open(f"{PROJECTS_DIR}/{d}/LICENSE", errors="ignore").read(2000)
    ])

    touched = []
    for r in repos:
        r_changes = []
        for rel in ("src/main.rs", "src/lib.rs"):
            fp = f"{PROJECTS_DIR}/{r}/{rel}"
            if os.path.isfile(fp):
                ch = process_file(fp, args.apply)
                if ch:
                    r_changes.extend(ch)
        if r_changes:
            if args.apply:
                add_dep(f"{PROJECTS_DIR}/{r}/Cargo.toml")
            touched.append((r, r_changes))
            print(f"{r}: {', '.join(r_changes)}")

    print(f"\nTOTAL: {len(touched)} repos {'APPLIED' if args.apply else 'DRY-RUN'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
