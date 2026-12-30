# [v0.1.0][P0][MVP-13] Implement the deterministic task state machine

<!-- camlo-mvp:0.1.0:MVP-13 -->
## Objective

Replace an implicit agent loop with an independently testable state machine.

## Priority

**P0 — Blocking foundation or safety gate.** All execution and recovery decisions need explicit legal transitions before tools can run.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-02, MVP-03, MVP-09

## Requirements

- [ ] Model Idle, Analyzing, BuildingContext, Inferring, Parsing, AwaitingApproval, Executing, Validating, Recovering and terminal states.
- [ ] Define legal transitions/events and explicit Completed, Cancelled, Failed and BudgetExhausted outcomes.
- [ ] Allow every active state to reach each applicable terminal outcome; reject late events after termination.
- [ ] Produce transition records through the journal interface without depending on a concrete storage implementation.

## Acceptance criteria

- [ ] Each transition has explicit preconditions and effects, including permission denial and retry exhaustion.
- [ ] An invalid transition causes a typed error and cannot dispatch a tool.
- [ ] Completion requires acceptance evidence rather than the model simply claiming success.

## Required tests

- [ ] Table-test every legal and illegal state/event pair.
- [ ] Property-test event sequences for terminal-state stability, absence of unauthorized execution and bounded progress.
- [ ] Test cancellation/failure/budget exhaustion from every active state, including approval waits.

## Deliverable

Task state machine, transition specification and exhaustive transition tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-13 -->
