# [v0.1.0][P1][MVP-19] Persist sessions and an ordered SQLite event journal

<!-- camlo-mvp:0.1.0:MVP-19 -->
## Objective

Store task state, decisions and bounded outcomes without compromising privacy.

## Priority

**P1 — Essential MVP capability.** Sessions need auditable transitions and recoverable state across interruption.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-03, MVP-13, MVP-17, MVP-18

## Requirements

- [ ] Use SQLite transactions, schema versions/migrations and unique ordered event IDs per task.
- [ ] Persist every transition and permission/tool/validation/budget outcome with redacted payloads and configured retention.
- [ ] Define crash recovery and resume checks against current workspace/model/config state; do not restore old approvals as fresh authorization.
- [ ] Keep storage off the UI thread and handle locked, full, read-only or corrupt databases explicitly.

## Acceptance criteria

- [ ] A recorded task can be inspected after restart with its final outcome and sequence intact.
- [ ] Resume refuses stale assumptions or requests fresh context/approval when required.
- [ ] Storage failure cannot lead to an unjournaled unsafe mutation or a misleading success report.

## Required tests

- [ ] Test migrations, transaction rollback, abrupt interruption, duplicate event delivery and concurrent sessions.
- [ ] Test locked/read-only/corrupt/full storage through fault injection.
- [ ] Search persisted default records for canary secrets; verify stale state invalidates resume.

## Deliverable

camlo-storage session/journal implementation and migration/recovery tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-19 -->
