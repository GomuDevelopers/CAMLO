# [v0.1.0][P2][MVP-06] Record the v0.1.0 specification and architecture decisions

<!-- camlo-mvp:0.1.0:MVP-06 -->
## Objective

Align repository documentation with the supplied single-model, deterministic-harness MVP.

## Priority

**P2 — Required release polish after the core path.** Contributors need one current design baseline before release documentation is finalized.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

MVP-01, MVP-02, MVP-04

## Requirements

- [ ] Add docs/architecture, docs/specifications and docs/adr with an ADR template and decision index.
- [ ] Record native TUI, Qwen3.5-0.8B Q4_0, local llama-server adapter, typed state machine and bounded actions.
- [ ] Reconcile previous crate names and roadmaps with camlo-harness, camlo-workspace and camlo-storage.
- [ ] Document exclusions: no desktop UI, multi-agent system, required remote API or cybersecurity specialization; open a maintainer decision for the project code license.

## Acceptance criteria

- [ ] README, architecture and specification use the same command/crate/model vocabulary.
- [ ] ADRs explain tradeoffs, consequences and which capabilities remain unimplemented.
- [ ] Specification links every requested MVP capability to an implementation ticket and release evidence.

## Required tests

- [ ] Check all relative documentation links and anchors.
- [ ] Review the capability-to-ticket matrix for missing commands, critical components and safety requirements.
- [ ] Verify examples and dependency diagrams against the workspace graph as implementation lands.

## Deliverable

Versioned MVP specification, ADRs and updated navigation.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-06 -->
