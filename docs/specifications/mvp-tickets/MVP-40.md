# [v0.1.0][P0][MVP-40] Close the v0.1.0 release gate with licenses and evidence

<!-- camlo-mvp:0.1.0:MVP-40 -->
## Objective

Produce a reviewable release checklist and publish only after all mandatory tickets pass.

## Priority

**P0 — Blocking foundation or safety gate.** A release must not be declared complete while functionality, safety or verification remains unresolved.

**Release:** v0.1.0

**Phase:** 7 — Release

## Dependencies

MVP-01, MVP-02, MVP-03, MVP-04, MVP-05, MVP-06, MVP-07, MVP-08, MVP-09, MVP-10, MVP-11, MVP-12, MVP-13, MVP-14, MVP-15, MVP-16, MVP-17, MVP-18, MVP-19, MVP-20, MVP-21, MVP-22, MVP-23, MVP-24, MVP-25, MVP-26, MVP-27, MVP-28, MVP-29, MVP-30, MVP-31, MVP-32, MVP-33, MVP-34, MVP-35, MVP-36, MVP-37, MVP-38, MVP-39

## Requirements

- [ ] Resolve all 39 preceding tickets, including P2 release polish, or explicitly revise scope before tagging.
- [ ] Obtain the maintainer's project-code license decision, add LICENSE and required dependency/model notices without assuming the model license licenses CAMLO.
- [ ] Verify version 0.1.0 consistency, security/dependency checks, regression results, platform support and real-model benchmark evidence.
- [ ] Prepare changelog/release notes with limitations, artifact links and community feedback instructions; do not tag/publish automatically without the release authorization then in force.

## Acceptance criteria

- [ ] The delivery tracker links evidence for every requested capability and necessary test.
- [ ] No P0 blocker, unreviewed security exception, missing license or failing mandatory acceptance remains.
- [ ] The release candidate has verified binaries, checksums, docs and a truthful supported-feature/platform matrix.

## Required tests

- [ ] Audit CI and end-to-end runs for the exact release commit and compare packaged --version output.
- [ ] Re-run only required final checks after final edits; verify artifact/source/lockfile correspondence.
- [ ] Independently review offline demonstration, measured CPU results, notices and unresolved issues before recording the release decision.

## Deliverable

Completed release acceptance checklist and evidence-backed release decision.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-40 -->
