# Source catalog / 來源目錄 (tw-source-catalog/1, hh-spec-v4)

Creator: HHHuang. License: MIT.

Frank directive (2026-12-31): reference low-cost strengths of international
MIT projects, expand Taoyuan-only scope to all Taiwan county by county, and
keep a source catalogue so coverage gaps are explicit instead of implied.

## Required fields per source / 每來源必備欄位

`id`, `publisher`, `licence`, `coverage` (counties or `taiwan` only when
every county is inventoried), `evidence`
(observed/satellite/model/registry/statistics/mixed/cannot_judge),
`freshness`, `key_required` (bool), `cannot_judge_when`.
Optional: `url`, `datum`, `unit`, `notes_zh`, `notes_en`.
Validate with `scripts/check_source_catalog.py <catalog.json>`.

Rules: no keyless source = `cannot_judge`, never safe/normal/zero;
synthetic/example values must be labelled and never presented as
observations; check licence/attribution and pin version + retrieval date
before adding a real external dataset (see docs/GOLDEN-DATA.md).

## Taiwan-wide coverage / 全台灣覆蓋

22 counties: 基隆市、臺北市、新北市、桃園市、新竹市、新竹縣、苗栗縣、臺中市、彰化縣、南投縣、雲林縣、嘉義市、嘉義縣、臺南市、高雄市、屏東縣、宜蘭縣、花蓮縣、臺東縣、澎湖縣、金門縣、連江縣.
A package may claim Taiwan-wide only when each county is either covered by
an inventoried source or explicitly `cannot_judge` in its coverage
endpoint (pattern: `GET /api/coverage/taiwan`, counting real runtime
points per county/category; zero points = cannot_judge, not "no water /
no risk"). County names here are data content, not page-header branding.

## International MIT reference registry / 國際 MIT 參考登錄

Concept/reference only unless licence + attribution are checked before
copying code. Recorded 2026-12-31 from public search results; re-verify
licence/activity before adoption.

| project | borrow (low cost) | applies to |
|---|---|---|
| MarkusPic/swmm_api (MIT) | SWMM .inp read/write, report/output read-back | storm-sewer-analyzer, stormwater-design |
| agentic-swmm-workflow (MIT) | verification-first SWMM workflow, QA/provenance, MCP | storm-sewer-analyzer |
| PySWMM | external engine run + result comparison | storm-sewer-analyzer (external, not bundled) |
| MRRpy (MIT) | rainfall-runoff, HAND/2D flood-map concepts | flood-impact, water-hub scenario |
| FloodGuard (MIT) | transparent risk score, safe-route assessment, heuristic labelled | flood-impact, disaster-dispatch |
| hk-open-data-skills (MIT) | no-key official-source agent skills | gov-data-mcp, bus/bike/parking |
| dutch-data (MIT) | MCP/CLI/skills source directory | gov-data-mcp |
| living-montreal (MIT) | source catalogue (publisher/licence/coverage), atlas visual | water-hub, gis-ai, Pages |
| AquaScope (MIT) | unified collector/schema, analysis pipelines | water-hub (already tw-collector/1) |
| tileserver-rs / fastgeoapi (MIT) | OGC/PMTiles/GeoParquet served in place | gis-ai, water-hub, geosecure |
