# [v0.1.0][P0][MVP-20] Implement workspace discovery and protected file reads

<!-- camlo-mvp:0.1.0:MVP-20 -->
## Objective

Read repositories safely while preserving the developer's existing work.

## Priority

**P0 — Blocking foundation or safety gate.** All context retrieval and mutation must respect a real workspace boundary.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-03, MVP-17

## Requirements

- [ ] Discover root, Git status and preexisting tracked/untracked changes without changing the checkout.
- [ ] Implement bounded read_file with line ranges, file versions and canonical workspace-relative paths.
- [ ] Reject unauthorized escapes, symlink/reparse-point escapes, device files and unsupported binary or oversized content.
- [ ] Handle ignored files, exclusions, Unicode/space paths and platform case behavior; no automatic stash/reset/clean.

## Acceptance criteria

- [ ] Approved repository files are readable with source ranges and version evidence.
- [ ] Outside-workspace access is denied by default even through links or path tricks.
- [ ] Inspection preserves tracked edits, untracked files, branch and index byte-for-byte.

## Required tests

- [ ] Use temporary repositories with staged/unstaged/untracked changes on Linux and Windows.
- [ ] Test traversal, absolute/UNC paths, case aliases, links/reparse points, missing files and line boundaries.
- [ ] Test files changing between discovery and read, huge files and permission failures.

## Deliverable

Workspace manager, protected reads and integrity fixtures.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-20 -->
