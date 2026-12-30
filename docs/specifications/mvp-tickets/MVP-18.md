# [v0.1.0][P0][MVP-18] Implement bounded recovery and honest task outcomes

<!-- camlo-mvp:0.1.0:MVP-18 -->
## Objective

Classify failures, recover safely and stop with evidence when a task cannot proceed.

## Priority

**P0 — Blocking foundation or safety gate.** Retries must recover useful work without duplicating changes or hiding failures.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-13, MVP-14, MVP-16, MVP-17

## Requirements

- [ ] Define retryable parsing/provider/read failures and non-retryable policy, integrity and unsupported-isolation failures.
- [ ] Use the shared retry/time budget and bounded diagnostic context; require new approval for changed mutation proposals.
- [ ] Never replay a non-idempotent mutation blindly after a timeout or uncertain outcome.
- [ ] Report actual completed actions, unresolved failures and executed validation rather than fabricated success.

## Acceptance criteria

- [ ] Transient recoverable faults can complete without an infinite loop.
- [ ] Permission denial, stale workspace state and unsafe retries stop or replan without unapproved mutation.
- [ ] Each terminal outcome includes the reason and available validation evidence.

## Required tests

- [ ] Script fake-provider failures before action parsing, during tool execution and after a committed patch.
- [ ] Test exhausted retries, repeated identical invalid output and changed action after denial.
- [ ] Assert an unknown mutation outcome triggers state inspection rather than duplicate application.

## Deliverable

Recovery policy and deterministic failure-injection tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-18 -->
