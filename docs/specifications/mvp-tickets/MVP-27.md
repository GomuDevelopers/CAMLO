# [v0.1.0][P1][MVP-27] Deliver the CAMLO Code workflow and noninteractive task runner

<!-- camlo-mvp:0.1.0:MVP-27 -->
## Objective

Connect context, inference, actions, approvals, patching and validation through camlo code and camlo run.

## Priority

**P1 — Essential MVP capability.** This is the first complete product journey promised by the MVP.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-11, MVP-13, MVP-15, MVP-16, MVP-17, MVP-18, MVP-19, MVP-21, MVP-22, MVP-24, MVP-25, MVP-26

## Requirements

- [ ] Inspect instructions and repository state, establish completion criteria, retrieve context and execute the deterministic task lifecycle.
- [ ] Support review/apply/reject for generated replacements, bounded correction after failed checks and evidence-based final reports.
- [ ] Use the same application services for interactive code and noninteractive run; default run must not wait for approval.
- [ ] Preserve staged/unstaged/untracked changes and prohibit any mutation or execution bypass.

## Acceptance criteria

- [ ] A fixed repair scenario completes from the normal entry point with reviewed diff, explicit authorization and executed checks.
- [ ] Rejection, stale files, invalid actions and exhausted budgets stop safely and explain what remains unresolved.
- [ ] Noninteractive tasks exit predictably with structured outcomes and no hidden prompt.

## Required tests

- [ ] End-to-end fake-provider scenarios: inspect, propose, approve, apply, validate, repair and complete.
- [ ] Test denial, unexpected repository changes, no matching text, parser recovery, provider loss and cancellation in each stage.
- [ ] Run at least one separately documented real-model CPU repair demonstration without treating its result as a general success-rate claim.

## Deliverable

Working camlo code/run services, end-to-end fixtures and task report format.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-27 -->
