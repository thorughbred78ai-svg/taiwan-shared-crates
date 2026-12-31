# Flagship parity (Batch C, 2026-12-31) — taiwan-shared-crates

Creator: HHHuang. License: MIT.

- Role: canonical source for the flagship-parity rollout — UI theme
  (docs/UI-THEME.md, hh-theme-v1 Primer+Linear day/night), local AI gate
  pattern (docs/AI-STATUS.md), evidence labelling (tw-evidence-label/1).
- Library workspace: no UI/service of its own; theme/AI card live in
  consumer services. AI status/start/stop gate only, shared Ollama
  untouched; >=85C downshift, >=90C defer, unreadable = cannot_judge.
- Six-language: partial translation (summary stubs ja/ko/fr/de + card/main
  copy where a UI exists), labelled; untranslated stays zh-TW/en.
- Evidence classes: observed/satellite/model/registry/statistics/
  cannot_judge. PMTiles only where GIS-applicable; otherwise declared
  cannot_judge, never fabricated.
- Offline: local/static parts work offline as stated in README;
  CDN/tiles/upstream realtime data need connectivity; stale/missing
  offline data is not a safety conclusion (cannot_judge != safe).
- Screenshot: docs/screenshot.png (see README; retaken only where a
  local service UI exists in this batch).
- Not committed/pushed pending Frank confirmation.
