# [v0.1.0][P0][MVP-15] Implement the tool registry and authorized action dispatcher

<!-- camlo-mvp:0.1.0:MVP-15 -->
## Objective

Register supported tools and route validated actions only after authorization and budget reservation.

## Priority

**P0 — Blocking foundation or safety gate.** One controlled execution path is needed to prevent policy bypass.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-13, MVP-14, MVP-16, MVP-17

## Requirements

- [ ] Declare tool schemas, capabilities, read/mutation/exec classification and result types.
- [ ] Dispatch typed actions through policy and budget interfaces; do not expose an unrestricted model-generated shell tool.
- [ ] Attach action IDs, deadlines and cancellation tokens, recording start/result/failure events.
- [ ] Prevent duplicate execution of replayed action IDs and clearly distinguish retry-safe from non-idempotent tools.

## Acceptance criteria

- [ ] Every tool, including compiler/test validation, passes the same authorization boundary.
- [ ] Unregistered or denied actions produce a typed outcome with zero tool side effects.
- [ ] Concurrent or repeated dispatch cannot silently apply the same mutation twice.

## Required tests

- [ ] Use instrumented fake tools to prove policy-before-execution and budget-before-side-effect ordering.
- [ ] Test unknown tools, denial, timeout, duplicate IDs, cancellation and tool exceptions.
- [ ] Assert journaled results match actual execution and preserve action/session ordering.

## Deliverable

Tool registry, dispatcher and dispatch safety tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-15 -->
