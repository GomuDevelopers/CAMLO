# [v0.1.0][P0][MVP-03] Implement typed errors, TOML configuration and redacted observability

<!-- camlo-mvp:0.1.0:MVP-03 -->
## Objective

Give all components explicit configuration and actionable errors without leaking secrets.

## Priority

**P0 — Blocking foundation or safety gate.** Failures, limits and secure defaults must be consistent before runtime or tools are enabled.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

MVP-01, MVP-02

## Requirements

- [ ] Use thiserror and typed error categories; preserve diagnostic causes without unwrap in critical production paths.
- [ ] Define validated TOML settings for workspace, local model, context, resource budgets and runtime; document precedence and defaults.
- [ ] Add Tracing spans with task/session IDs and default redaction for credentials, prompts, source contents and environment secrets.
- [ ] Keep log detail opt-in, bounded and compatible with journal privacy requirements.

## Acceptance criteria

- [ ] Invalid configuration fails before starting a model or modifying a workspace.
- [ ] Errors distinguish configuration, provider, policy, workspace, budget, cancellation and validation failures.
- [ ] Normal logs contain useful state and timing information without fixture secrets.

## Required tests

- [ ] Test missing config, malformed TOML, unknown settings, invalid limits and configuration precedence.
- [ ] Inject typed failures at component boundaries and verify stable user-facing categories.
- [ ] Use canary secrets in errors, headers and environment variables; assert absence from captured default logs.

## Deliverable

Configuration schema, typed errors, logging setup and privacy defaults.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-03 -->
