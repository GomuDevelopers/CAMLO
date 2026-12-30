# [v0.1.0][P0][MVP-14] Parse and semantically validate constrained model actions

<!-- camlo-mvp:0.1.0:MVP-14 -->
## Objective

Translate bounded model output into typed, validated actions.

## Priority

**P0 — Blocking foundation or safety gate.** Model output must never become an executable instruction without deterministic validation.

**Release:** v0.1.0

**Phase:** 3 — Harness

## Dependencies

MVP-02, MVP-09, MVP-13

## Requirements

- [ ] Request short structured actions using a verified supported JSON Schema/GBNF subset.
- [ ] Validate action type, argument types, field/length limits and semantic line-range/text constraints.
- [ ] Reject unsupported shell commands, unknown keys, multiple ambiguous actions and duplicate keys.
- [ ] Return bounded diagnostic feedback for recovery; syntax validity never grants permission.

## Acceptance criteria

- [ ] Valid read_file and replace_text examples become typed actions.
- [ ] Malformed or semantically invalid actions never reach the dispatcher.
- [ ] Parser behavior is consistent for fake and real providers and errors are safe to display.

## Required tests

- [ ] Test prose mixed with JSON, missing fields, duplicate keys, oversized old/new text and invalid line ranges.
- [ ] Property-test arbitrary and deeply nested inputs for bounded execution without panics.
- [ ] Verify constrained generation is still checked by the Rust parser, including unsupported schema features.

## Deliverable

Action parser, schema constraints and rejection diagnostics.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-14 -->
