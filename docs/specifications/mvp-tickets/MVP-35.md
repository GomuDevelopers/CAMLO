# [v0.1.0][P1][MVP-35] Publish measured CPU reference results and quality tradeoffs

<!-- camlo-mvp:0.1.0:MVP-35 -->
## Objective

Establish the v0.1.0 reference baseline on constrained hardware.

## Priority

**P1 — Essential MVP capability.** The selected small model must earn its reliability and hardware claims through evidence.

**Release:** v0.1.0

**Phase:** 6 — Evaluation

## Dependencies

MVP-12, MVP-33, MVP-34

## Requirements

- [ ] Evaluate Qwen3.5-0.8B Q4_0 with 4,096-token context and fixed harness/tool budgets on an 8 GB CPU-only system.
- [ ] Attempt a separately identified exploratory 4 GB profile; report failures and memory pressure rather than claiming universal support.
- [ ] Measure French/English tasks, model/harness overhead and repeated cold/warm latency/resource behavior.
- [ ] Publish task-level evidence and limitations; compare any optimization on the same workload/configuration and avoid parity claims.

## Acceptance criteria

- [ ] A reproducible report includes real task outcomes and all specified quality/resource metrics.
- [ ] At least one documented offline code-repair demonstration completes with approved patch and passing independent checks on the 8 GB CPU target.
- [ ] If a target fails, the release gate remains open with the concrete blocker and no substituted fake result.

## Required tests

- [ ] Execute the real benchmark corpus with repeated runs and retain raw results/configuration.
- [ ] Repeat the documented chat/repair demo with network unavailable after preparation.
- [ ] Independently inspect successful/failed task checkers, preexisting edit preservation, peak memory scope and reported regressions.

## Deliverable

Reference CPU evaluation report, raw artifacts and reproducibility instructions.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-35 -->
