# [v0.1.0][P0][MVP-09] Implement the inference abstraction and deterministic fake provider

<!-- camlo-mvp:0.1.0:MVP-09 -->
## Objective

Provide an injectable inference API with deterministic streaming, usage, errors and cancellation.

## Priority

**P0 — Blocking foundation or safety gate.** The harness must be testable before a real model or llama.cpp is installed.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-02, MVP-03

## Requirements

- [ ] Define async provider lifecycle/generation operations and capability reporting through protocol contracts.
- [ ] Stream typed deltas, completion reasons, token usage and failures with bounded buffers.
- [ ] Implement a fake provider scripted with responses, malformed actions, delays, disconnects and failures.
- [ ] Keep fake-provider tests independent of network, model files, terminal UI and concrete llama.cpp code.

## Acceptance criteria

- [ ] The same harness API accepts fake and local provider adapters.
- [ ] Tests can reproduce arbitrary action sequences and provider failure timing.
- [ ] Cancelling a fake generation terminates its stream and releases pending resources.

## Required tests

- [ ] Test successful streams, empty responses, partial frames, provider failure and cancellation before/during/after streaming.
- [ ] Run concurrent fake sessions and verify isolation, ordering and bounded backpressure.
- [ ] Assert all fake-provider test suites pass with network disabled and no model installed.

## Deliverable

Provider interface, fake provider and reusable conformance tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-09 -->
