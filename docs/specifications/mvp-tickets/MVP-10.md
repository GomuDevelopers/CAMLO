# [v0.1.0][P0][MVP-10] Supervise the local llama.cpp runtime

<!-- camlo-mvp:0.1.0:MVP-10 -->
## Objective

Start and supervise a pinned llama-server process without coupling the harness to it.

## Priority

**P0 — Blocking foundation or safety gate.** Runtime lifecycle must be reliable before interactive or unattended agent tasks are possible.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-07, MVP-08, MVP-09

## Requirements

- [ ] Implement the local provider adapter using Tokio and Reqwest with an explicit compatible runtime revision.
- [ ] Use the verified model, CPU baseline, 4,096-token context, bounded concurrency and loopback-only binding.
- [ ] Manage startup/readiness deadlines, stderr limits, port conflicts, exits, cleanup and restart ownership.
- [ ] Restrict local endpoint access as supported; no remote or paid inference fallback on startup failure.

## Acceptance criteria

- [ ] A service starts only after model/config validation and becomes usable only after readiness.
- [ ] Failed startup and child exit leave no orphan process or misleading healthy state.
- [ ] Normal shutdown cleans up owned processes and does not terminate unrelated local servers.

## Required tests

- [ ] Use a fake server executable for delayed readiness, crash, bad model, occupied port and noisy stderr.
- [ ] Test cancellation during startup, normal shutdown and repeated start/stop on Linux and Windows.
- [ ] Assert external binding is rejected by default and harness code depends only on provider interfaces.

## Deliverable

llama.cpp adapter and supervised process lifecycle.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-10 -->
