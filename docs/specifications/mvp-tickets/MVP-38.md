# [v0.1.0][P1][MVP-38] Package reproducible Linux and Windows release artifacts

<!-- camlo-mvp:0.1.0:MVP-38 -->
## Objective

Build and distribute traceable v0.1.0 binaries and checksums.

## Priority

**P1 — Essential MVP capability.** Community users need installable binaries without compiling the project or receiving unreviewed weights.

**Release:** v0.1.0

**Phase:** 7 — Release

## Dependencies

MVP-05, MVP-07, MVP-10, MVP-37

## Requirements

- [ ] Build documented CPU-supported Linux and Windows targets from Cargo.lock with pinned build tooling.
- [ ] Define runtime acquisition/version compatibility; keep model weights external and preserve license notices.
- [ ] Produce artifact checksums, dependency/license inventory and build provenance with least-privilege release workflows.
- [ ] Test install/uninstall/upgrade behavior, paths with spaces and preservation of user config/models/sessions.

## Acceptance criteria

- [ ] Each supported platform has a downloadable archive with binary, notices, version metadata and checksum.
- [ ] A clean prepared machine can install and run doctor from the package.
- [ ] Release workflow does not publish unverified artifacts or leak credentials.

## Required tests

- [ ] Build twice under documented conditions and compare/describe reproducibility limits.
- [ ] Verify archive content, checksums, executable permissions and version reporting.
- [ ] Install and smoke-test each archive on a clean supported environment; test upgrade without deleting user data.

## Deliverable

Release workflows, binary archives, provenance and install verification.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-38 -->
