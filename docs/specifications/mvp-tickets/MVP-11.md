# [v0.1.0][P0][MVP-11] Implement streaming inference cancellation and resource limits

<!-- camlo-mvp:0.1.0:MVP-11 -->
## Objective

Make local generation interruptible and keep streaming independent of frontend speed.

## Priority

**P0 — Blocking foundation or safety gate.** Immediate stop and bounded resource use are core safety and UX requirements.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-09, MVP-10

## Requirements

- [ ] Propagate CancellationToken from UI/CLI through HTTP reads and owned provider work.
- [ ] Parse streamed events incrementally with response-size, idle, wall-time and context/output limits.
- [ ] Apply bounded channels/backpressure and preserve output ordering without long UI thread blocking.
- [ ] Define a measurable stop-latency target in the spec, terminate owned generation/process work when needed and report distinct completion causes.

## Acceptance criteria

- [ ] Stop works during connection, first-token wait and active streaming without unbounded shutdown.
- [ ] A slow consumer cannot cause unbounded memory growth.
- [ ] Context admission reserves output tokens within the 4,096-token total budget using the selected tokenizer/template.

## Required tests

- [ ] Test malformed/truncated stream frames, UTF-8 split across frames, stalls and oversized payloads.
- [ ] Use paused Tokio time for deadlines and fake streams for backpressure and cancellation races.
- [ ] Measure cancellation latency in integration tests and assert no surviving owned task/process.

## Deliverable

Streaming adapter, cancellation contract and generation limit enforcement.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-11 -->
