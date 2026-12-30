# [v0.1.0][P1][MVP-32] Expose resource telemetry and immediate Stop controls

<!-- camlo-mvp:0.1.0:MVP-32 -->
## Objective

Display truthful context/memory/task status while keeping cancellation responsive.

## Priority

**P1 — Essential MVP capability.** Users must be able to stop work and understand the limits of their local machine.

**Release:** v0.1.0

**Phase:** 5 — Terminal UI

## Dependencies

MVP-07, MVP-11, MVP-16, MVP-25, MVP-29

## Requirements

- [ ] Show actual context usage versus 4,096-token budget, active model/runtime/device and measured RAM with stated scope.
- [ ] Display unknown/unavailable measurements honestly; distinguish weights, process RAM and full task memory.
- [ ] Bind Esc/Stop to shared cancellation across inference, approval waits and tool process trees.
- [ ] Show cancellation progress and final partial outcome without accepting late output or spawning new work.

## Acceptance criteria

- [ ] Stopping active work meets the documented cancellation target or reports a measured limitation.
- [ ] Telemetry labels specify scope and do not reuse conceptual mockup values.
- [ ] UI remains responsive when telemetry collection fails or is delayed.

## Required tests

- [ ] Test cancellation during startup, generation, approval, indexing, sandboxed command and shutdown.
- [ ] Inject delayed/unavailable metrics and confirm no render-thread block.
- [ ] Measure keypress-to-cancellation latency with fake and real providers and assert owned-child cleanup.

## Deliverable

Resource status view, Stop integration and latency evidence.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-32 -->
