# [v0.1.0][P0][MVP-37] Verify complete CLI/TUI journeys offline on Linux and Windows

<!-- camlo-mvp:0.1.0:MVP-37 -->
## Objective

Prove the packaged application satisfies every command and primary user journey.

## Priority

**P0 — Blocking foundation or safety gate.** The MVP is incomplete until the normal product entry points work on both promised platforms.

**Release:** v0.1.0

**Phase:** 7 — Release

## Dependencies

MVP-04, MVP-07, MVP-08, MVP-12, MVP-23, MVP-27, MVP-28, MVP-30, MVP-31, MVP-32, MVP-34, MVP-36

## Requirements

- [ ] Test camlo, doctor, models list/pull, chat, code, run and bench using clean temporary workspaces.
- [ ] Cover no-account/no-paid-API CPU usage after explicit model/runtime/dependency preparation.
- [ ] Exercise approve/reject, stale patches, preexisting changes, cancellation and unavailable dependencies.
- [ ] Separate deterministic fake-provider smoke tests from prepared real-model offline acceptance; record platform-specific blockers.

## Acceptance criteria

- [ ] Every documented command is verified through its actual binary entry point.
- [ ] Default TUI, read-only chat and an approved repair/validation scenario work on Linux and Windows.
- [ ] No test requires remote inference; unsupported safety capabilities block affected actions rather than weakening policy.

## Required tests

- [ ] Run packaged-binary CLI matrix and pseudo-terminal TUI journeys on both platforms.
- [ ] Run prepared real-provider smoke/repair with network blocked and no GPU enabled.
- [ ] Inspect exit codes, filesystem/Git preservation, process cleanup and report/schema consistency after each scenario.

## Deliverable

Cross-platform end-to-end acceptance matrix with CI/manual evidence.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-37 -->
