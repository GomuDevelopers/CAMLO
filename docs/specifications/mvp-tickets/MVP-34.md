# [v0.1.0][P1][MVP-34] Implement camlo bench and complete metric reporting

<!-- camlo-mvp:0.1.0:MVP-34 -->
## Objective

Run controlled evaluations and emit machine-readable results plus a readable summary.

## Priority

**P1 — Essential MVP capability.** The MVP must quantify quality, speed and total resource use reproducibly.

**Release:** v0.1.0

**Phase:** 6 — Evaluation

## Dependencies

MVP-04, MVP-12, MVP-19, MVP-27, MVP-33

## Requirements

- [ ] Measure task success, test pass, tool-call accuracy, patch success, peak RAM/VRAM where applicable, tokens/s, TTFT, total latency and regressions.
- [ ] Define denominators, missing/not-executed results, process-tree memory scope, cold/warm conditions and failure categories.
- [ ] Record complete hardware/model/runtime/artifact/template/configuration/permission provenance and random settings.
- [ ] Support fake-provider CI runs, real-model opt-in runs and Criterion microbenchmarks for deterministic hot paths.

## Acceptance criteria

- [ ] bench results include failed, timed-out, denied and memory-exhausted attempts.
- [ ] Reports distinguish patch applicability from task correctness and cold start from TTFT.
- [ ] Re-running the same fixtures produces comparable artifacts with explicit variability.

## Required tests

- [ ] Verify metric aggregation on synthetic traces with known counts/timings and missing data.
- [ ] Test partial/crashed runs, resume/export, schema versioning and denominator edge cases.
- [ ] Compare process-tree telemetry against an independent system measurement on Linux and Windows; document limits.

## Deliverable

Benchmark command, result schema, metric definitions and aggregation tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-34 -->
