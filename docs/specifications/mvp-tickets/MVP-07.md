# [v0.1.0][P1][MVP-07] Implement hardware discovery and camlo doctor

<!-- camlo-mvp:0.1.0:MVP-07 -->
## Objective

Report resource availability and actionable dependency diagnostics on Linux and Windows.

## Priority

**P1 — Essential MVP capability.** Users must know whether their prepared machine can run the reference configuration.

**Release:** v0.1.0

**Phase:** 2 — Inference

## Dependencies

MVP-03, MVP-04

## Requirements

- [ ] Detect total/available RAM, CPU capabilities and relevant runtime resources without making a GPU mandatory.
- [ ] Check llama.cpp availability/version, Git, model path/checksum, writable state directories and isolation support.
- [ ] Recommend the Qwen3.5-0.8B Q4_0 4,096-token baseline conservatively; never auto-download on detection.
- [ ] Support readable and structured output with explicit warnings versus blocking errors.

## Acceptance criteria

- [ ] doctor runs without model weights and reports missing dependencies without crashing.
- [ ] Reports distinguish 8 GB primary target from exploratory 4 GB compatibility and from available memory.
- [ ] Diagnostics work offline and do not present unmeasured RAM/speed as guarantees.

## Required tests

- [ ] Unit-test captured hardware profiles for low memory, absent GPU, missing runtime and unsupported CPU capability.
- [ ] Integration-test readable/JSON output on both platforms with missing and present fixture dependencies.
- [ ] Simulate permission-denied paths and unavailable telemetry; keep diagnostics useful.

## Deliverable

Hardware inspection service and functioning doctor command.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-07 -->
