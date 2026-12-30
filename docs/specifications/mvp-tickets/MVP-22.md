# [v0.1.0][P1][MVP-22] Implement incremental SQLite FTS5 repository indexing

<!-- camlo-mvp:0.1.0:MVP-22 -->
## Objective

Index code locally without a mandatory vector service.

## Priority

**P1 — Essential MVP capability.** Repository context needs reusable text retrieval with explicit freshness.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-19, MVP-20, MVP-21

## Requirements

- [ ] Store workspace-scoped FTS5 content, file identity/version and indexing metadata.
- [ ] Refresh created/changed/deleted/renamed files under ignore, size and policy limits.
- [ ] Bound indexing time/memory and allow cancellation; never block terminal rendering.
- [ ] Return source ranges or locatable snippets only after freshness validation; exclude configured secrets.

## Acceptance criteria

- [ ] Search reflects file changes and deletions after refresh.
- [ ] Index from one workspace cannot leak into another.
- [ ] Cancelled/failed indexing leaves a recoverable consistent database and useful status.

## Required tests

- [ ] Test initial/incremental indexing, rename/delete, stale hits and concurrent readers.
- [ ] Test unsupported FTS5, migration failure, busy DB, corrupt index and rebuild.
- [ ] Measure a reproducible fixture index against configured limits; verify ignores and secret exclusions.

## Deliverable

Incremental FTS5 index and freshness/rebuild tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-22 -->
