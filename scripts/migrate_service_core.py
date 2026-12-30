#!/usr/bin/env python3
"""Migrate standard Taiwan Rust axum services to local `service-core`.

Replaces repeated:
  - direct `mimalloc` dependency + `#[global_allocator]` boilerplate
  - `LAST_ACTIVITY` / `idle_now_secs` / `track_activity` / `spawn_idle_exit` / `make_listener`
  - ad-hoc `BIND_ADDR` / `PORT` lookup in `main()`

Dry-run by default unless `--apply` is passed.
"""

import argparse
import os
import re
import sys

PROJECTS_DIR = "/home/thoroughbred78/projects"
SERVICE_CORE_REL = "../taiwan-shared-crates/crates/service-core"

BOILERPLATE_RE = re.compile(
    r"(?://\s*systemd socket activation[^\n]*\n)?"
    r"static LAST_ACTIVITY:.*?async fn make_listener\([^)]*\)\s*->\s*std::io::Result<tokio::net::TcpListener>\s*\{.*?\n\}\n",
    re.S,
)

MIMALLOC_DECL_RE = re.compile(
    r'#\[cfg\(feature = "mimalloc"\)\]\s*#\[global_allocator\]\s*static GLOBAL:\s*mimalloc::MiMalloc\s*=\s*mimalloc::MiMalloc;',
    re.S,
)

ADDR_RE = re.compile(
    r'let addr = std::env::var\("BIND_ADDR"\)\.unwrap_or_else\(\|_\| format!\("127\.0\.0\.1:\{\}", std::env::var\("PORT"\)\.ok\(\)\.and_then\(\|v\| v\.parse::<u16>\(\)\.ok\(\)\)\.unwrap_or\((\d+)\)\)\);'
)

ADDR_PORT_VAR_RE = re.compile(
    r'let addr = std::env::var\("BIND_ADDR"\)\.unwrap_or_else\(\|_\| format!\("127\.0\.0\.1:\{port\}"\)\);'
)

LISTEN_BLOCK_RE = re.compile(
    r'let listener = match make_listener\(&addr\)\.await \{.*?\};\n',
    re.S,
)

SERVE_RE = re.compile(
    r'\s*spawn_idle_exit\([^)]*\);\s*let app = app\.layer\(axum::middleware::from_fn\(track_activity\)\);\s*if let Err\(e\) = axum::serve\(listener, app\)\.await \{([^}]+)\}',
    re.S,
)

TRACK_LAYER_RE = re.compile(
    r'\.layer\(axum::middleware::from_fn\(track_activity\)\)'
)

SPAWN_IDLE_CALL_RE = re.compile(
    r'(?m)^\s*spawn_idle_exit\([^)]*\);\s*\n'
)

AXUM_SERVE_RE = re.compile(
    r'if let Err\(e\) = axum::serve\(listener, app\)\.await \{([^}]+)\}'
)


def transform_cargo(text: str) -> tuple[str, list[str]]:
    notes = []
    if "service-core" in text:
        return text, ["Cargo.toml already references service-core"]

    # Switch mimalloc feature to forward to service-core/mimalloc
    new_text, n = re.subn(
        r'(?m)^mimalloc\s*=\s*\["dep:mimalloc"\]\s*$',
        'mimalloc = ["service-core/mimalloc"]',
        text,
    )
    if n:
        notes.append("forwarded feature mimalloc -> service-core/mimalloc")
    else:
        return text, ["SKIP: unexpected [features] mimalloc layout"]

    # Remove direct mimalloc dependency line
    new_text, n = re.subn(
        r'(?m)^mimalloc\s*=\s*\{[^}]*\}\s*\n',
        "",
        new_text,
    )
    if n:
        notes.append("removed direct mimalloc dependency")

    # Insert service-core path dependency under [dependencies]
    dep_line = f'service-core = {{ path = "{SERVICE_CORE_REL}", features = ["runtime"] }}\n'
    new_text, n = re.subn(
        r"(?m)^\[dependencies\]\s*\n",
        f"[dependencies]\n{dep_line}",
        new_text,
        count=1,
    )
    if n:
        notes.append("added service-core dependency")
    else:
        return text, ["SKIP: missing [dependencies]"]

    return new_text, notes


