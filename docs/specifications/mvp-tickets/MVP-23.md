# [v0.1.0][P2][MVP-23] Add optional LSP code intelligence with safe fallback

<!-- camlo-mvp:0.1.0:MVP-23 -->
## Objective

Augment context with definitions, references and diagnostics when a local language server is explicitly configured.

## Priority

**P2 — Required release polish after the core path.** Semantic information improves code tasks but must not become a hidden installation requirement.

**Release:** v0.1.0

**Phase:** 4 — Code Agent

## Dependencies

MVP-17, MVP-20, MVP-21, MVP-25

## Requirements

- [ ] Implement a typed LSP client for one documented initial language/server with lifecycle and request deadlines.
- [ ] Start language servers under execution policy and cancellation; no unsolicited download or network access.
- [ ] Map symbols/diagnostics to workspace files and reject out-of-bound references.
- [ ] Fall back to Tree-sitter/Ripgrep when no server is installed or a server fails.

## Acceptance criteria

- [ ] A prepared supported-language fixture provides a definition/reference/diagnostic through LSP.
- [ ] Core context and agent workflows still operate with no LSP server.
- [ ] Shutdown/cancellation leaves no owned language-server process.

## Required tests

- [ ] Use a mock LSP server for initialization, partial messages, out-of-order replies, timeouts and crashes.
- [ ] Test external file URIs, invalid UTF-16/UTF-8 position mapping and unsupported capabilities.
- [ ] Run an opt-in local-server integration test and a no-server offline fallback test.

## Deliverable

Optional LSP adapter with policy and fallback documentation.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-23 -->
