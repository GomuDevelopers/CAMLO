# [v0.1.0][P0][MVP-16] Enforce token, time, operation and resource budgets

<!-- camlo-mvp:0.1.0:MVP-16 -->
## Objective

Apply deterministic per-task limits across the entire harness lifecycle.

## Priority

**P0 — Blocking foundation or safety gate.** A small model must not drive unbounded retries, generation or tool execution.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-03, MVP-09, MVP-13

## Requirements

- [ ] Track total context/output tokens, inference/tool calls, retry counts, wall time and tool output size.
- [ ] Use monotonic time and cancellation-aware deadlines, including time waiting for approval.
- [ ] Reserve budgets before execution and release/account usage consistently across failures.
- [ ] Terminate with BudgetExhausted, report the exhausted dimension and keep partial results inspectable.

## Acceptance criteria

- [ ] The configured 4,096-token context includes prompt/template/output reservation.
- [ ] No new action starts after a required budget has expired.
- [ ] A configured retry or operation limit cannot be bypassed by parser errors or requeued actions.

## Required tests

- [ ] Boundary-test zero, exact limit, one-over-limit and invalid/overflowing configuration.
- [ ] Use paused time for deadline/approval-wait expiry and concurrent budget reservations.
- [ ] Property-test arbitrary action/failure sequences for monotonic usage and bounded operation counts.

## Deliverable

Budget manager, admission checks and exhaustion reporting.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-16 -->
