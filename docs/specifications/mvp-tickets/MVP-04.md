# [v0.1.0][P1][MVP-04] Define the complete CLI surface and stable exit behavior

<!-- camlo-mvp:0.1.0:MVP-04 -->
## Objective

Expose every requested MVP command through Clap with clear help and machine-readable outcomes.

## Priority

**P1 — Essential MVP capability.** The command interface is required for every user workflow and for end-to-end verification.

**Release:** v0.1.0

**Phase:** 1 — Foundation

## Dependencies

MVP-01, MVP-02, MVP-03

## Requirements

- [ ] Define camlo with no subcommand, doctor, models list, models pull, chat, code, run "task" and bench.
- [ ] Launch TUI by default only in a suitable terminal; report a useful non-TTY error and point to noninteractive commands.
- [ ] Specify workspace/model/config flags, safe defaults, stdout/stderr separation and cancellation/budget exit codes.
- [ ] Noninteractive mode must never wait for approval input; document refusal or an explicit scoped authorization policy.

## Acceptance criteria

- [ ] Every command has accurate help and connects to its implemented service before release.
- [ ] Invalid arguments fail before starting side effects.
- [ ] Noninteractive commands produce stable exit status and optional structured output suitable for scripts.

## Required tests

- [ ] Snapshot help, version, nested subcommands and malformed/contradictory arguments.
- [ ] Test paths with spaces, Unicode, absent TTY and closed stdin on Linux and Windows.
- [ ] Assert exit contracts for success, invalid config, denied action, cancellation, failed checks and budget exhaustion.

## Deliverable

Clap command definitions and CLI/exit-status specification.

## Definition of done

- [ ] Dependencies and all acceptance criteria are satisfied.
- [ ] Required tests ran after the final edit; attach commands, results and platform evidence.
- [ ] Relevant Rustfmt, Clippy and dependency-policy checks pass.
- [ ] Documentation describes implemented behavior and concrete limitations.
- [ ] No unverified item is marked complete; blockers are recorded explicitly.
<!-- /camlo-mvp:0.1.0:MVP-04 -->
