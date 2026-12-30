# [v0.1.0][P0][MVP-36] Complete generative harness and adversarial safety regressions

<!-- camlo-mvp:0.1.0:MVP-36 -->
## Objective

Exercise cross-component invariants under arbitrary action sequences and injected failures.

## Priority

**P0 — Blocking foundation or safety gate.** A polished happy path cannot establish state, permission or mutation safety.

**Release:** v0.1.0

**Phase:** 6 — Evaluation

## Dependencies

MVP-13, MVP-14, MVP-15, MVP-16, MVP-17, MVP-18, MVP-19, MVP-24, MVP-25, MVP-26, MVP-27

## Requirements

- [ ] Use Proptest for states/events, path arguments, parser inputs, budgets and file replacement preconditions.
- [ ] Cover fake-provider malformed output, malicious repository instructions, stale/replayed approvals and duplicate action delivery.
- [ ] Inject provider/storage/tool failures, cancellation races, interrupted writes and process-tree escapes.
- [ ] Assert no denied mutation/execution, no lost user edits, bounded retries and honest terminal states across CLI and TUI services.

## Acceptance criteria

- [ ] Safety invariants hold for deterministic seeds on both supported platforms.
- [ ] Failing generated cases produce minimized reproducible regression fixtures.
- [ ] The suite needs neither real weights nor internet and is included in ordinary CI where platform support permits.

## Required tests

- [ ] Run property/integration suites under fixed CI seeds and additional scheduled randomized seeds.
- [ ] Replay failures at every active state, especially approval and patch commit boundaries.
- [ ] Run real OS sandbox escape regressions separately from mocked policy tests and report unsupported mechanisms explicitly.

## Deliverable

Cross-component property tests, fault injection and retained regression corpus.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-36 -->
