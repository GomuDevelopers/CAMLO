# [v0.1.0][P1][MVP-12] Validate the real reference model on CPU

<!-- camlo-mvp:0.1.0:MVP-12 -->
## Objective

Establish a repeatable CPU smoke test for Qwen3.5-0.8B Q4_0.

## Priority

**P1 — Essential MVP capability.** The selected artifact/runtime pair must be demonstrated before model-dependent product claims.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-08, MVP-10, MVP-11

## Requirements

- [ ] Record artifact checksum/revision, runtime revision, prompt template, context, threads and platform.
- [ ] Run short English/French prompts plus schema-constrained example actions through the provider.
- [ ] Prepare dependencies once, then repeat inference with network unavailable and no GPU requirement.
- [ ] Keep this opt-in model suite outside ordinary PR unit tests; report initial RAM, TTFT and throughput without inventing pass claims.

## Acceptance criteria

- [ ] Documented prepared Linux and Windows environments run the pinned baseline through the provider.
- [ ] The test verifies actual model identity and bounded context, rather than only mocking HTTP.
- [ ] Unsupported runtime/model combinations fail clearly; smoke results include limitations.

## Required tests

- [ ] Run the real CPU smoke suite on each supported platform and retain logs/configuration.
- [ ] Exercise one successful completion, one cancellation and one structured action parsed by the shared contract.
- [ ] Repeat offline after preparation and verify that no network fallback is attempted.

## Deliverable

Opt-in real-model smoke runner and reproducible evidence.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-12 -->
