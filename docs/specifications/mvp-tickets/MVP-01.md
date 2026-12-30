# [v0.1.0][P0][MVP-01] Bootstrap the Rust 2024 workspace and dependency boundaries

<!-- camlo-mvp:0.1.0:MVP-01 -->
## Objective

Provide the production workspace for CAMLO Code v0.1.0 without coupling the harness to the terminal or a specific inference engine.

## Priority

**P0 — Blocking foundation or safety gate.** Every implementation component depends on a buildable workspace with enforceable module boundaries.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

None; ready to start.

## Requirements

- [ ] Create the eleven requested crates: core, protocol, harness, inference, context, tools, workspace, policy, storage, cli and tui, all prefixed camlo-.
- [ ] Use Edition 2024, a documented compatible MSRV, workspace dependency versions and a committed Cargo.lock.
- [ ] Define dependency direction: harness consumes typed interfaces; Ratatui and llama.cpp transport details stay in adapters.
- [ ] Add the camlo binary and a contributor build entry point; do not claim unimplemented commands work.

## Acceptance criteria

- [ ] A clean checkout builds on Linux and Windows using the documented toolchain.
- [ ] The harness dependency graph contains neither Ratatui nor a concrete llama.cpp transport.
- [ ] Workspace build and contributor commands are documented and reproducible.

## Required tests

- [ ] Run cargo check --workspace and cargo test --workspace on Linux and Windows.
- [ ] Inspect cargo tree for forbidden frontend/backend dependencies in camlo-harness.
- [ ] Build a fresh checkout with Cargo.lock enforced; fail on an unsupported toolchain with an actionable message.

## Deliverable

Cargo workspace, lockfile, binary entry point and dependency-boundary documentation.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-01 -->
