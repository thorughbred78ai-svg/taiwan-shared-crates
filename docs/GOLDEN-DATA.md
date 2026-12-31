# Golden data validation (international public specs)

Purpose: verify project outputs against internationally published
specification structures without copying third-party datasets.

Sources of structure (values in fixtures are synthetic):
- GeoJSON: IETF RFC 7946
- STAC 1.0 collection/catalog
- OGC API - Features GeoJSON responses
- OGC SensorThings observation (null result must be `cannot_judge`)

Rules: check licence/attribution before adding any real external dataset;
pin source version and retrieval date; never present synthetic fixture
values as observations; `cannot_judge` never means safe/good/zero.

Run: `python3 scripts/validate_golden.py --url http://127.0.0.1:8937/stac`
Part of hh-spec-v3 verification gate (optional step per project).
