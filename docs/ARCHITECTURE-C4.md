# Architecture diagrams — C4 + Mermaid / 系統架構圖 (hh-c4-v1)

Marker: `hh-c4-v1`. Part of hh-spec-v5; adopted at each project's next
revamp (checker `c4:*` WARN during the migration window, never flag-day).

## Why / 目的
One notation for humans and AI agents to understand a repo fast:
the C4 model (Context / Container / Component / Code) written as
Mermaid diagrams-as-code inside `ARCHITECTURE.md`, rendered natively
by GitHub. No CDN, no image binary as the only source, diff-reviewable.

## Required levels / 必備層級
- **L1 System Context (required)**: the system as one box, person
  roles, external systems. Audience: everyone.
- **L2 Container (required)**: separately runnable/deployable units
  (Rust binary, web UI, MCP stdio server, database/file store,
  systemd socket) and how they communicate.
- **L3 Component (flagship / complex only)**: crates/modules inside
  one container (e.g. gateway, multi-crate workspace, >~5 modules).
- **L4 Code**: never hand-drawn; use module map / `cargo doc` /
  generated graphs on demand.
- Optional: Deployment (systemd socket, Tailscale boundary) and
  Dynamic (one critical flow, e.g. AI ask / auth) diagrams.

## Notation / 記法
- Mermaid `C4Context` / `C4Container` / `C4Component` fenced blocks
  in `ARCHITECTURE.md`. If a renderer lacks C4 support, a Mermaid
  `flowchart` with the same semantics (Person / System / Container /
  External + boundary) is an acceptable fallback — record it.
- Elements: `Person` = role only (never a real person's data),
  `System`, `Container`, `Component`, `System_Ext` for external
  systems (official APIs, local Ollama, GitHub CI).
- `System_Boundary` = trust boundary; draw what is inside vs outside.
- Every `Rel` label states purpose + protocol, e.g.
  `Rel(user, api, "Query", "HTTP 127.0.0.1")`, MCP = `stdio`.
- Rust mapping: workspace crate = Component, binary = Container,
  `src/` module = Component, env file (mode 600) = ContainerDb/file,
  systemd socket = Deployment element.

## Safety / 資安
- No secrets, tokens, auth keys, personal/confidential data, or
  private network topology beyond the public bind address.
- Unknown dependency or unverified flow = label `cannot_judge`;
  a diagram is documentation, never proof of security.
- `cannot_judge` never means safe.

## Maintenance / 維護
- Architecture change (new container / external system / API /
  trust boundary) updates the diagram in the same commit.
- Checker: `scripts/check_unified_spec.py` `c4:context`,
  `c4:container`, `c4:guide` (recommended/WARN in window).

## Templates / 範本 (copy into ARCHITECTURE.md, replace placeholders)

```mermaid
C4Context
title System Context — <project>
Person(user, "使用者 User", "role")
System(sys, "<project>", "what it does")
System_Ext(ext, "External system", "official API / local model")
Rel(user, sys, "Uses", "HTTP 127.0.0.1")
Rel(sys, ext, "Reads", "HTTPS")
```

```mermaid
C4Container
title Container — <project>
Person(user, "使用者 User", "role")
System_Boundary(b, "<project> (127.0.0.1)") {
  Container(web, "Web UI", "HTML/JS, no CDN", "six-language, day/night")
  Container(api, "Service", "Rust axum + mimalloc", "API + AI gate")
  ContainerDb(files, "Local files", "env mode 600", "config, no secrets in repo")
}
System_Ext(ollama, "Ollama (local)", "qwen3.5:0.8b think:false")
Rel(user, web, "Uses", "HTTP")
Rel(web, api, "Calls", "JSON API")
Rel(api, files, "Reads", "local file")
Rel(api, ollama, "Local inference", "HTTP localhost")
```

Creator: HHHuang. License: MIT.
