# [v0.1.0][P0][MVP-05] Establish Linux and Windows CI with quality and dependency gates

<!-- camlo-mvp:0.1.0:MVP-05 -->
## Objective

Make the normal development checks repeatable in CI without downloading a model.

## Priority

**P0 — Blocking foundation or safety gate.** The MVP needs a dependable cross-platform check before implementation expands.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

MVP-01, MVP-02, MVP-03

## Requirements

- [ ] Add GitHub Actions for locked workspace build/tests on Linux and Windows, Rustfmt and Clippy.
- [ ] Integrate cargo audit and cargo deny with an explicit reviewed policy and documented exception expiry.
- [ ] Run fake-provider tests without model weights or paid APIs; separate model-based evaluations from ordinary PR checks.
- [ ] Use least-privilege workflow permissions, pinned tool versions and bounded jobs; publish actionable failure output.

## Acceptance criteria

- [ ] A small conforming change passes CI on both supported platforms.
- [ ] Formatting, lint, failing tests and policy violations each fail the intended gate.
- [ ] No default PR job downloads model weights or requires a GPU/account for inference.

## Required tests

- [ ] Exercise the workflow on a real PR or branch and retain its run link.
- [ ] Check deliberate formatting/lint/test failures in a disposable branch or workflow fixture.
- [ ] Validate workflow YAML and cargo deny configuration; verify missing tools fail clearly rather than silently skipping checks.

## Deliverable

CI workflows, dependency policy and contributor check instructions.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-05 -->
