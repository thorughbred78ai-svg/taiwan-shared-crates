# Model benchmark validation / 模型 benchmark 驗證 (hh-benchmark-v1)

Creator: HHHuang. License: MIT. Part of `hh-spec-v5`; checker
`benchmark:*` is WARN during the migration window, required for any
**new** model before release and for existing models at their next
revamp. Frank directive (2026-12-31): every model must find a benchmark
to validate against — 所有模型都要找到 benchmark 進行驗證.

## Scope — what counts as a model

- ML/AI models: trained weights, classifiers, embeddings, LLM task
  pipelines (prompt + local/cloud model as used by the project).
- Engineering/simulation models: fragility, flood/drought indices,
  SWMM export, dispatch/evacuation planning, active structural control.
- Heuristic/scoring models: risk scores, inspection grading, readiness
  scores, routing/confidence thresholds.
- A project with **no** model declares `benchmark: n/a — no model` in
  `docs/SPEC-COMPLIANCE.md`. Silence means missed revamp, not N/A.

Performance benchmarks (latency/RSS/binary size, e.g. flagship
`docs/BENCHMARK.md`) are a different record; they never substitute for
model-validity validation, and vice versa.

## Finding a benchmark (search in this order, record the search)

1. Official/standard test cases: code/spec worked examples, official
   templates or reference engines (e.g. EPA SWMM run + read-back,
   PCCES official template XML, golden fixtures in
   `docs/GOLDEN-DATA.md`).
2. Public peer-reviewed or community datasets/tasks with a licence
   that permits the use; pin version + retrieval date.
3. Expert-labelled local evaluation set (original cases, labelled by
   the domain expert; synthetic cases labelled synthetic).
4. Synthetic holdout generated from stated assumptions — weakest
   evidence, labelled as such, never presented as real-world accuracy.

If no benchmark can be found after a recorded search: the model is
`cannot_judge` / unvalidated. It may ship only with that label visible
(UI/API/docs), no accuracy/safety/qualification claim, and a ROADMAP
item to obtain validation data. `cannot_judge` never means safe.

## Benchmark record (docs/BENCHMARK.md or docs/MODEL-CARD.md section)

Marker `hh-benchmark-v1`, one record per model:

| Field | Required content |
|---|---|
| Model | name, version, task, where it runs |
| Benchmark | name, source/publisher, licence + attribution, version, retrieval date |
| Data | n, class/parameter distribution, train/val/test split, leakage check (test data never trained/tuned on) |
| Metrics | metric definitions, results, predefined acceptance threshold, baseline comparison |
| Reproducibility | command/script, seed, environment/hardware, date run |
| Limits | known failure modes, out-of-scope inputs, `cannot_judge` conditions |

## Metrics by model type (a single number is not validation)

- Classification: accuracy + precision/recall/F1 per class, confusion
  matrix, calibration where probabilities are shown.
- Regression/estimation: MAE/RMSE + bias, error vs magnitude.
- Simulation: error against analytic solution or reference engine on
  standard cases; mass/energy balance where applicable.
- Heuristic score: sensitivity to each weight/input, monotonicity
  checks, expert review of ranked cases.
- LLM pipeline: fixed evaluation set pass rate + human review of
  failures; vendor benchmark scores are not task validation.

Report n and distribution with every metric; confidence intervals
where feasible. Predefine the acceptance threshold **before** running;
a failed benchmark is recorded as failed, not re-thresholded away.

## Licence, IP, personal data

- Only MIT/compatible-licence or otherwise permitted benchmark data is
  redistributed in the repo; non-MIT data is reference-only (record
  source + hash, do not copy), same rule as external engines
  (SWMM/OpenSees pattern).
- No personal/confidential data in benchmark sets; synthetic or
  consented/public data only (hh-pii-v1 applies).
- Academic use follows citation norms: cite dataset/model papers with
  version and parameters; a benchmark pass is not certification,
  official approval, or a substitute for licensed-engineer judgement.

## Regression rule

Re-run the benchmark when the model, weights, parameters, prompt,
thresholds, or a material dependency changes; record the new result
and date in the same record. Cheap/offline benchmarks run in the
verification gate (`verify_project.py` model-benchmark step checks the
record exists; the benchmark command itself is project-defined);
expensive ones are scheduled/manual with the cadence documented.
A regression beyond the predefined threshold blocks the accuracy
claim until explained or fixed.

## Existing examples in this suite

- `tw-seismic-damage-mit`: synthetic holdout accuracy 0.7806 —
  labelled synthetic, explicitly not real-world validation.
- `ai-guardrails`: original synthetic evaluation set, pass rate 17/17.
- SWMM export: structural validation + external-engine comparison
  pending = simulation result `cannot_judge` until read back.
- Golden fixtures: international spec structures, synthetic values.