def transform_main(text: str) -> tuple[str, list[str]]:
    notes = []
    if "service_core::" in text:
        return text, ["src/main.rs already uses service_core"]

    new_text, n = MIMALLOC_DECL_RE.subn(
        '#[cfg(feature = "mimalloc")]\nservice_core::define_global_allocator!();',
        text,
    )
    if n:
        notes.append("replaced mimalloc global_allocator with macro")
    else:
        return text, ["SKIP: mimalloc decl pattern not matched"]

    new_text, n = BOILERPLATE_RE.subn("", new_text, count=1)
    if n:
        notes.append("removed socket-activation + idle-exit boilerplate")
    else:
        return text, ["SKIP: socket-activation boilerplate not matched"]

    new_text, n = ADDR_RE.subn(
        r"let addr = service_core::bind_from_env(\1);",
        new_text,
        count=1,
    )
    if n:
        notes.append("replaced BIND_ADDR/PORT parsing with bind_from_env")
    else:
        new_text, n = ADDR_PORT_VAR_RE.subn(
            'let addr = service_core::resolve_bind(std::env::var("BIND_ADDR").ok().as_deref(), None, port);',
            new_text,
            count=1,
        )
        if n:
            notes.append("replaced BIND_ADDR/{port} lookup with resolve_bind")
        else:
            return text, ["SKIP: BIND_ADDR/PORT pattern not matched"]

    new_text, n = LISTEN_BLOCK_RE.subn(
        "let listener = match service_core::runtime::make_listener(&addr).await {\n"
        "        Ok(v) => v,\n"
        '        Err(e) => { eprintln!("error: cannot bind {addr}: {e} (address already in use or invalid; set PORT or BIND_ADDR to a free address)"); std::process::exit(1); }\n'
        "    };\n",
        new_text,
        count=1,
    )
    if n:
        notes.append("wired service_core::runtime::make_listener")
    else:
        return text, ["SKIP: make_listener call site not matched"]

    def _serve_repl(m: re.Match) -> str:
        err_body = m.group(1).strip()
        return (
            "\n    let activity = std::sync::Arc::new(service_core::Activity::new());\n"
            "    let idle_secs = service_core::idle_secs_from_env();\n"
            "    let app = service_core::runtime::with_activity_tracking(app, activity.clone());\n"
            "    if let Err(e) = axum::serve(listener, app)\n"
            "        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))\n"
            f"        .await {{ {err_body} }}"
        )

    new_text, n = SERVE_RE.subn(_serve_repl, new_text, count=1)
    if n:
        notes.append("wired with_activity_tracking + graceful shutdown_signal")
    else:
        t_text, nt = TRACK_LAYER_RE.subn("", new_text)
        t_text, ni = SPAWN_IDLE_CALL_RE.subn("", t_text, count=1)

        def _serve_only_repl(m: re.Match) -> str:
            err_body = m.group(1).strip()
            return (
                "let activity = std::sync::Arc::new(service_core::Activity::new());\n"
                "    let idle_secs = service_core::idle_secs_from_env();\n"
                "    let app = service_core::runtime::with_activity_tracking(app, activity.clone());\n"
                "    if let Err(e) = axum::serve(listener, app)\n"
                "        .with_graceful_shutdown(service_core::runtime::shutdown_signal(activity, idle_secs))\n"
                f"        .await {{ {err_body} }}"
            )

        t_text, ns = AXUM_SERVE_RE.subn(_serve_only_repl, t_text, count=1)
        if nt and ni and ns:
            new_text = t_text
            notes.append("replaced split track_activity + spawn_idle_exit with graceful shutdown")
        else:
            return text, ["SKIP: serve/idle_exit block not matched"]

    return new_text, notes


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("repos", nargs="+", help="Repo directory names under /home/thoroughbred78/projects")
    ap.add_argument("--apply", action="store_true", help="Write changes (default is dry-run)")
    args = ap.parse_args()

    rc = 0
    for name in args.repos:
        rdir = os.path.join(PROJECTS_DIR, name)
        cargo_p = os.path.join(rdir, "Cargo.toml")
        main_p = os.path.join(rdir, "src", "main.rs")
        if not (os.path.isfile(cargo_p) and os.path.isfile(main_p)):
            print(f"[{name}] SKIP: missing Cargo.toml or src/main.rs")
            rc = 1
            continue

        with open(cargo_p, encoding="utf-8") as f:
            old_cargo = f.read()
        with open(main_p, encoding="utf-8") as f:
            old_main = f.read()

        new_cargo, c_notes = transform_cargo(old_cargo)
        new_main, m_notes = transform_main(old_main)

        skipped = any(n.startswith("SKIP:") for n in c_notes + m_notes)
        print(f"[{name}]")
        for n in c_notes + m_notes:
            print(f"  - {n}")
        if skipped:
            rc = 1
            continue

        if args.apply:
            if new_cargo != old_cargo:
                with open(cargo_p, "w", encoding="utf-8") as f:
                    f.write(new_cargo)
            if new_main != old_main:
                with open(main_p, "w", encoding="utf-8") as f:
                    f.write(new_main)
            print("  -> APPLIED")
        else:
            print("  -> DRY-RUN (pass --apply to write)")
    return rc


if __name__ == "__main__":
    sys.exit(main())
