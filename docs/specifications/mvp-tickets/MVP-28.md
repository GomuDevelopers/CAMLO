# [v0.1.0][P1][MVP-28] Deliver bilingual local chat and code explanations

<!-- camlo-mvp:0.1.0:MVP-28 -->
## Objective

Implement camlo chat and read-only explanations in French and English.

## Priority

**P1 — Essential MVP capability.** Users need a complete read-only interaction mode alongside the Code agent.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-04, MVP-11, MVP-19, MVP-21

## Requirements

- [ ] Stream responses using bounded relevant repository context and session history.
- [ ] Keep chat read-only; requests to edit/run commands must explicitly enter the controlled Code workflow.
- [ ] Expose context truncation, provider errors and cancellation honestly; no cloud fallback.
- [ ] Support French/English input and source attribution without claiming perfect language quality.

## Acceptance criteria

- [ ] Chat works through the normal CLI entry point with the local provider and fake provider.
- [ ] Explanations can reference retrieved files/ranges within the allowed workspace.
- [ ] A chat prompt asking to modify files has no side effects.

## Required tests

- [ ] Test scripted French/English conversations, Unicode input, long histories and truncated context.
- [ ] Test no-model, disconnected provider, malformed stream, cancellation and closed stdin.
- [ ] Assert file hashes/Git state remain unchanged after read-only chat sessions.

## Deliverable

Read-only chat service and bilingual explanation scenarios.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-28 -->
