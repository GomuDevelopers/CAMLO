# [v0.1.0][P0][MVP-02] Define versioned typed commands, actions and inference contracts

<!-- camlo-mvp:0.1.0:MVP-02 -->
## Objective

Define the typed boundary for user requests, model actions, tool results and application events.

## Priority

**P0 — Blocking foundation or safety gate.** The parser, tools, harness, storage and frontends need one shared contract.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

MVP-01

## Requirements

- [ ] Define task/session/action identifiers, command and event envelopes, provider capabilities and tool results with Serde.
- [ ] Specify read_file line-range and replace_text actions with strict fields, bounded strings and an explicit protocol version.
- [ ] Represent answer/completion and validation outcomes without relying on ambiguous free-form text.
- [ ] Document how unsupported versions, unknown actions, unknown fields and duplicate JSON keys are rejected.

## Acceptance criteria

- [ ] Published JSON examples round-trip through the Rust types.
- [ ] An unsupported action or protocol version cannot reach execution.
- [ ] Presentation and provider adapters can consume the contracts without importing each other.

## Required tests

- [ ] Unit-test round trips for every request, event and tool-result variant.
- [ ] Reject malformed JSON, wrong types, duplicate keys, unknown fields and invalid version values.
- [ ] Property-test arbitrary input for bounded parsing without panics; include Unicode and deeply nested inputs.

## Deliverable

camlo-protocol types, schemas, examples and compatibility policy.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-02 -->
