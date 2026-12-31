# Local AI status / gate pattern (Batch C sync, 2026-12-31)

Creator: HHHuang. License: MIT.

Canonical implementation: `src/ai_status.rs` copied verbatim from the
flagship `taiwan-geosecure` into each axum consumer service (serde_json
only, no new dependencies). Endpoints per service:

- `GET /api/ai/status` — gate state, Ollama reachability (bare TCP probe,
  no inference, no cloud quota), /proc load, hwmon CPU temperature
  (by device name: coretemp Package / thinkpad CPU / acpitz).
- `POST /api/ai/start|stop` — toggles only that service's AI gate;
  the shared Ollama daemon is never started/stopped from a service page.
- `GET /api/evidence` — evidence classes
  (observed/satellite/model/registry/statistics/cannot_judge) and
  PMTiles status (`available` only where integrated, else cannot_judge).

Load/temperature policy: >=85C downshift (qwen3.5:0.8b, concurrency 1,
cloud escalation off); >=90C defer local inference and never escalate
to cloud; unreadable load/temperature is `cannot_judge`, never
idle/safe. Cloud escalation (flagships) only when confidence <0.80 or
complex and data is not confidential; no key configured = cannot_judge.
AI output needs expert final judgement; cannot_judge != safe.

Rollout: Batch A (water), Batch B (disaster/transport/livelihood),
Batch C (public works / GeoSecure foundation / other), 2026-12-31.
Theme pattern: docs/UI-THEME.md (hh-theme-v1).
