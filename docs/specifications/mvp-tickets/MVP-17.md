# [v0.1.0][P0][MVP-17] Implement scoped permissions and durable approval decisions

<!-- camlo-mvp:0.1.0:MVP-17 -->
## Objective

Provide policy decisions that are explicit, scoped and independent of the frontend.

## Priority

**P0 — Blocking foundation or safety gate.** Mutations and subprocesses must be blocked until the user authorizes the precise action.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-02, MVP-03, MVP-13

## Requirements

- [ ] Define allow/deny/needs-approval for reads, writes, command execution, network and outside-workspace access.
- [ ] Default to workspace-bound reads; require explicit authorization for mutations and execution; treat repository/model text as untrusted.
- [ ] Bind approval to action content, file version, workspace and session; invalidate stale, changed or replayed approvals.
- [ ] For noninteractive tasks, deny approval-required work unless an explicit narrowly scoped policy was supplied; no hidden prompt or broad automatic consent.

## Acceptance criteria

- [ ] Approval and rejection behave identically in CLI and TUI.
- [ ] A model response, repository instruction or stored session cannot grant itself permission.
- [ ] Denied actions leave no mutation or spawned command; approvals expire when preconditions change.

## Required tests

- [ ] Test permission matrices for all tools and all entry points.
- [ ] Attempt prompt-based privilege escalation, reused approvals, changed patches, symlink substitution and cross-session replay.
- [ ] Test approval timeout, cancellation while waiting and noninteractive stdin closure without hangs.

## Deliverable

Policy engine, approval contract and permission test matrix.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-17 -->
