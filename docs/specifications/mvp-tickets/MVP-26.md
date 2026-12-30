# [v0.1.0][P0][MVP-26] Run controlled Git, compiler, test and linter validation

<!-- camlo-mvp:0.1.0:MVP-26 -->
## Objective

Execute approved project checks safely and distinguish failures from checks that never ran.

## Priority

**P0 — Blocking foundation or safety gate.** An applied patch needs independent evidence, and validation commands are themselves executable code.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-15, MVP-16, MVP-20, MVP-25

## Requirements

- [ ] Declare supported Git/read/check operations and exact executable/argument/cwd/env handling without model-generated shell interpolation.
- [ ] Run all compiler/test/linter commands through policy, sandbox, budgets and cancellation; disable unintended Git hooks/config effects.
- [ ] Capture bounded stdout/stderr, exit code, duration and truncated-output status with redaction.
- [ ] Record baseline check outcomes and post-patch results; never auto-reset or erase developer work on validation failure.

## Acceptance criteria

- [ ] Known validation fixtures yield success, failure, timeout and not-executed outcomes accurately.
- [ ] A failing validation never becomes a completed successful task without the configured acceptance criteria.
- [ ] Denied execution, network and external filesystem access remain denied inside validation.

## Required tests

- [ ] Test commands with spaces/Unicode, nonzero exits, missing executables, huge output and stuck descendants.
- [ ] Compare passing pre-change checks with failing post-change regressions on fixed repositories.
- [ ] Verify Git inspection has no checkout/index side effects and repository hooks/config cannot bypass sandbox/policy.

## Deliverable

Controlled execution/validation engine and reproducible project fixtures.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-26 -->
