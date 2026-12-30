# [v0.1.0][P0][MVP-31] Implement diff review and explicit TUI permission decisions

<!-- camlo-mvp:0.1.0:MVP-31 -->
## Objective

Show deterministic patch previews and route apply/reject decisions through the shared policy service.

## Priority

**P0 — Blocking foundation or safety gate.** The terminal must expose exactly what a user authorizes before mutation.

**Release:** v0.1.0

**Phase:** 5 — Terminal UI

## Dependencies

MVP-17, MVP-24, MVP-27, MVP-29

## Requirements

- [ ] Display changed file, exact diff, additions/deletions and pending action scope.
- [ ] Bind Apply/Reject shortcuts to focused review state, avoiding accidental approvals while typing.
- [ ] Render stale approval, conflict, denied action and validation outcomes from application events.
- [ ] Never apply on merely opening the view, rerendering it or replaying a persisted event.

## Acceptance criteria

- [ ] Apply executes only the exact current approved proposal; Reject leaves files intact.
- [ ] A changed file invalidates the displayed approval and requires a new proposal/review.
- [ ] CLI and TUI share identical authorization and mutation semantics.

## Required tests

- [ ] Snapshot multi-line, CRLF, Unicode and narrow-terminal diffs.
- [ ] Replay approval, rejection, changed-file, repeated-key and focus-switch sequences.
- [ ] End-to-end fake-provider tests compare filesystem/Git state before and after Apply/Reject/cancel.

## Deliverable

Diff/permission UI and approval integrity tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-31 -->
