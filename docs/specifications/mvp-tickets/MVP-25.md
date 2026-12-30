# [v0.1.0][P0][MVP-25] Enforce Linux and Windows subprocess isolation

<!-- camlo-mvp:0.1.0:MVP-25 -->
## Objective

Provide a real platform execution boundary rather than equating user approval with sandboxing.

## Priority

**P0 — Blocking foundation or safety gate.** No executable tool or repository test may run before enforceable containment exists.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-03, MVP-17, MVP-20

## Requirements

- [ ] Select and document an ADR-backed Linux and Windows isolation mechanism, threat model and capability matrix.
- [ ] Enforce authorized filesystem scope, network policy, environment filtering and process/resource limits.
- [ ] Gate all owned subprocesses through the isolation adapter, including Git hooks, tests, compiler tools and language servers where applicable.
- [ ] When a required boundary is unsupported, refuse execution or offer a separately explicit isolated workflow; never silently run unsandboxed.

## Acceptance criteria

- [ ] Supported platforms pass escape and policy tests using real OS mechanisms.
- [ ] A denied outside write/network request cannot succeed through a child or grandchild process.
- [ ] Cancellation terminates the owned process tree; unsupported isolation is visible to doctor and blocks affected tools.

## Required tests

- [ ] Use hostile fixtures attempting parent/absolute/link escape, inherited-secret access, network egress and background descendants.
- [ ] Test Linux and Windows path, link/reparse point and process-tree differences.
- [ ] Test resource exhaustion, timeout, unsupported platform capabilities and cleanup without damaging unrelated processes.

## Deliverable

Platform isolation adapters, threat model, capability matrix and real sandbox tests.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-25 -->
